#!/usr/bin/env python3
"""Batch adapter for the beta simulator (ne-beta `sim run`), used by T37 stage A (Morris, LHS).

  from runner_beta import run_beta
  r = run_beta({"fertility": 1.1, "stem_fraction": 0.3}, seed=1, years=1)
  r.outputs     # {target_id: [value per stand]} from targets_beta, via grading.stand_outputs

Parameter vector: {name: value} over the registry's tuned rows only. Fixed and config rows come
from the registry as they are. Pending rows (no value yet) are left out of the parameter file, so
the sim uses its own defaults for them.

Cache key: the manifest hash that `sim export-manifest` writes without running the model, so the
key is known before a run starts. After `sim run`, its manifest.json must carry the same hash, or
the run is refused. The cache lives in CACHE/<hash>/ (run files, params.txt, done.json). A repeat
call with the same hash returns the cached files and starts no run.

Ages: the sim writes calendar years from --start-year (default 2000, fixed here as START_YEAR,
because manifest.json does not record it). grading.stand_outputs reads the year column as the stand
age that the targets name, so rows are passed on with year = calendar year - START_YEAR.

The sim binary is tools/ne-beta/target/release/sim (build with `cargo build --release` in that
folder). The alpha path (runner.py, run_tuning.py) is separate and unchanged.

Only the standard library and the tuning modules are used.
"""
from __future__ import annotations

import csv
import json
import os
import shutil
import subprocess
import time
import uuid
from concurrent.futures import ThreadPoolExecutor
from dataclasses import dataclass, field
from pathlib import Path

import grading
import registry as reg
from targets_beta import build_targets

HERE = Path(__file__).resolve().parent
SIM_BIN = HERE.parent / "ne-beta" / "target" / "release" / "sim"
REGISTRY = HERE / "registry.csv"
DEFAULT_CACHE = HERE / "out" / "beta_cache"
LIGHT = "c2"
STAND = "demo"
START_YEAR = 2000          # sim default for --start-year; not recorded in manifest.json
MAX_WORKERS = 32
DONE_NAME = "done.json"
PARAMS_NAME = "params.txt"
SIM_STAND_COLUMNS = ("year", "stand_id", "seed", "ba5_ft2_ac", "qmd5_in", "tpa5_ac", "ht5_ft",
                     "saw_ft2_ac")
# sim column -> the name grading.COLUMN_ALIASES reads (the sim's names have units appended)
SIM_TO_GRADING = {"tpa5_ac": "tpa5", "ba5_ft2_ac": "ba5", "qmd5_in": "qmd5",
                  "ht5_ft": "mean_ht5", "saw_ft2_ac": "saw_ba"}


@dataclass
class BetaRun:
    key: str
    status: str                       # "cached" or "ran"
    out_dir: str
    stand_rows: list                  # one dict per logged year; "year" is the stand age
    outputs: dict                     # {target_id: [value per stand]} for targets_beta
    seconds: float = 0.0
    extra: dict = field(default_factory=dict)


# ------------------------------------------------------------ parameter text
def param_text(vector: dict, rows: list[dict]) -> str:
    """Parameter file text: the registry's values, with `vector` replacing tuned rows.

    Raises KeyError for a name that is not a tuned registry row, and ValueError for a value
    outside its [lo, hi] range. Pending rows (value_num is None) are left out.
    """
    tuned = {r["name"]: r for r in rows if r["kind"] == "tuned"}
    unknown = sorted(set(vector) - set(tuned))
    if unknown:
        raise KeyError(f"not tuned registry rows: {unknown}")
    for name, value in vector.items():
        row = tuned[name]
        v = float(value)
        if row["lo_num"] is not None and v < row["lo_num"]:
            raise ValueError(f"{name} = {v} below lo {row['lo_num']}")
        if row["hi_num"] is not None and v > row["hi_num"]:
            raise ValueError(f"{name} = {v} above hi {row['hi_num']}")
    lines = ["# beta parameter file written by runner_beta.py"]
    for r in rows:
        if r["name"] in vector:
            value = float(vector[r["name"]])
        elif r["value_num"] is None:
            continue                  # pending: no value yet
        else:
            value = r["value_num"]
        lines.append(f"{r['name']} = {value:.10g}")
    return "\n".join(lines) + "\n"


# ---------------------------------------------------------------- sim calls
def _sim(argv: list[str], timeout) -> str:
    if not Path(argv[0]).is_file():
        raise FileNotFoundError(f"sim binary not found: {argv[0]} (run `cargo build --release` in tools/ne-beta)")
    proc = subprocess.run(argv, capture_output=True, text=True, timeout=timeout)
    if proc.returncode != 0:
        tail = (proc.stderr or proc.stdout or "")[-2000:]
        raise RuntimeError(f"{argv[1]} failed with code {proc.returncode}: {tail}")
    return proc.stdout


def _common(sim, registry, params_path, seed, years) -> list[str]:
    return ["--registry", str(registry), "--params", str(params_path), "--light", LIGHT,
            "--years", str(int(years)), "--seed", str(int(seed)), "--threads", "1",
            "--stand", STAND, "--start-year", str(START_YEAR)]


def _manifest_hash(path: Path) -> str:
    data = json.loads(path.read_text())
    value = data.get("manifest_hash")
    if not value:
        raise RuntimeError(f"{path}: no manifest_hash")
    return str(value)


def _read_run(key: str, status: str, folder: Path, seconds: float) -> BetaRun:
    with (folder / "stand_annual.csv").open(newline="") as fh:
        reader = csv.DictReader(fh)
        raw = list(reader)
    missing = [c for c in SIM_STAND_COLUMNS if c not in (reader.fieldnames or [])]
    if missing:
        raise RuntimeError(f"{folder}/stand_annual.csv lacks columns {missing}")
    if raw and int(float(raw[0]["year"])) != START_YEAR:
        raise RuntimeError(f"first logged year {raw[0]['year']} is not START_YEAR {START_YEAR}")
    rows = []
    for r in raw:
        row = {"stand_id": r["stand_id"], "year": str(int(float(r["year"])) - START_YEAR)}
        for sim_col, grade_col in SIM_TO_GRADING.items():
            row[grade_col] = r[sim_col]
        rows.append(row)
    outputs = grading.stand_outputs(rows, build_targets())
    return BetaRun(key=key, status=status, out_dir=str(folder), stand_rows=rows,
                   outputs=outputs, seconds=seconds)


# ------------------------------------------------------------------ the run
def run_beta(vector: dict, seed: int, years: int = 1, cache_dir=DEFAULT_CACHE,
             registry=REGISTRY, sim=SIM_BIN, timeout=None) -> BetaRun:
    """Run (or fetch from cache) one beta simulation of the demo stand on C2, one thread."""
    t0 = time.monotonic()
    cache = Path(cache_dir)
    cache.mkdir(parents=True, exist_ok=True)
    sim = Path(sim)
    rows = reg.load_registry(Path(registry))
    text = param_text(vector, rows)
    work = cache / f"work-{uuid.uuid4().hex[:12]}"
    work.mkdir()
    try:
        params = work / PARAMS_NAME
        params.write_text(text)
        problems = reg.check_params(rows, params)
        if problems:
            raise ValueError("parameter file rejected: " + "; ".join(problems))
        common = _common(sim, registry, params, seed, years)

        pre = work / "export_manifest.json"
        _sim([str(sim), "export-manifest", *common, "--out", str(pre)], timeout)
        # manifest.json does not record --start-year or --years, so they go into the key.
        key = f"{_manifest_hash(pre)}-y{START_YEAR}-n{int(years)}"
        final = cache / key
        if (final / DONE_NAME).is_file():
            return _read_run(key, "cached", final, time.monotonic() - t0)

        run_dir = work / "run"
        run_dir.mkdir()
        _sim([str(sim), "run", *common, "--out", str(run_dir)], timeout)
        engine = _manifest_hash(run_dir / "manifest.json")
        if engine != key.split("-y")[0]:
            raise RuntimeError(f"manifest hash changed between export and run: {key} vs {engine}")
        shutil.copy(params, run_dir / PARAMS_NAME)
        (run_dir / DONE_NAME).write_text(json.dumps(
            {"key": key, "seed": int(seed), "years": int(years), "light": LIGHT, "stand": STAND,
             "manifest_hash": engine}, indent=2, sort_keys=True))
        if not final.exists():
            try:
                os.replace(run_dir, final)
            except OSError:
                pass                  # another call finished the same key first
        return _read_run(key, "ran", final if final.exists() else run_dir,
                         time.monotonic() - t0)
    finally:
        shutil.rmtree(work, ignore_errors=True)


def run_beta_batch(specs, cache_dir=DEFAULT_CACHE, workers: int = MAX_WORKERS, **kw) -> list[BetaRun]:
    """specs: [(vector, seed), ...]. Each run is one sim process; results follow spec order."""
    workers = max(1, min(int(workers), MAX_WORKERS))
    with ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(run_beta, vec, seed, cache_dir=cache_dir, **kw)
                   for vec, seed in specs]
        return [f.result() for f in futures]
