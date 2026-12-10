#!/usr/bin/env python3
"""Research-comparison harness for the ForestSim New England stand simulator.

Reads named tests from tests.json, runs the `sim` CLI for each (fixed seed,
fixed threads, optional --set overrides and --params file), compares the
stand-level BA and TPA output with measured research observations, and writes
out/report.md and out/report.json. Exits 1 if any test fails or errors.

Standard library only. Requires Python 3.11 or later.
"""

from __future__ import annotations

import argparse
import csv
import json
import shlex
import shutil
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
REPO = HERE.parent.parent
TESTS_PATH = HERE / "tests.json"
OUT_DIR = HERE / "out"

# Columns of stand_annual.csv (units from the header: ft2/ac for BA, trees/ac for TPA).
BA_5IN = "ba5_ft2_ac"      # trees 5 in DBH and up
BA_ALL = "ba_all_ft2_ac"   # all trees
TPA_5IN = "tpa5_ac"        # trees 5 in DBH and up
# tpa_all_ac is NOT used: it includes seedlings (sim: tpa_all = trees + seedlings).

# Per-test run settings that decide whether two tests can share one sim run.
RUN_KEYS = ("stand", "light", "years", "seed", "threads", "start_year", "set", "params", "check")

# Seconds per simulated year at 8 threads. Rough interpolation between the
# measured 1.3 s/yr at 16 threads and 12 s/yr at 1 thread. Used for dry-run estimates only.
EST_SECONDS_PER_YEAR_8T = 2.0


# ---------------------------------------------------------------- config


def fail_config(msg: str) -> None:
    raise SystemExit(f"tests.json: {msg}")


def load_config(path: Path) -> tuple[dict, list[dict]]:
    """Return (defaults, normalized tests). Raises SystemExit on a bad config."""
    try:
        raw = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise SystemExit(f"cannot read {path}: {exc}") from exc
    defaults = raw.get("defaults", {})
    tests: list[dict] = []
    seen: set[str] = set()
    for item in raw.get("tests", []):
        t = normalize_test(item, defaults)
        if t["name"] in seen:
            fail_config(f"duplicate test name {t['name']!r}")
        seen.add(t["name"])
        tests.append(t)
    return defaults, tests


def normalize_test(item: dict, defaults: dict) -> dict:
    name = item.get("name", "")
    if not name or not all(c.isalnum() or c in "_-" for c in name):
        fail_config(f"bad test name {name!r} (use letters, digits, _ or -)")
    compare = item.get("compare")
    if compare is not None:
        compare = {
            "age_window": list(compare.get("age_window", [0, None])),
            "metrics": list(compare.get("metrics", ["ba", "tpa"])),
            "tolerance_pct": float(compare.get("tolerance_pct", 25)),
            "min_pass_fraction": float(compare.get("min_pass_fraction", 1.0)),
        }
        for metric in compare["metrics"]:
            if metric not in ("ba", "tpa"):
                fail_config(f"{name}: unknown metric {metric!r}")
    t = {
        "name": name,
        "description": item.get("description", ""),
        "stand": item.get("stand", defaults.get("stand", "pasture")),
        "light": item.get("light", defaults.get("light", "c2")),
        "years": int(item.get("years", 0)),
        "seed": int(item.get("seed", defaults.get("seed", 1))),
        "threads": int(item.get("threads", defaults.get("threads", 8))),
        "start_year": int(item.get("start_year", defaults.get("start_year", 2000))),
        "set": {str(k): str(v) for k, v in item.get("set", {}).items()},
        "params": item.get("params"),
        "check": bool(item.get("check", False)),
        "compare": compare,
    }
    if t["years"] <= 0:
        fail_config(f"{name}: years must be > 0")
    return t


def run_key(t: dict) -> str:
    return json.dumps({k: t[k] for k in RUN_KEYS}, sort_keys=True)


def run_dir_for(t: dict) -> Path:
    return OUT_DIR / t["name"] / f"{t['stand']}_{t['light']}_y{t['years']}_s{t['seed']}_t{t['threads']}"


def sim_command(sim: Path, t: dict, out_dir: Path, registry: Path) -> list[str]:
    cmd = [str(sim), "run", "--registry", str(registry)]
    if t["params"]:
        cmd += ["--params", str(REPO / t["params"])]
    cmd += [
        "--light", t["light"],
        "--years", str(t["years"]),
        "--seed", str(t["seed"]),
        "--threads", str(t["threads"]),
        "--stand", t["stand"],
        "--start-year", str(t["start_year"]),
        "--out", str(out_dir),
    ]
    if t["check"]:
        cmd.append("--check")
    for name in sorted(t["set"]):
        cmd += ["--set", f"{name}={t['set'][name]}"]
    return cmd


# ---------------------------------------------------------------- observations


def parse_float(text: str | None) -> float | None:
    s = (text or "").strip()
    if not s:
        return None
    try:
        return float(s)
    except ValueError:
        return None


def parse_int(text: str | None) -> int | None:
    value = parse_float(text)
    return None if value is None else int(round(value))


def observation_age_window(row: dict) -> tuple[int, int | None] | None:
    """(lo, hi) stand age in years; hi is None when open-ended. None when no age is given."""
    exact = parse_int(row.get("stand_age_yr"))
    if exact is not None:
        return exact, exact
    lo = parse_int(row.get("age_min_yr"))
    if lo is None:
        return None
    return lo, parse_int(row.get("age_max_yr"))


def load_observations(path: Path) -> list[dict]:
    """Measured rows with status verified or project_extract and an age. Model rows are excluded."""
    usable = []
    with path.open(newline="", encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            if row.get("status", "").strip() not in ("verified", "project_extract"):
                continue
            if not row.get("data_kind", "").strip().startswith("measured"):
                continue
            window = observation_age_window(row)
            if window is None:
                continue
            usable.append({"row": row, "lo": window[0], "hi": window[1]})
    return usable


def window_inside(lo: int, hi: int | None, test_lo: int, test_hi: int | None) -> bool:
    if lo < test_lo:
        return False
    if test_hi is None:
        return True
    return hi is not None and hi <= test_hi


def sim_column(metric: str, min_dbh: float | None) -> tuple[str | None, str | None]:
    """Pick the sim column for an observation's minimum DBH. Returns (column, skip reason)."""
    if min_dbh is None:
        return None, "minimum DBH not reported"
    if abs(min_dbh - 5.0) < 1e-9:
        return (BA_5IN if metric == "ba" else TPA_5IN), None
    if min_dbh < 5.0:
        if metric == "ba":
            return BA_ALL, None
        return None, f"no sim TPA for minimum DBH {min_dbh:g} in (sim TPA columns are 5 in+ or include seedlings)"
    return None, f"minimum DBH {min_dbh:g} in is above the 5 in sim column"


# ---------------------------------------------------------------- sim output


def load_stand_by_age(path: Path, start_year: int) -> dict[int, dict[str, float]]:
    by_age: dict[int, dict[str, float]] = {}
    with path.open(newline="", encoding="utf-8") as fh:
        for row in csv.DictReader(fh):
            age = int(row["year"]) - start_year
            by_age[age] = {
                BA_5IN: float(row[BA_5IN]),
                BA_ALL: float(row[BA_ALL]),
                TPA_5IN: float(row[TPA_5IN]),
            }
    return by_age


def read_manifest(run_dir: Path) -> dict:
    try:
        return json.loads((run_dir / "manifest.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}


def compare_run(t: dict, run_dir: Path, observations: list[dict]) -> dict:
    """Compare one test's stand output with the observations. Returns a result dict."""
    spec = t["compare"]
    tol = spec["tolerance_pct"]
    test_lo, test_hi = spec["age_window"][0], spec["age_window"][1]
    by_age = load_stand_by_age(run_dir / "stand_annual.csv", t["start_year"])
    horizon = max(by_age) if by_age else -1

    comparisons: list[dict] = []
    skipped: list[dict] = []
    outside: list[str] = []
    for obs in observations:
        row = obs["row"]
        lo, hi = obs["lo"], obs["hi"]
        if not window_inside(lo, hi, test_lo, test_hi):
            continue
        ages = [a for a in by_age if a >= lo and (hi is None or a <= hi)]
        label = row["id"]
        if not ages:
            outside.append(label)
            continue
        age_text = f"{lo}" if hi == lo else f"{lo}-{'open' if hi is None else hi}"
        for metric in spec["metrics"]:
            if metric == "ba":
                value_text, min_text = row.get("ba_ft2_ac"), row.get("ba_min_dbh_in")
            else:
                value_text, min_text = row.get("tpa"), row.get("tpa_min_dbh_in")
            obs_value = parse_float(value_text)
            base = {
                "obs_id": label,
                "source": row.get("source", "").strip(),
                "metric": metric,
                "obs_age": age_text,
                "obs_data_kind": row.get("data_kind", "").strip(),
                "obs_status": row.get("status", "").strip(),
                "obs_min_dbh_in": parse_float(min_text),
            }
            if obs_value is None:
                skipped.append({**base, "reason": "no value for this metric"})
                continue
            column, reason = sim_column(metric, base["obs_min_dbh_in"])
            if column is None:
                skipped.append({**base, "obs_value": obs_value, "reason": reason})
                continue
            values = [by_age[a][column] for a in ages]
            sim_mean = sum(values) / len(values)
            band_lo = obs_value * (1 - tol / 100.0)
            band_hi = obs_value * (1 + tol / 100.0)
            comparisons.append({
                **base,
                "sim_column": column,
                "sim_ages": f"{min(ages)}-{max(ages)} ({len(ages)} yr)",
                "obs_value": obs_value,
                "sim_value": round(sim_mean, 3),
                "band_lo": round(band_lo, 3),
                "band_hi": round(band_hi, 3),
                "passed": band_lo <= sim_mean <= band_hi,
            })

    passed = sum(1 for c in comparisons if c["passed"])
    return {
        "tolerance_pct": tol,
        "age_window": [test_lo, test_hi],
        "sim_horizon_age": horizon,
        "n_observations_in_window": sum(
            1 for o in observations if window_inside(o["lo"], o["hi"], test_lo, test_hi)
        ),
        "n_compared": len(comparisons),
        "n_passed": passed,
        "fraction_passed": (passed / len(comparisons)) if comparisons else None,
        "n_skipped": len(skipped),
        "outside_horizon": outside,
        "comparisons": comparisons,
        "skipped": skipped,
    }


# ---------------------------------------------------------------- execution


def execute(sim: Path, t: dict, run_dir: Path, registry: Path) -> dict:
    if run_dir.exists():
        shutil.rmtree(run_dir)
    run_dir.mkdir(parents=True)
    cmd = sim_command(sim, t, run_dir, registry)
    started = time.monotonic()
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, cwd=REPO)
        code, stdout, stderr = proc.returncode, proc.stdout, proc.stderr
    except OSError as exc:
        code, stdout, stderr = 127, "", str(exc)
    elapsed = time.monotonic() - started
    (run_dir.parent / "sim.log").write_text(
        "$ " + shlex.join(cmd) + f"\n\nexit {code}, {elapsed:.1f} s\n\n--- stdout ---\n{stdout}\n--- stderr ---\n{stderr}\n",
        encoding="utf-8",
    )
    return {
        "command": shlex.join(cmd),
        "return_code": code,
        "elapsed_s": round(elapsed, 2),
        "stdout": stdout.strip(),
        "stderr": stderr.strip(),
    }


def judge(t: dict, run: dict, cmp: dict | None) -> str:
    if t["check"] and run["return_code"] != 0:
        return "fail"
    if run["return_code"] != 0:
        return "error"
    if t["compare"] is None:
        return "pass"
    if not (run["run_dir_ok"]):
        return "error"
    if cmp is None or cmp["n_compared"] == 0:
        return "no_data"
    if cmp["fraction_passed"] + 1e-12 >= t["compare"]["min_pass_fraction"]:
        return "pass"
    return "fail"


# ---------------------------------------------------------------- reporting


def fmt(x, digits: int = 1) -> str:
    return "-" if x is None else f"{x:.{digits}f}"


def write_reports(results: list[dict], sim: Path, registry: Path) -> None:
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    git = next((r["manifest"].get("git_commit") for r in results if r.get("manifest")), None)
    summary = {
        "pass": sum(r["status"] == "pass" for r in results),
        "fail": sum(r["status"] == "fail" for r in results),
        "error": sum(r["status"] == "error" for r in results),
        "no_data": sum(r["status"] == "no_data" for r in results),
        "not_run": sum(r["status"] == "not_run" for r in results),
    }
    doc = {
        "sim": str(sim.relative_to(REPO)) if sim.is_relative_to(REPO) else str(sim),
        "registry": str(registry.relative_to(REPO)),
        "sim_git_commit": git,
        "summary": summary,
        "tests": results,
    }
    (OUT_DIR / "report.json").write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")

    lines = [
        "# Research comparison report",
        "",
        f"Sim: `{doc['sim']}` (git {git or 'unknown'}). Registry: `{doc['registry']}`.",
        "",
        "| test | status | years | seed | compared | passed | fraction | runtime s |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for r in results:
        cmp = r.get("compare") or {}
        lines.append(
            f"| {r['name']} | {r['status']} | {r['years']} | {r['seed']} | "
            f"{cmp.get('n_compared', '-')} | {cmp.get('n_passed', '-')} | "
            f"{fmt(cmp.get('fraction_passed'), 3)} | {fmt(r.get('elapsed_s'))} |"
        )
    lines.append("")
    for r in results:
        lines += [f"## {r['name']}", "", r["description"], "", f"Status: **{r['status']}**", ""]
        if r.get("note"):
            lines += [f"Note: {r['note']}", ""]
        if r.get("command"):
            lines += ["Command:", "", "```", r["command"], "```", ""]
        cmp = r.get("compare")
        if cmp:
            lines += [
                f"Tolerance +/-{cmp['tolerance_pct']:g}%. Age window {cmp['age_window'][0]}-"
                f"{'open' if cmp['age_window'][1] is None else cmp['age_window'][1]}. "
                f"Sim horizon age {cmp['sim_horizon_age']}. Observations in window: "
                f"{cmp['n_observations_in_window']}. Compared: {cmp['n_compared']}. "
                f"Fraction passed: {fmt(cmp['fraction_passed'], 3)}. Skipped: {cmp['n_skipped']}. "
                f"Outside horizon: {len(cmp['outside_horizon'])}.",
                "",
            ]
            if cmp["comparisons"]:
                lines += [
                    "| obs id | source | metric | obs age | sim ages | sim column | observed | sim mean | band | pass |",
                    "|---|---|---|---|---|---|---|---|---|---|",
                ]
                for c in cmp["comparisons"]:
                    lines.append(
                        f"| {c['obs_id']} | {c['source'][:40]} | {c['metric']} | {c['obs_age']} | {c['sim_ages']} | "
                        f"{c['sim_column']} | {c['obs_value']:g} | {c['sim_value']:g} | "
                        f"{c['band_lo']:g}-{c['band_hi']:g} | {'yes' if c['passed'] else 'no'} |"
                    )
                lines.append("")
            if cmp["skipped"]:
                lines += ["Skipped comparisons (reason):", ""]
                for s in cmp["skipped"][:50]:
                    lines.append(f"- {s['obs_id']} {s['metric']}: {s['reason']}")
                if len(cmp["skipped"]) > 50:
                    lines.append(f"- ... {len(cmp['skipped']) - 50} more in report.json")
                lines.append("")
        if r.get("stderr"):
            lines += ["Sim stderr (last lines):", "", "```", "\n".join(r["stderr"].splitlines()[-15:]), "```", ""]
    (OUT_DIR / "report.md").write_text("\n".join(lines) + "\n", encoding="utf-8")


# ---------------------------------------------------------------- main


def main(argv: list[str] | None = None) -> int:
    p = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    p.add_argument("--tests", type=Path, default=TESTS_PATH, help="tests file (default: tests.json next to this script)")
    p.add_argument("--only", action="append", default=[], metavar="NAME", help="run only this test (repeatable)")
    p.add_argument("--list", action="store_true", help="list tests and exit")
    p.add_argument("--dry-run", action="store_true", help="print sim commands without running them")
    p.add_argument("--sim", type=Path, default=None, help="sim binary (default from tests.json)")
    args = p.parse_args(argv)

    if sys.version_info < (3, 11):
        raise SystemExit("python3 3.11 or later is required")

    defaults, tests = load_config(args.tests)
    sim = args.sim or (REPO / defaults["sim"])
    registry = REPO / defaults["registry"]
    obs_path = REPO / defaults["observations"]

    known = {t["name"] for t in tests}
    for name in args.only:
        if name not in known:
            print(f"unknown test {name!r}; use --list", file=sys.stderr)
            return 2
    selected = [t for t in tests if not args.only or t["name"] in args.only]

    if args.list:
        print(f"{'name':<24} {'stand':<8} {'light':<5} {'years':>5} {'seed':>4} {'check':<5} compare")
        for t in selected:
            cmp = "invariants only" if t["compare"] is None else (
                f"age {t['compare']['age_window'][0]}-"
                f"{'open' if t['compare']['age_window'][1] is None else t['compare']['age_window'][1]}, "
                f"tol +/-{t['compare']['tolerance_pct']:g}%")
            print(f"{t['name']:<24} {t['stand']:<8} {t['light']:<5} {t['years']:>5} {t['seed']:>4} "
                  f"{str(t['check']):<5} {cmp}")
        return 0

    if args.dry_run:
        first_for_key: dict[str, str] = {}
        for t in selected:
            key = run_key(t)
            cmd = sim_command(sim, t, run_dir_for(t), registry)
            est = t["years"] * EST_SECONDS_PER_YEAR_8T
            share = first_for_key.get(key)
            print(f"# {t['name']}" + (f" (same run as {share}, will reuse)" if share else ""))
            print(f"# run dir: {run_dir_for(t)}  est. {est:.0f} s at 8 threads (rough)")
            print(shlex.join(cmd))
            print()
            first_for_key.setdefault(key, t["name"])
        return 0

    if not sim.exists():
        raise SystemExit(f"sim binary not found: {sim}")
    observations = load_observations(obs_path) if any(t["compare"] for t in selected) else []

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    done_runs: dict[str, tuple[str, Path, dict]] = {}
    results: list[dict] = []
    for t in selected:
        test_out = OUT_DIR / t["name"]
        test_out.mkdir(parents=True, exist_ok=True)
        key = run_key(t)
        shared_from = None
        if key in done_runs:
            shared_from, run_dir, run = done_runs[key][0], done_runs[key][1], done_runs[key][2]
            run = dict(run)
        else:
            run_dir = run_dir_for(t)
            run = execute(sim, t, run_dir, registry)
            done_runs[key] = (t["name"], run_dir, run)
        run["run_dir_ok"] = (run_dir / "stand_annual.csv").exists()
        if run["return_code"] == 0 and t["check"] and not (run_dir / "checks.csv").exists():
            run["stderr"] += "\nchecks.csv missing"

        cmp = None
        if t["compare"] is not None and run["return_code"] == 0 and run["run_dir_ok"]:
            cmp = compare_run(t, run_dir, observations)
        status = judge(t, run, cmp)
        note = f"Shares its sim run with {shared_from}." if shared_from else ""
        results.append({
            "name": t["name"],
            "description": t["description"],
            "status": status,
            "note": note,
            "stand": t["stand"],
            "light": t["light"],
            "years": t["years"],
            "seed": t["seed"],
            "threads": t["threads"],
            "check": t["check"],
            "set": t["set"],
            "params": t["params"],
            "run_dir": str(run_dir.relative_to(HERE)),
            "command": run["command"],
            "return_code": run["return_code"],
            "elapsed_s": run["elapsed_s"],
            "stderr": run["stderr"],
            "manifest": read_manifest(run_dir),
            "compare": cmp,
        })
        print(f"{t['name']}: {status}" + (f" ({cmp['n_passed']}/{cmp['n_compared']} compared pass)" if cmp else ""),
              flush=True)

    write_reports(results, sim, registry)
    print(f"wrote {OUT_DIR / 'report.md'} and {OUT_DIR / 'report.json'}")
    bad = [r for r in results if r["status"] in ("fail", "error")]
    return 1 if bad else 0


if __name__ == "__main__":
    raise SystemExit(main())
