#!/usr/bin/env python3
"""Design of experiments for tuning the simulator against the verified research data.

Commands
  design   write a Latin hypercube over the tunable parameters (stage 1)
  run      run the simulator for every unevaluated point and score it (resumable)
  zoom     write the next stage: a narrower Latin hypercube around the best points
  analyze  rank the points, estimate each parameter's effect, write the report
  score    write comparison.json for hand-run folders under runs/<stage>/ (no results row)

Set DOE_LIGHT=c1 to run the voxel light engine (voxels are exported for the run browser).

Ranges come from tools/tuning/registry.csv (lo, hi). Each point is one fixed-seed
pasture run; the loss compares the simulated basal area and trees per acre with the
verified, measured observations (the same rows the harness uses).

Loss = mean over comparisons of (log((sim + 1) / (obs + 1)))^2, with basal area and
trees per acre weighted equally. Lower is better; 0 is a perfect match.
"""
from __future__ import annotations

import argparse
import csv
import json
import math
import os
import random
import subprocess
import sys
import time
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
# DOE_SIM and DOE_REGISTRY let a sweep run a build from another checkout
SIM = Path(os.environ.get("DOE_SIM", ROOT / "tools" / "ne-beta" / "target" / "release" / "sim"))
REGISTRY = Path(os.environ.get("DOE_REGISTRY", ROOT / "tools" / "tuning" / "registry.csv"))
OBS = ROOT / "docs" / "research" / "stand-observations.csv"
HARNESS = ROOT / "tools" / "harness"
sys.path.insert(0, str(HARNESS))
import run_harness as rh  # noqa: E402  (observation loading and comparison live there)

DIR = Path(__file__).resolve().parent
RUNS = DIR / "runs"

# The tunable parameters to vary. Site (fertility, diffuse share) and structural or
# numerical settings are excluded: they describe the site or the numerics, not the model.
TUNABLE = [
    "root_leaf_ratio", "fine_root_turnover", "stem_fraction", "clumping", "leaf_area_density_m2_m3",
    "background_mortality", "mort_intercept", "mort_growth_slope", "mort_reserve_slope", "mort_size_rate_at_ref",
    "seed_input", "dispersal_scale_m", "local_fecundity_per_m2_ba", "mast_probability", "mast_multiplier",
    "spring_s_max", "summer_s_max", "spring_half_rel_light", "summer_half_rel_light",
    "height_growth_max_m_per_yr", "height_growth_half_rel_light",
]

# Added by the control stage (--control). Only parameters that change the stand (c2)
# output are listed; the voxel-only rows (overhang knots, crowding, packing, voxel
# size, reach costs) were checked and are inert for c2, so they are not swept here.
CONTROL_EXTRA = [
    "par_scale", "demo_initial_shade", "crown_base_frac_conifer", "crown_base_frac_hardwood",
    "stem_form_factor", "demo_initial_reserve_frac", "demo_dbh_min_cm", "demo_dbh_range_cm",
    "leaf_projection_g",
]

# Search ranges narrower than the registry's domain, where the registry range admits
# physically implausible values (each stays inside the registry lo/hi). Reasons:
#   seed_input: registry allows up to 1 seedling/m2/yr; 0.2 is already a dense seed rain.
#   clumping: Omega is 0.5-1.0 for real canopies; the registry allows 0.
#   leaf_area_density_m2_m3: registry allows 2; 1.0 is already a very dense crown.
#   mort_size_rate_at_ref: registry allows 0.1/yr; 0.05 is already very high.
#   local_fecundity_per_m2_ba: registry allows 2000; 800 covers the plausible range.
#   height_growth_max_m_per_yr: registry allows 5 m/yr; 2 is more than any seedling reaches.
#   dispersal_scale_m: registry allows 200 m; 100 m is the scale of a stand.
SEARCH_RANGE = {
    "seed_input": (0.005, 0.2),
    "clumping": (0.5, 1.0),
    "leaf_area_density_m2_m3": (0.1, 1.0),
    "mort_size_rate_at_ref": (0.0, 0.05),
    "local_fecundity_per_m2_ba": (0.0, 800.0),
    "height_growth_max_m_per_yr": (0.05, 2.0),
    "dispersal_scale_m": (5.0, 100.0),
    # The simulator requires mast_probability * mast_multiplier <= 1; these bounds keep every point valid.
    "mast_probability": (0.02, 0.25),
    "mast_multiplier": (1.0, 4.0),
}

# Growth-model parameters (light, carbon, leaf economy). Added in stage g1; stages s1-s4 do not use them.
GROWTH = [
    "par_scale", "amax_ref", "lma", "construction_cost", "maint_g_c_per_g_dry_yr",
    "theta", "alpha_g_c_per_mol", "extinction_per_m", "leaf_lifespan",
]
# Parameters that only the C3 light model reads. The DOE runs c1 or c2, and the engine refuses
# a --set name that the light never reads, so these are never passed as --set. A design that
# has such a column (stage g1 did) keeps it, but the value is not applied.
NOT_READ_BY_LIGHT = {"c3_max_fraction"}
SEARCH_RANGE.update({
    "par_scale": (1.5, 6.0),              # light brightness scale (registry 0-10)
    "amax_ref": (200.0, 800.0),           # maximum photosynthesis (registry 100-1000)
    "lma": (40.0, 200.0),                 # leaf mass per area, g/m2 (registry 20-300)
    "construction_cost": (0.1, 1.5),      # leaf and tissue build cost; the old registry value 1.35 is inside this range
    "maint_g_c_per_g_dry_yr": (0.0, 0.06),
    "theta": (0.3, 0.95),                 # light-response curvature
    "alpha_g_c_per_mol": (0.3, 0.9),      # light-use efficiency
    "extinction_per_m": (0.2, 1.0),       # canopy light extinction
    "leaf_lifespan": (0.5, 4.0),          # years
    "c3_max_fraction": (0.1, 0.6),
})

# Structure parameters from the tuning audit (stage h1): the height:diameter table, the leaf
# keep margin, the history length and the lateral lean exponent. Ranges are chosen so that
# lo <= open_hd <= hi holds for every point (open_hd 50-80, lo 25-45, conifer hi 90-140,
# hardwood hi 85-120), and history_years is a whole number (rounded in the design).
STRUCTURE = [
    "hd_open_hd", "hd_shade_gain", "hd_lo", "hd_hi_conifer", "hd_hi_hardwood",
    "leaf_keep_margin_g_c", "history_years", "lateral_penalty_exp",
]
SEARCH_RANGE.update({
    "hd_open_hd": (50.0, 80.0),
    "hd_shade_gain": (0.0, 50.0),
    "hd_lo": (25.0, 45.0),
    "hd_hi_conifer": (90.0, 140.0),
    "hd_hi_hardwood": (85.0, 120.0),
    "leaf_keep_margin_g_c": (-10.0, 10.0),
    "history_years": (1.0, 12.0),
    "lateral_penalty_exp": (1.0, 3.0),
})
INTEGER = {"history_years"}

YEARS = 250
START_YEAR = 2000
SEED = 1
LIGHT = os.environ.get("DOE_LIGHT", "c2")  # "c1" (voxel) or "c2" (fragment); set per run of the tool
if LIGHT not in ("c1", "c2"):
    sys.exit(f"DOE_LIGHT must be c1 or c2, got {LIGHT!r}")
STAND = "pasture"
THREADS = 8


def read_registry() -> dict[str, dict]:
    with REGISTRY.open(newline="", encoding="utf-8") as fh:
        return {r["name"]: r for r in csv.DictReader(fh)}


def bounds(names: list[str], reg: dict[str, dict]) -> dict[str, tuple[float, float]]:
    out = {}
    for n in names:
        r = reg[n]
        lo, hi = float(r["lo"]), float(r["hi"])
        if n in SEARCH_RANGE:
            s_lo, s_hi = SEARCH_RANGE[n]
            assert lo <= s_lo <= s_hi <= hi, f"{n}: search range outside the registry domain"
            lo, hi = s_lo, s_hi
        out[n] = (lo, hi)
    return out


def latin_hypercube(n: int, names: list[str], box: dict[str, tuple[float, float]], seed: int) -> list[dict]:
    """Random Latin hypercube: each dimension is cut into n strata, one point per stratum."""
    rng = random.Random(seed)
    columns = {}
    for name in names:
        lo, hi = box[name]
        strata = list(range(n))
        rng.shuffle(strata)
        col = [lo + (hi - lo) * (s + rng.random()) / n for s in strata]
        columns[name] = [float(round(v)) for v in col] if name in INTEGER else col
    return [{name: columns[name][i] for name in names} for i in range(n)]


def write_design(path: Path, points: list[dict], names: list[str], stage: str) -> None:
    with path.open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["stage", "point"] + names)
        for i, p in enumerate(points):
            w.writerow([stage, f"{stage}_{i:03d}"] + [repr(round(p[n], 10)) for n in names])


def read_design(path: Path) -> list[dict]:
    with path.open(newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def loss_from_comparison(cmp: dict) -> dict:
    """Score one run from the harness comparison. Returns the loss and its parts."""
    parts = {"ba": [], "tpa": []}
    for c in cmp["comparisons"]:
        r = math.log((c["sim_value"] + 1.0) / (c["obs_value"] + 1.0))
        parts[c["metric"]].append(r * r)
    out = {"n_ba": len(parts["ba"]), "n_tpa": len(parts["tpa"])}
    means = [sum(v) / len(v) for v in parts.values() if v]
    out["loss"] = sum(means) / len(means) if means else float("nan")
    out["rmse_log_ba"] = math.sqrt(sum(parts["ba"]) / len(parts["ba"])) if parts["ba"] else float("nan")
    out["rmse_log_tpa"] = math.sqrt(sum(parts["tpa"]) / len(parts["tpa"])) if parts["tpa"] else float("nan")
    return out


TEST = {"start_year": START_YEAR, "compare": {
    "tolerance_pct": 25.0, "age_window": [0, None], "metrics": ["ba", "tpa"]}}


def score_run(out_dir: Path, observations: list[dict]) -> dict:
    """Compare a finished run folder with the observations and write comparison.json."""
    cmp = rh.compare_run(TEST, out_dir, observations)
    (out_dir / "comparison.json").write_text(json.dumps(cmp, indent=1), encoding="utf-8")
    return cmp


def run_one(point_id: str, values: dict[str, float], years: int, observations: list[dict], stage: str) -> dict:
    out_dir = RUNS / stage / point_id
    out_dir.mkdir(parents=True, exist_ok=True)
    cmd = [str(SIM), "run", "--registry", str(REGISTRY), "--light", LIGHT, "--years", str(years),
           "--seed", str(SEED), "--threads", str(THREADS), "--stand", STAND,
           "--start-year", str(START_YEAR), "--out", str(out_dir)]
    if LIGHT == "c1":
        # Voxel runs export their voxels so the run browser can show the voxel panel.
        cmd += ["--voxels-out", str(out_dir / "voxels.csv")]
    for name, value in values.items():
        if name in NOT_READ_BY_LIGHT:
            continue
        cmd += ["--set", f"{name}={value!r}"]
    (out_dir / "run_config.json").write_text(json.dumps({"light": LIGHT, "stage": stage}, indent=1), encoding="utf-8")
    t0 = time.time()
    proc = subprocess.run(cmd, capture_output=True, text=True)
    elapsed = time.time() - t0
    result = {"point": point_id, "stage": stage, "light": LIGHT, "years": years, "seconds": round(elapsed, 1),
              "returncode": proc.returncode, **{f"p_{k}": v for k, v in values.items()}}
    if proc.returncode != 0:
        result.update({"loss": float("nan"), "error": (proc.stderr or proc.stdout).strip()[-300:]})
        return result
    cmp = score_run(out_dir, observations)
    result.update(loss_from_comparison(cmp))
    result["n_compared"] = cmp["n_compared"]
    return result


def results_path(stage: str) -> Path:
    return DIR / f"results_{stage}.csv"


def load_results(stage: str) -> list[dict]:
    p = results_path(stage)
    if not p.exists():
        return []
    with p.open(newline="", encoding="utf-8") as fh:
        return list(csv.DictReader(fh))


def is_failed(row: dict) -> bool:
    """A point whose run exited non-zero, or that has no comparable loss (NaN)."""
    return (row.get("returncode") or "0") != "0" or row.get("loss") == "nan"


def failed_rows(stages: list[str]) -> list[tuple[str, dict]]:
    return [(stage, r) for stage in stages for r in load_results(stage) if is_failed(r)]


def append_result(stage: str, row: dict) -> None:
    p = results_path(stage)
    fields = list(row.keys())
    new = not p.exists()
    if not new:
        with p.open(newline="", encoding="utf-8") as fh:
            old = next(csv.reader(fh), [])
        missing = [f for f in fields if f not in old]
        # Older stage files have no light column; their rows are c2 (the only light they ran).
        # Any other row with a column the file lacks must not be written under the old header.
        if missing and row.get("light", "c2") != "c2":
            raise SystemExit(f"{p.name} has columns {old}; use a new stage name for {row.get('light')} rows")
        fields = old
    with p.open("a", newline="", encoding="utf-8") as fh:
        w = csv.DictWriter(fh, fieldnames=fields, extrasaction="ignore")
        if new:
            w.writeheader()
        w.writerow(row)


def cmd_design(args) -> int:
    reg = read_registry()
    names = TUNABLE + (GROWTH if args.growth else []) + (STRUCTURE if args.structure else []) + (CONTROL_EXTRA if args.control else [])
    names = [n for n in names if n not in NOT_READ_BY_LIGHT]
    box = bounds(names, reg)
    points = latin_hypercube(args.n, names, box, args.seed)
    stage = args.stage
    write_design(DIR / f"design_{stage}.csv", points, names, stage)
    (DIR / f"box_{stage}.json").write_text(json.dumps(box, indent=1), encoding="utf-8")
    print(f"wrote design_{stage}.csv: {len(points)} points over {len(names)} parameters")
    return 0


def cmd_run(args) -> int:
    design_path = DIR / f"design_{args.stage}.csv"
    rows = read_design(design_path)
    names = [c for c in rows[0].keys() if c not in ("stage", "point")]
    done = {r["point"] for r in load_results(args.stage)}
    todo = [r for r in rows if r["point"] not in done]
    if args.limit:
        todo = todo[: args.limit]
    observations = rh.load_observations(OBS)
    print(f"stage {args.stage}: {len(done)} done, {len(todo)} to run, {len(observations)} verified observations")
    failed = 0
    with ThreadPoolExecutor(max_workers=args.workers) as pool:
        futures = {}
        for r in todo:
            values = {n: float(r[n]) for n in names}
            futures[pool.submit(run_one, r["point"], values, args.years, observations, args.stage)] = r["point"]
        for f in as_completed(futures):
            res = f.result()
            append_result(args.stage, res)
            if is_failed(res):
                failed += 1
                status = "FAILED: " + (res.get("error") or "no comparable loss").splitlines()[-1][:160]
            else:
                status = "ok"
            print(f"{res['point']}: {status} loss={res.get('loss')} {res['seconds']} s", flush=True)
    if failed:
        print(f"{failed} of {len(todo)} points failed in this run; they are listed in the analyze report", flush=True)
    return 0


def stage_names(stage: str) -> list[str]:
    with (DIR / f"design_{stage}.csv").open(newline="", encoding="utf-8") as fh:
        return [c for c in next(csv.reader(fh))[2:]]


def cmd_zoom(args) -> int:
    reg = read_registry()
    results = [r for r in load_results(args.from_stage) if r.get("loss") not in (None, "", "nan")]
    results.sort(key=lambda r: float(r["loss"]))
    top = results[: args.top]
    names = stage_names(args.from_stage)
    full = bounds(names, reg)
    box = {}
    for n in names:
        vals = [float(r[f"p_{n}"]) for r in top]
        lo, hi = min(vals), max(vals)
        pad = args.pad * (hi - lo) if hi > lo else args.pad * (full[n][1] - full[n][0]) * 0.1
        box[n] = (max(full[n][0], lo - pad), min(full[n][1], hi + pad))
    points = latin_hypercube(args.n, names, box, args.seed)
    write_design(DIR / f"design_{args.stage}.csv", points, names, args.stage)
    (DIR / f"box_{args.stage}.json").write_text(json.dumps(box, indent=1), encoding="utf-8")
    print(f"wrote design_{args.stage}.csv from the top {len(top)} of {args.from_stage} "
          f"(best loss {float(top[0]['loss']):.4f})")
    return 0


def cmd_score(args) -> int:
    observations = rh.load_observations(OBS)
    scored = 0
    for run_dir in sorted(p for p in (RUNS / args.stage).iterdir() if p.is_dir()):
        if not (run_dir / "stand_annual.csv").exists():
            continue
        cmp = score_run(run_dir, observations)
        scored += 1
        print(f"{run_dir.name}: {cmp['n_compared']} comparisons")
    print(f"scored {scored} run folders in {args.stage}")
    return 0


def cmd_analyze(args) -> int:
    rows = []
    for stage in args.stages:
        for r in load_results(stage):
            if r.get("loss") not in (None, "", "nan"):
                r["_stage"] = stage
                rows.append(r)
    failed = failed_rows(args.stages)
    if not rows:
        print("no scored runs yet")
        return 1
    rows.sort(key=lambda r: float(r["loss"]))
    best = rows[0]
    report = [
        "# Tuning results", "",
        f"Runs scored: {len(rows)} (stages {', '.join(args.stages)}). Horizon {YEARS} years, seed {SEED}, light {', '.join(sorted({r.get('light') or 'c2' for r in rows}))}, pasture start.", "",
        "## Best point", "",
        f"Stage {best['_stage']}, point {best['point']}: loss {float(best['loss']):.4f}, "
        f"RMSE log BA {float(best['rmse_log_ba']):.3f}, RMSE log TPA {float(best['rmse_log_tpa']):.3f}, "
        f"{best['n_compared']} comparisons.", "",
        "| parameter | best value | registry value |", "|---|---|---|",
    ]
    reg = read_registry()
    best_names = stage_names(best["_stage"])
    for n in best_names:
        report.append(f"| {n} | {float(best[f'p_{n}']):.6g} | {reg[n]['value']} |")
    report += ["", "## Top 10", "", "| rank | stage | point | loss | RMSE log BA | RMSE log TPA |", "|---|---|---|---|---|---|"]
    for i, r in enumerate(rows[:10], 1):
        report.append(f"| {i} | {r['_stage']} | {r['point']} | {float(r['loss']):.4f} | "
                      f"{float(r['rmse_log_ba']):.3f} | {float(r['rmse_log_tpa']):.3f} |")
    # Main effects: slope of loss on each parameter (standardised), least squares on all runs.
    effects = main_effects(rows, names=stage_names(best["_stage"]))
    report += ["", "## Parameter effects", "",
               "Standardised slope of the loss on each parameter: the sign is the direction (positive means a higher value raises the loss), "
               "the size is the strength. Estimated from the scored runs, so it is a rough guide.", "",
               "| parameter | slope (loss per SD) |", "|---|---|"]
    for n, s in sorted(effects.items(), key=lambda kv: -abs(kv[1])):
        report.append(f"| {n} | {s:+.4f} |")
    # Failed points are listed, not dropped, so a stage cannot look complete when it is not.
    report += ["", "## Failed points", ""]
    if failed:
        report += [f"{len(failed)} points produced no loss and are not in the ranking above.", "",
                   "| stage | point | error |", "|---|---|---|"]
        for stage, r in failed:
            err = (r.get("error") or "no comparable loss").replace("|", "/").replace("\n", " ")[-160:]
            report.append(f"| {stage} | {r['point']} | {err} |")
    else:
        report.append("None.")
    out = DIR / "report.md"
    out.write_text("\n".join(report) + "\n", encoding="utf-8")
    with (DIR / "best_params.csv").open("w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["parameter", "best_value", "registry_value"])
        for n in best_names:
            w.writerow([n, repr(float(best[f"p_{n}"])), reg[n]["value"]])
    print(f"wrote {out.relative_to(ROOT)} and best_params.csv (best loss {float(best['loss']):.4f})")
    return 0


def main_effects(rows: list[dict], names: list[str]) -> dict[str, float]:
    """Least-squares slope of loss on each standardised parameter (one at a time)."""
    y = [float(r["loss"]) for r in rows]
    my = sum(y) / len(y)
    out = {}
    for n in names:
        x = [float(r[f"p_{n}"]) for r in rows]
        mx = sum(x) / len(x)
        sx = math.sqrt(sum((v - mx) ** 2 for v in x) / max(1, len(x) - 1)) or 1.0
        cov = sum((a - mx) * (b - my) for a, b in zip(x, y)) / max(1, len(x) - 1)
        out[n] = cov / sx
    return out


# Output metrics and time windows for the effects table. Ages are years since the 2000 start.
EFFECT_METRICS = [
    ("ba_all_ft2_ac", "basal area, all trees (ft2/ac)"),
    ("ba5_ft2_ac", "basal area, >=5 in (ft2/ac)"),
    ("tpa_all_ac", "trees per acre, all"),
    ("tpa5_ac", "trees per acre, >=5 in"),
    ("lai", "leaf area index"),
]
EFFECT_WINDOWS = [("early", 0, 25), ("mid", 26, 100), ("late", 101, 249)]


def ranks(values: list[float]) -> list[float]:
    order = sorted(range(len(values)), key=lambda i: values[i])
    out = [0.0] * len(values)
    i = 0
    while i < len(order):
        j = i
        while j + 1 < len(order) and values[order[j + 1]] == values[order[i]]:
            j += 1
        avg = (i + j) / 2.0 + 1.0
        for k in range(i, j + 1):
            out[order[k]] = avg
        i = j + 1
    return out


def spearman(x: list[float], y: list[float]) -> float:
    rx, ry = ranks(x), ranks(y)
    n = len(x)
    mx, my = sum(rx) / n, sum(ry) / n
    sxy = sum((a - mx) * (b - my) for a, b in zip(rx, ry))
    sxx = math.sqrt(sum((a - mx) ** 2 for a in rx))
    syy = math.sqrt(sum((b - my) ** 2 for b in ry))
    return sxy / (sxx * syy) if sxx > 0 and syy > 0 else float("nan")


def run_window_means(stage: str, point: str) -> dict[str, dict[str, float]] | None:
    """Mean of each output metric over each window, for one run. None if the run has no output."""
    path = RUNS / stage / point / "stand_annual.csv"
    if not path.exists():
        return None
    sums: dict[str, dict[str, list[float]]] = {w[0]: {m[0]: [] for m in EFFECT_METRICS} for w in EFFECT_WINDOWS}
    with path.open(newline="", encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            age = int(row["year"]) - START_YEAR
            for wname, lo, hi in EFFECT_WINDOWS:
                if lo <= age <= hi:
                    for m, _ in EFFECT_METRICS:
                        sums[wname][m].append(float(row[m]))
    return {w: {m: (sum(v) / len(v) if v else float("nan")) for m, v in d.items()} for w, d in sums.items()}


def cmd_effects(args) -> int:
    """Rank correlation of each parameter with each output metric, per time window, over all scored runs."""
    rows = []
    skipped = failed_rows(args.stages)
    if skipped:
        print(f"{len(skipped)} failed points left out (see the analyze report)")
    for stage in args.stages:
        names = stage_names(stage)
        for r in load_results(stage):
            if r.get("loss") in (None, "", "nan"):
                continue
            means = run_window_means(stage, r["point"])
            if means is None:
                continue
            rows.append({"stage": stage, "params": {n: float(r[f"p_{n}"]) for n in names}, "means": means})
    if len(rows) < 8:
        print(f"only {len(rows)} runs with output; need at least 8")
        return 1
    param_names = sorted({n for r in rows for n in r["params"]})
    lines = [
        "# Parameter effects by output and time", "",
        f"{len(rows)} scored runs from stages {', '.join(args.stages)}. Each cell is the Spearman rank correlation "
        "between a parameter and the output's mean over the window, across runs (-1 to +1). "
        "Windows: early = years 0-25, mid = 26-100, late = 101-249 after the 2000 start. "
        "Rank correlation is used because many runs collapse to zero, which would distort a linear fit.",
        "",
    ]
    csv_rows = [["window", "metric", "parameter", "spearman", "n_runs"]]
    for wname, lo, hi in EFFECT_WINDOWS:
        lines += [f"## {wname} (years {lo}-{hi})", ""]
        for m, label in EFFECT_METRICS:
            ranked = []
            for n in param_names:
                pairs = [(r["params"][n], r["means"][wname][m]) for r in rows
                         if n in r["params"] and not math.isnan(r["means"][wname][m])]
                if len(pairs) < 8:
                    continue
                rho = spearman([a for a, _ in pairs], [b for _, b in pairs])
                if not math.isnan(rho):
                    ranked.append((abs(rho), rho, n, len(pairs)))
                    csv_rows.append([wname, m, n, f"{rho:.4f}", len(pairs)])
            ranked.sort(reverse=True)
            lines += [f"### {label}", "", "| parameter | Spearman rho |", "|---|---|"]
            for _, rho, n, _ in ranked[: args.top]:
                lines.append(f"| {n} | {rho:+.2f} |")
            lines.append("")
    (DIR / "effects.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    with (DIR / "effects.csv").open("w", newline="", encoding="utf-8") as fh:
        csv.writer(fh).writerows(csv_rows)
    print(f"wrote effects.md and effects.csv from {len(rows)} runs")
    return 0


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    d = sub.add_parser("design")
    d.add_argument("--stage", default="s1")
    d.add_argument("-n", type=int, default=64)
    d.add_argument("--seed", type=int, default=20261210)
    d.add_argument("--growth", action="store_true", help="include the growth-model parameters")
    d.add_argument("--structure", action="store_true", help="include the structure parameters (stage h1)")
    d.add_argument("--control", action="store_true", help="add the stand-live tunables from the voxel-branch registry (CONTROL_EXTRA)")
    d.set_defaults(fn=cmd_design)
    r = sub.add_parser("run")
    r.add_argument("--stage", default="s1")
    r.add_argument("--workers", type=int, default=4)
    r.add_argument("--years", type=int, default=YEARS)
    r.add_argument("--limit", type=int, default=0, help="run at most this many points (smoke tests)")
    r.set_defaults(fn=cmd_run)
    z = sub.add_parser("zoom")
    z.add_argument("--from-stage", default="s1")
    z.add_argument("--stage", default="s2")
    z.add_argument("--top", type=int, default=8)
    z.add_argument("--pad", type=float, default=0.25)
    z.add_argument("-n", type=int, default=32)
    z.add_argument("--seed", type=int, default=20261211)
    z.set_defaults(fn=cmd_zoom)
    e = sub.add_parser("effects")
    e.add_argument("--stages", nargs="+", default=["s1", "s2", "s3", "s4", "g1"])
    e.add_argument("--top", type=int, default=6, help="rows per table")
    e.set_defaults(fn=cmd_effects)
    sc = sub.add_parser("score", help="write comparison.json for finished run folders (hand runs)")
    sc.add_argument("--stage", required=True, help="folder under runs/ to score, e.g. manual")
    sc.set_defaults(fn=cmd_score)
    a = sub.add_parser("analyze")
    a.add_argument("--stages", nargs="+", default=["s1"])
    a.set_defaults(fn=cmd_analyze)
    args = ap.parse_args(argv)
    return args.fn(args)


if __name__ == "__main__":
    sys.exit(main())
