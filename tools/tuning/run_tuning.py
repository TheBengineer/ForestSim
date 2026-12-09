#!/usr/bin/env python3
"""Design of experiments for the engine's placeholder parameters, graded against the data tables.

  python3 tools/tuning/run_tuning.py                  # 200 Latin-hypercube runs + 60 refinement runs
  python3 tools/tuning/run_tuning.py --runs 40 --refine 20 --out /tmp/x   # quick check

Stages:
  1. design  - the default set, then a Latin hypercube over every free parameter (Sourced values stay
               fixed unless --include-sourced), each parameter on a log scale where its range spans 20x.
  2. run     - each set is written to a parameter file; the engine runs the seedling probe and a
               pasture stand (2 stands, 230 years, seeded from empty, establishment and vigor on).
  3. refine  - a second design around the best set (--refine runs, +-25% of each range).
  4. grade   - each run is scored against tools/tuning/targets.py. Loss = mean over the four groups of
               the mean squared relative miss in each group; a target inside its band scores 0.
  5. report  - runs.csv, report.md, and SVG charts in the output folder.

Stand values at ages between the engine's 10-year logs are linearly interpolated.
"""
import argparse
import bisect
import csv
import math
import os
import random
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import svg  # noqa: E402
import targets as T  # noqa: E402

ENGINE = os.path.join(HERE, "..", "ne-engine")
BIN = os.path.join(ENGINE, "target", "release", "ne-engine")
STAND_YEARS = 230
PROBE_YEARS = 12
FLAGS = "pasture,establish,light,vigor,si60"
STANDS_PER_RUN = 4
GROUPS = ["seedling", "expert", "model", "fia"]


def build_engine():
    subprocess.run(["cargo", "build", "--release", "--quiet"], cwd=ENGINE, check=True)


def load_tunables():
    out = subprocess.run([BIN, "params"], capture_output=True, text=True, check=True).stdout
    rows = list(csv.DictReader(out.splitlines()))
    return [dict(key=r["key"], default=float(r["default"]), lo=float(r["lo"]), hi=float(r["hi"]),
                 kind=r["kind"]) for r in rows]


def is_log(p):
    return p["lo"] > 0 and p["hi"] / p["lo"] >= 20


def unit_to_value(u, p):
    if is_log(p):
        a, b = math.log(p["lo"]), math.log(p["hi"])
        return math.exp(a + u * (b - a))
    return p["lo"] + u * (p["hi"] - p["lo"])


def value_to_unit(v, p):
    if is_log(p):
        a, b = math.log(p["lo"]), math.log(p["hi"])
        return (math.log(max(v, p["lo"])) - a) / (b - a)
    return (v - p["lo"]) / (p["hi"] - p["lo"])


def latin_hypercube(n, dims, rng):
    cols = []
    for _ in range(dims):
        perm = list(range(n))
        rng.shuffle(perm)
        cols.append([(perm[i] + rng.random()) / n for i in range(n)])
    return [[cols[d][i] for d in range(dims)] for i in range(n)]


def full_set(free_values, tunables, fixed_defaults=True):
    """A complete {key: value} set: free values where given, defaults elsewhere."""
    vals = {}
    for p in tunables:
        vals[p["key"]] = free_values.get(p["key"], p["default"])
    return vals


def write_params(path, values, tunables):
    with open(path, "w") as f:
        for p in tunables:
            f.write(f"{p['key']} = {values[p['key']]!r}\n")


def run_one(run_id, kind, values, tunables, out_dir):
    d = os.path.join(out_dir, "runs", f"{run_id:04d}")
    os.makedirs(d, exist_ok=True)
    pfile = os.path.join(d, "params.txt")
    write_params(pfile, values, tunables)
    probe = subprocess.run([BIN, "probe", str(PROBE_YEARS), pfile], capture_output=True, text=True)
    if probe.returncode != 0:
        raise RuntimeError(f"probe failed for run {run_id}: {probe.stderr[-500:]}")
    with open(os.path.join(d, "probe.csv"), "w") as f:
        f.write(probe.stdout)
    stands = os.path.join(d, "stands.csv")
    res = subprocess.run([BIN, "batch", str(STANDS_PER_RUN), str(STAND_YEARS), "2", stands, "", FLAGS, pfile],
                         capture_output=True, text=True)
    if res.returncode != 0 or not os.path.exists(stands):
        raise RuntimeError(f"batch failed for run {run_id}: {res.stderr[-500:]}")
    return dict(run_id=run_id, kind=kind, values=values, probe=parse_probe(probe.stdout),
                stand=parse_stands(stands))


def parse_probe(text):
    out = {}
    for r in csv.DictReader(text.splitlines()):
        out[(r["scenario"], int(r["year"]))] = (float(r["height_ft"]), float(r["dbh_in"]))
    return out


def parse_stands(path):
    """Average the stands by year: {year: {metric: value}}."""
    acc = {}
    with open(path) as f:
        for r in csv.DictReader(f):
            y = int(r["year"])
            a = acc.setdefault(y, dict(n=0, **{k: 0.0 for k in STAND_FIELDS}))
            a["n"] += 1
            for k in STAND_FIELDS:
                a[k] += float(r[k])
    return {y: {k: v / a["n"] for k, v in a.items() if k != "n"} for y, a in sorted(acc.items())}


def stand_at(series, metric_key, age):
    """Linear interpolation of a stand metric at a stand age, from the logged years."""
    years = sorted(series)
    if age <= years[0]:
        return series[years[0]][metric_key]
    if age >= years[-1]:
        return series[years[-1]][metric_key]
    i = bisect.bisect_left(years, age)
    if years[i] == age:
        return series[age][metric_key]
    y0, y1 = years[i - 1], years[i]
    f = (age - y0) / (y1 - y0)
    return series[y0][metric_key] * (1 - f) + series[y1][metric_key] * f


STAND_KEYS = {"tpa": "tpa", "tpa5": "tpa5", "ba5": "ba5", "qmd5": "qmd5", "ht5": "mean_ht5", "saw": "saw_ba"}
STAND_FIELDS = ("tpa", "tpa5", "ba5", "qmd5", "mean_ht", "mean_ht5", "saw_ba")
MAX_SCORE = 3.0  # a run is feasible only if no target is more than this many half-widths out


def probe_value(probe, scen, year, what):
    if what == "height":
        return probe[(scen, year)][0]
    if what == "dbh":
        return probe[(scen, year)][1]
    heights = [probe[("open", y)][0] for y in range(0, PROBE_YEARS + 1)]
    growth = [heights[y] - heights[y - 1] for y in range(1, PROBE_YEARS + 1)]
    if what == "peak":
        return max(growth[0:PROBE_YEARS])  # years 1..12
    if what == "mean3_12":
        return (heights[12] - heights[2]) / 10.0
    raise ValueError(what)


def target_value(t, run):
    if "probe" in t:
        scen, year, what = t["probe"]
        return probe_value(run["probe"], scen, year, what)
    metric, age = t["stand"]
    return stand_at(run["stand"], STAND_KEYS[metric], age)


def grade(run, tgts, free):
    """Per target: the miss in half-widths of the band (0 inside). A run is feasible if no target is
    more than MAX_SCORE half-widths out and the overstory QMD rises with age. Ranking: feasible runs by
    the sum of scores (targets weighted equally); infeasible runs after them, by their largest score."""
    xs, scores = {}, {}
    for t in tgts:
        x = target_value(t, run)
        xs[t["id"]] = x
        half = 0.5 * (t["hi"] - t["lo"])
        scores[t["id"]] = 0.0 if x is None else (max(0.0, t["lo"] - x, x - t["hi"]) / half if half > 0 else 1.0)
        if x is None:
            scores[t["id"]] = MAX_SCORE + 1.0
    max_score = max(scores.values()) if scores else 0.0
    total = sum(scores.values())
    qmd_series = [run["stand"][a]["qmd5"] for a in range(20, STAND_YEARS + 1, 10) if a in run["stand"]]
    monotone = all(b >= a - 0.05 for a, b in zip(qmd_series, qmd_series[1:]))
    feasible = max_score <= MAX_SCORE and monotone
    # parameters at a bound: reported, because a fit that sits on a bound is compensating for something
    at_bound = []
    for p in free:
        v = run["values"][p["key"]]
        span = p["hi"] - p["lo"]
        if span > 0 and (v - p["lo"] < 0.01 * span or p["hi"] - v < 0.01 * span):
            at_bound.append(p["key"])
    n_pass = sum(1 for t in tgts if scores[t["id"]] == 0.0)
    rank = (0, total) if feasible else (1, max_score)
    return dict(xs=xs, scores=scores, max_score=max_score, total=total, feasible=feasible, monotone=monotone,
                at_bound=at_bound, n_pass=n_pass, rank=rank, loss=total / max(1, len(tgts)))


def spearman(xs, ys):
    def ranks(v):
        order = sorted(range(len(v)), key=lambda i: v[i])
        r = [0.0] * len(v)
        for rank, i in enumerate(order):
            r[i] = float(rank)
        return r
    rx, ry = ranks(xs), ranks(ys)
    n = len(xs)
    mx, my = sum(rx) / n, sum(ry) / n
    sxy = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    sxx = sum((a - mx) ** 2 for a in rx)
    syy = sum((b - my) ** 2 for b in ry)
    return sxy / math.sqrt(sxx * syy) if sxx > 0 and syy > 0 else 0.0


def write_runs_csv(path, results, tunables, tgts):
    keys = [p["key"] for p in tunables]
    head = ["run_id", "kind", "feasible", "rank_sum", "max_score", "n_pass", "at_bound"] + keys + \
           [f"x_{t['id']}" for t in tgts] + [f"score_{t['id']}" for t in tgts]
    with open(path, "w", newline="") as f:
        w = csv.writer(f)
        w.writerow(head)
        for r in results:
            g = r["grade"]
            w.writerow([r["run_id"], r["kind"], int(g["feasible"]), f"{g['total']:.4f}", f"{g['max_score']:.4f}",
                        g["n_pass"], ";".join(g["at_bound"])] +
                       [f"{r['values'][k]:.6g}" for k in keys] +
                       [f"{g['xs'][t['id']]:.4f}" for t in tgts] +
                       [f"{g['scores'][t['id']]:.4f}" for t in tgts])


def chart_set(out_dir, default, best, tgts):
    cdir = os.path.join(out_dir, "charts")
    os.makedirs(cdir, exist_ok=True)
    years = list(range(0, PROBE_YEARS + 1))
    for what, idx, name, ylabel, title in (("height", 0, "seedling_height.svg", "height, ft", "Seedling height (professor's curve)"),
                                           ("dbh", 1, "seedling_dbh.svg", "DBH, in", "Seedling DBH (professor's curve)")):
        series = []
        for scen, colour in (("open", "#264653"), ("stand_shade", "#2a9d8f")):
            for run, label, dashed in ((default, "default", True), (best, "best", False)):
                ys = [run["probe"][(scen, y)][idx] for y in years]
                series.append((f"{scen} {label}", years, ys, colour, dashed))
        boxes = [(t["probe"][1] - 0.4, t["probe"][1] + 0.4, t["lo"], t["hi"], t["label"])
                 for t in tgts if "probe" in t and t["probe"][2] == what]
        svg.line_chart(os.path.join(cdir, name), title, "year", ylabel, series, boxes, xmax=12)

    ages = list(range(0, STAND_YEARS + 1, 10))

    def stand_chart(name, title, ylabel, keys):
        series = []
        for run, label, dashed in ((default, "default", True), (best, "best", False)):
            for k, colour in zip(keys, ("#264653", "#e76f51")):
                ys = [run["stand"][a][STAND_KEYS[k]] if a in run["stand"] else None for a in ages]
                series.append((f"{k} {label}", ages, ys, colour, dashed))
        boxes = [(t["stand"][1] - 4, t["stand"][1] + 4, t["lo"], t["hi"], t["label"])
                 for t in tgts if "stand" in t and t["stand"][0] in keys]
        svg.line_chart(os.path.join(cdir, name), title, "stand age, years since seeding", ylabel, series, boxes,
                       xmax=STAND_YEARS)

    stand_chart("stand_tpa.svg", "Trees per acre: all stems and 5 in and up", "trees per acre", ("tpa", "tpa5"))
    stand_chart("stand_ba.svg", "Basal area per acre, 5 in and up", "ft2 per acre", ("ba5",))
    stand_chart("stand_qmd.svg", "Quadratic mean diameter, 5 in and up", "in", ("qmd5",))
    stand_chart("stand_height.svg", "Mean height, trees 5 in and up", "ft", ("ht5",))
    stand_chart("stand_saw.svg", "Sawtimber basal area (10.5 in and up)", "ft2 per acre", ("saw",))


def write_report(out_dir, results, tunables, tgts, default, best, args, elapsed):
    free = [p for p in tunables if args.include_sourced or p["kind"] != "Sourced"]
    fixed = [p for p in tunables if p not in free]
    ranked = sorted(results, key=lambda r: r["grade"]["rank"])
    feas = [r for r in results if r["grade"]["feasible"]]
    lines = []
    a = lines.append
    a("# Parameter tuning report")
    a("")
    a(f"Runs: {len(results)} ({args.runs} Latin hypercube + {args.refine} refinement + default), "
      f"{elapsed / 60:.1f} min. Free parameters: {len(free)}. Fixed (sourced): {', '.join(p['key'] for p in fixed) or 'none'}. "
      f"Feasible runs: {len(feas)}.")
    a("")
    a("Score per target = miss outside its band, in half-widths of the band (0 inside). A run is feasible if no "
      f"target is more than {MAX_SCORE:g} half-widths out and the 5-in-and-up QMD rises with age. Feasible runs rank by "
      "the sum of scores (each target counts once); infeasible runs rank after them by their largest score.")
    a("")
    for label, r in (("Default", default), ("Best", best)):
        g = r["grade"]
        a(f"- {label} (run {r['run_id']}, {r['kind']}): feasible {g['feasible']}, sum of scores {g['total']:.2f}, "
          f"largest score {g['max_score']:.2f}, {g['n_pass']} of {len(tgts)} in band, at a bound: {', '.join(g['at_bound']) or 'none'}.")
    a("")
    a("## Targets: default and best")
    a("")
    a("| id | group | target | band | default | best | score (best) |")
    a("|---|---|---|---|---|---|---|")
    for t in tgts:
        xd = default["grade"]["xs"][t["id"]]
        xb = best["grade"]["xs"][t["id"]]
        sb = best["grade"]["scores"][t["id"]]
        a(f"| {t['id']} | {t['group']} | {t['label']} | {t['lo']:.3g} to {t['hi']:.3g} | {xd:.3g} | {xb:.3g} | {sb:.2f} |")
    a("")
    a("## Best parameter set")
    a("")
    a("| parameter | default | best | range | kind |")
    a("|---|---|---|---|---|")
    for p in tunables:
        a(f"| {p['key']} | {p['default']:.4g} | {best['values'][p['key']]:.4g} | {p['lo']:.4g} to {p['hi']:.4g} | {p['kind']} |")
    a("")
    a("## Top 10 runs")
    a("")
    a("| run | kind | feasible | sum of scores | largest score | in band | at a bound |")
    a("|---|---|---|---|---|---|---|")
    for r in ranked[:10]:
        g = r["grade"]
        a(f"| {r['run_id']} | {r['kind']} | {g['feasible']} | {g['total']:.2f} | {g['max_score']:.2f} | {g['n_pass']} of {len(tgts)} | {', '.join(g['at_bound']) or '-'} |")
    a("")
    a("## Sensitivity (Spearman rank correlation with the sum of scores, across all runs)")
    a("")
    sens = []
    for p in free:
        xs = [r["values"][p["key"]] for r in results]
        ys = [r["grade"]["total"] for r in results]
        sens.append((p["key"], spearman(xs, ys)))
    sens.sort(key=lambda kv: -abs(kv[1]))
    a("A positive value means a higher setting goes with a higher (worse) sum of scores.")
    a("")
    a("| parameter | rho |")
    a("|---|---|")
    for k, rho in sens:
        a(f"| {k} | {rho:+.2f} |")
    a("")
    a("## Charts")
    a("")
    for name in ("seedling_height", "seedling_dbh", "stand_tpa", "stand_ba", "stand_qmd", "stand_height", "stand_saw", "sensitivity"):
        a(f"- charts/{name}.svg")
    a("")
    a("Stand values between the engine's 10-year logs are linearly interpolated. Stand outputs are the mean of "
      f"{STANDS_PER_RUN} stands at site index 60. FIA bands are the lowest and highest state medians, trees 5 in "
      "and up. The seedling probe is one seedling in three scenarios (open, stand_open, stand_shade); the grading "
      "uses open and stand_shade.")
    with open(os.path.join(out_dir, "report.md"), "w") as f:
        f.write("\n".join(lines) + "\n")
    svg.bar_chart(os.path.join(out_dir, "charts", "sensitivity.svg"),
                  "Sensitivity: Spearman rank correlation with the sum of scores",
                  [(k, rho) for k, rho in sens[:20]], "rho (positive = higher setting, worse)")


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--runs", type=int, default=200, help="Latin hypercube runs")
    ap.add_argument("--refine", type=int, default=60, help="refinement runs around the best set")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--workers", type=int, default=max(1, (os.cpu_count() or 2) // 2))
    ap.add_argument("--include-sourced", action="store_true", help="also vary the sourced FVS-NE values")
    ap.add_argument("--out", default=os.path.join(HERE, "out", time.strftime("%Y%m%d-%H%M%S")))
    args = ap.parse_args()

    os.makedirs(args.out, exist_ok=True)
    build_engine()
    tunables = load_tunables()
    tgts = T.all_targets()
    free = [p for p in tunables if args.include_sourced or p["kind"] != "Sourced"]
    rng = random.Random(args.seed)
    t0 = time.time()
    defaults = {p["key"]: p["default"] for p in tunables}
    results = []
    workers = args.workers

    def run_batch(specs):
        with ThreadPoolExecutor(max_workers=workers) as ex:
            futs = [ex.submit(run_one, rid, kind, vals, tunables, args.out) for rid, kind, vals in specs]
            out = []
            for i, fu in enumerate(futs):
                out.append(fu.result())
                if (i + 1) % 20 == 0 or i + 1 == len(futs):
                    print(f"  {i + 1}/{len(futs)} done", file=sys.stderr, flush=True)
            return out

    print(f"stage 1: default + {args.runs} Latin hypercube runs over {len(free)} free parameters", file=sys.stderr)
    specs = [(0, "default", dict(defaults))]
    unit = latin_hypercube(args.runs, len(free), rng)
    for i, u in enumerate(unit):
        vals = dict(defaults)
        for j, p in enumerate(free):
            vals[p["key"]] = unit_to_value(u[j], p)
        specs.append((i + 1, "lhs", vals))
    stage1 = run_batch(specs)
    for r in stage1:
        r["grade"] = grade(r, tgts, free)
    results.extend(stage1)

    best = min(results, key=lambda r: r["grade"]["rank"])
    print(f"stage 2: refinement around run {best['run_id']} ({args.refine} runs)", file=sys.stderr)
    base = args.runs + 1
    specs = []
    for i in range(args.refine):
        vals = dict(best["values"])
        for p in free:
            c = value_to_unit(best["values"][p["key"]], p)
            w = 0.25
            u = min(1.0, max(0.0, c + (rng.random() * 2 - 1) * w))
            vals[p["key"]] = unit_to_value(u, p)
        specs.append((base + i, "refine", vals))
    stage2 = run_batch(specs)
    for r in stage2:
        r["grade"] = grade(r, tgts, free)
    results.extend(stage2)

    default = results[0]
    best = min(results, key=lambda r: r["grade"]["rank"])
    write_runs_csv(os.path.join(args.out, "runs.csv"), results, tunables, tgts)
    chart_set(args.out, default, best, tgts)
    write_report(args.out, results, tunables, tgts, default, best, args, time.time() - t0)
    print(f"done: {args.out}", file=sys.stderr)
    print(f"default: feasible {default['grade']['feasible']}, sum {default['grade']['total']:.2f}; "
          f"best: run {best['run_id']}, feasible {best['grade']['feasible']}, sum {best['grade']['total']:.2f}")


if __name__ == "__main__":
    main()
