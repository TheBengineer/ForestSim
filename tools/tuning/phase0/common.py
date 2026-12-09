"""Shared paths and helpers for the phase-0 tests (T07).

Everything here drives the existing alpha CLI (tools/ne-engine, `ne-engine batch|probe|params`) and
reads the existing tuning code (run_tuning.py, targets.py). No alpha source is changed.
"""
import csv
import os
import subprocess
import sys

PHASE0 = os.path.dirname(os.path.abspath(__file__))
TUNING = os.path.normpath(os.path.join(PHASE0, ".."))
sys.path.insert(0, TUNING)

import run_tuning as R  # noqa: E402  (alpha CLI wrapper and grading helpers)
import targets as T  # noqa: E402

BIN = R.BIN
STAND_YEARS = R.STAND_YEARS
PROBE_YEARS = R.PROBE_YEARS
FLAGS = R.FLAGS  # pasture,establish,light,vigor,si60: the alpha batch used by the tuner
STANDS_PER_BATCH = R.STANDS_PER_RUN  # 4 stands per batch, as in run_tuning

# The 261-run tuning output (out/ is untracked; this is the copy in the main checkout).
DEFAULT_RUNS_DIR = "/home/ben/projects/ForestSim/tools/tuning/out/20261208-202116"
DEFAULT_RAW = os.path.join(TUNING, "out", "phase0")


def ensure_dir(path):
    os.makedirs(path, exist_ok=True)
    return path


def default_param_file(raw_dir):
    """Write every tunable at its default, exactly as run_tuning does for its default run 0."""
    tunables = R.load_tunables()
    path = os.path.join(ensure_dir(raw_dir), "default_params.txt")
    R.write_params(path, {p["key"]: p["default"] for p in tunables}, tunables)
    return path, tunables


def run_probe(pfile):
    out = subprocess.run([BIN, "probe", str(PROBE_YEARS), pfile], capture_output=True, text=True)
    if out.returncode != 0:
        raise RuntimeError(out.stderr[-500:])
    return R.parse_probe(out.stdout)


def read_stand_rows(path):
    with open(path, newline="") as f:
        rdr = csv.DictReader(f)
        return list(rdr.fieldnames), list(rdr)


def target_values(tgts, probe, stand_series):
    """Target values for one batch, from its averaged stand series (run_tuning's own functions)."""
    run = {"probe": probe, "stand": stand_series}
    return {t["id"]: R.target_value(t, run) for t in tgts}


def band_half(t):
    return 0.5 * (t["hi"] - t["lo"])


def md_table(header, rows):
    out = ["| " + " | ".join(header) + " |", "|" + "|".join(["---"] * len(header)) + "|"]
    out += ["| " + " | ".join(str(c) for c in r) + " |" for r in rows]
    return "\n".join(out)
