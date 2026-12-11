#!/usr/bin/env python3
"""Build the run-browser data for tools/doe/site/.

Reads every run folder under tools/doe/runs/<stage>/<point>/ (manifest.json, stand_annual.csv,
comparison.json when present) and the results_<stage>.csv files, and writes:

  site/data/index.json      one row per run: stage, point, loss and parts, provenance, status
  site/data/<stage>.json    per-run series (columns as arrays) and observation comparisons
  site/data/registry.json   registry defaults (value column) for the diff view

Run it again whenever new runs finish. It skips nothing, so it is cheap to rerun on the whole tree.
Serve the page with:  cd tools/doe/site && python3 -m http.server 8790
"""
import csv, json, math, re
from datetime import datetime
from pathlib import Path

DIR = Path(__file__).resolve().parent
RUNS = DIR / "runs"
SITE = DIR / "site"
DATA = SITE / "data"
REGISTRY = DIR.parents[0] / "tuning" / "registry.csv"

# Runs known not to be comparable with the current engine. Keyed by git commit prefix, with the reason.
KNOWN_BAD = {
    "__note__": "Add entries here when a run or commit range is not comparable (e.g. c3 panic, light fix).",
}

SERIES = ["ba5_ft2_ac", "tpa5_ac", "qmd5_in", "ht5_ft", "lai", "seedlings_ac", "tpa_all_ac",
          "ba_all_ft2_ac", "dead_starve_ac", "dead_background_ac", "dead_size_ac", "npp_lbc_ac_yr"]
START_YEAR = 2000


def read_results():
    """point -> results row (strings), across every results_<stage>.csv."""
    rows = {}
    for path in sorted(DIR.glob("results_*.csv")):
        for r in csv.DictReader(path.open()):
            rows[(r["stage"], r["point"])] = r
    return rows


def to_float(x):
    try:
        v = float(x)
        return v if math.isfinite(v) else None
    except (TypeError, ValueError):
        return None


def parse_age(s):
    """'31-50' -> (31, 50); '150-open' -> (150, horizon); anything else -> None."""
    m = re.match(r"^\s*(\d+)\s*-\s*(\d+|open)\s*$", str(s))
    if not m:
        return None
    lo = int(m.group(1))
    hi = 250 if m.group(2) == "open" else int(m.group(2))
    return lo, hi


def read_stand(path):
    """Stand series as {column: [values]} plus ages (years since start)."""
    out = {"age": []}
    cols = {c: [] for c in SERIES}
    for r in csv.DictReader(path.open()):
        out["age"].append(int(r["year"]) - START_YEAR)
        for c in SERIES:
            if c == "lai":
                cols[c].append(to_float(r.get("lai")))
            elif c == "ht5_ft":
                cols[c].append(to_float(r.get("ht5_ft")))
            else:
                cols[c].append(to_float(r.get(c)))
    out.update(cols)
    return out


def read_comparison(path):
    d = json.loads(path.read_text())
    comps = []
    for c in d.get("comparisons", []):
        age = parse_age(c.get("obs_age"))
        comps.append({
            "obs_id": c.get("obs_id"), "source": c.get("source"), "metric": c.get("metric"),
            "age_lo": age[0] if age else None, "age_hi": age[1] if age else None,
            "obs_age": c.get("obs_age"), "obs_value": c.get("obs_value"), "sim_value": c.get("sim_value"),
            "band_lo": c.get("band_lo"), "band_hi": c.get("band_hi"), "passed": bool(c.get("passed")),
            "sim_column": c.get("sim_column"), "sim_ages": c.get("sim_ages"),
        })
    skipped = [{"obs_id": s.get("obs_id"), "metric": s.get("metric"), "obs_age": s.get("obs_age"),
                "reason": s.get("reason")} for s in d.get("skipped", [])]
    return {
        "tolerance_pct": d.get("tolerance_pct"), "n_compared": d.get("n_compared"),
        "n_passed": d.get("n_passed"), "n_skipped": d.get("n_skipped"),
        "comparisons": comps, "skipped": skipped,
    }


def loss_from_comparison(comp):
    """Same scoring as doe.py loss_from_comparison, so the browser and the DOE agree."""
    parts = {"ba": [], "tpa": []}
    for c in comp["comparisons"]:
        if c["sim_value"] is None or c["obs_value"] is None or c["metric"] not in parts:
            continue
        r = math.log((c["sim_value"] + 1.0) / (c["obs_value"] + 1.0))
        parts[c["metric"]].append(r * r)
    means = [sum(v) / len(v) for v in parts.values() if v]
    loss = sum(means) / len(means) if means else None
    return {
        "loss": loss,
        "rmse_log_ba": math.sqrt(sum(parts["ba"]) / len(parts["ba"])) if parts["ba"] else None,
        "rmse_log_tpa": math.sqrt(sum(parts["tpa"]) / len(parts["tpa"])) if parts["tpa"] else None,
        "n_ba": len(parts["ba"]), "n_tpa": len(parts["tpa"]),
    }


def registry_defaults():
    out = {}
    with REGISTRY.open() as fh:
        for r in csv.DictReader(fh):
            out[r["name"]] = {"value": r.get("value") or None, "lo": r.get("lo"), "hi": r.get("hi"),
                              "kind": r.get("kind"), "status": r.get("status")}
    return out


def finished_time(run_dir):
    """Local time the run's output was last written (manifest or stand file, whichever is later).

    The simulator does not record a finish time, so this uses file modification times.
    They change if the folder is copied or touched; a recorded timestamp would be better.
    """
    stamps = [run_dir / n for n in ("manifest.json", "stand_annual.csv") if (run_dir / n).exists()]
    if not stamps:
        return None
    return datetime.fromtimestamp(max(p.stat().st_mtime for p in stamps)).isoformat(timespec="minutes")


def build_voxels(run_dir, out_path):
    """Aggregate a voxels.csv (from sim --voxels-out, light c1) per year.

    Writes {"years": [...], "n": grid side, "voxel_m": ..., "height_m": [...], "top": {year: [...]},
    "layers": {year: [...]}} where top is the column optical depth sum(k_per_m * voxel_m) over z
    per (ix, iy), row-major, and layers is the mean k_per_m of occupied voxels per z layer.
    """
    path = run_dir / "voxels.csv"
    if not path.exists():
        return False
    cols = {}   # year -> {(ix,iy): depth}
    layer = {}  # year -> {iz: [sum k, count]}
    n = 0
    voxel_m = None
    z_of = {}
    for r in csv.DictReader(path.open()):
        y = int(r["year"]); ix = int(r["ix"]); iy = int(r["iy"]); iz = int(r["iz"])
        k = float(r["k_per_m"]); vm = float(r["voxel_m"])
        voxel_m = vm
        n = max(n, ix + 1, iy + 1)
        z_of[iz] = float(r["z_m"])
        cols.setdefault(y, {})
        cols[y][(ix, iy)] = cols[y].get((ix, iy), 0.0) + k * vm
        lay = layer.setdefault(y, {})
        acc = lay.setdefault(iz, [0.0, 0])
        acc[0] += k; acc[1] += 1
    if not cols:
        return False
    years = sorted(cols)
    zs = sorted(z_of)
    top = {}
    layers = {}
    for y in years:
        grid = [0.0] * (n * n)
        for (ix, iy), v in cols[y].items():
            grid[iy * n + ix] = round(v, 3)
        top[str(y)] = grid
        layers[str(y)] = [round(layer[y][iz][0] / layer[y][iz][1], 4) if iz in layer[y] else 0.0 for iz in zs]
    out = {"years": years, "n": n, "voxel_m": voxel_m, "height_m": [round(z_of[iz], 2) for iz in zs],
           "top": top, "layers": layers}
    out_path.write_text(json.dumps(out, separators=(",", ":")))
    return True


def run_light(run_dir, res):
    """Light engine of a run: run_config.json (written by doe.py), else the results row,
    else c1 when the run exported voxels (a hand run), else c2 (older DOE runs)."""
    cfg = run_dir / "run_config.json"
    if cfg.exists():
        try:
            return json.loads(cfg.read_text())["light"]
        except (ValueError, KeyError):
            pass
    if res and res.get("light"):
        return res["light"]
    return "c1" if (run_dir / "voxels.csv").exists() else "c2"


def build_points3d(run_dir, stage, point):
    """Write per-year voxel point lists for the 3D viewer from runs/.../voxels.csv.

    vox3d_<stage>_<point>.json lists the years and voxel size. vox3d_<stage>_<point>_<year>.json
    holds a flat array of [x_m, y_m, z_m, k_per_m, dominant_tree] for every occupied voxel (k > 0).
    """
    path = run_dir / "voxels.csv"
    if not path.exists():
        return False
    by_year = {}
    voxel_m = None
    for r in csv.DictReader(path.open()):
        k = float(r["k_per_m"])
        if k <= 0.0:
            continue
        y = int(r["year"])
        voxel_m = float(r["voxel_m"])
        by_year.setdefault(y, []).extend((round(float(r["x_m"]), 3), round(float(r["y_m"]), 3),
                                          round(float(r["z_m"]), 3), round(k, 5), int(r["dominant_tree"])))
    if not by_year:
        return False
    years = sorted(by_year)
    for y in years:
        out = DATA / f"vox3d_{stage}_{point}_{y}.json"
        out.write_text(json.dumps({"year": y, "voxel_m": voxel_m, "pts": by_year[y]}, separators=(",", ":")))
    (DATA / f"vox3d_{stage}_{point}.json").write_text(json.dumps({"years": years, "voxel_m": voxel_m}))
    return True


def main():
    DATA.mkdir(parents=True, exist_ok=True)
    results = read_results()
    index = []
    by_stage = {}
    for stage_dir in sorted(p for p in RUNS.iterdir() if p.is_dir()):
        stage = stage_dir.name
        for run_dir in sorted(p for p in stage_dir.iterdir() if p.is_dir()):
            point = run_dir.name
            man_path = run_dir / "manifest.json"
            manifest = json.loads(man_path.read_text()) if man_path.exists() else {}
            res = results.get((stage, point), {})
            comp_path = run_dir / "comparison.json"
            comp = read_comparison(comp_path) if comp_path.exists() else None
            scored = loss_from_comparison(comp) if comp else {"loss": None, "rmse_log_ba": None,
                                                              "rmse_log_tpa": None, "n_ba": 0, "n_tpa": 0}
            # results CSV loss, if present, is what the DOE recorded; keep both so disagreements show
            csv_loss = to_float(res.get("loss")) if res else None
            status = "ok" if comp and scored["loss"] is not None else "no comparison"
            if res and res.get("returncode") not in (None, "", "0"):
                status = f"failed (exit {res.get('returncode')})"
            commit = manifest.get("git_commit", "")
            light = run_light(run_dir, res)
            bad = [v for k, v in KNOWN_BAD.items() if k != "__note__" and commit.startswith(k)]
            entry = {
                "stage": stage, "point": point, "status": status,
                "loss": scored["loss"] if scored["loss"] is not None else csv_loss,
                "loss_csv": csv_loss,
                "rmse_log_ba": scored["rmse_log_ba"], "rmse_log_tpa": scored["rmse_log_tpa"],
                "n_ba": scored["n_ba"], "n_tpa": scored["n_tpa"],
                "n_compared": comp["n_compared"] if comp else None,
                "n_passed": comp["n_passed"] if comp else None,
                "light": light,
                "years": manifest.get("years"), "seed": manifest.get("seed"),
                "git_commit": commit, "params_hash": manifest.get("params_hash"),
                "registry_version": manifest.get("registry_version"),
                "sun_config": manifest.get("sun_config"), "initial_stand": manifest.get("initial_stand"),
                "known_bad": bad[0] if bad else None,
                "seconds": to_float(res.get("seconds")) if res else None,
                "finished": finished_time(run_dir),
                "params": {k[2:]: to_float(v) for k, v in res.items() if k.startswith("p_")} if res else {},
            }
            index.append(entry)
            has_vox = build_voxels(run_dir, DATA / f"vox_{stage}_{point}.json")
            if has_vox:
                build_points3d(run_dir, stage, point)
            entry["has_voxels"] = has_vox
            if (run_dir / "stand_annual.csv").exists():
                by_stage.setdefault(stage, {})[point] = {
                    "series": read_stand(run_dir / "stand_annual.csv"),
                    "comparison": comp,
                }
    (DATA / "index.json").write_text(json.dumps({"runs": index}, separators=(",", ":")))
    for stage, runs in by_stage.items():
        (DATA / f"{stage}.json").write_text(json.dumps({"runs": runs}, separators=(",", ":")))
    (DATA / "registry.json").write_text(json.dumps(registry_defaults(), separators=(",", ":")))
    print(f"indexed {len(index)} runs in {len(by_stage)} stages -> {DATA}")


if __name__ == "__main__":
    main()
