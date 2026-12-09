#!/usr/bin/env python3
"""Parallel batch runner for the engine, with a manifest-hash cache and replicates.

  python3 tools/tuning/runner.py PARAMS.txt --reps 4 --workers 32 --cache out/cache

Each run is a parameter set (name = value lines, or a dict) plus a seed and a
number of years. Runs execute in a process pool (at most MAX_WORKERS = 32).
A run's outputs are stored in cache/<key>/, where the key is the FNV-1a-64 hash
of its canonical input text. A repeat of the same run is a cache hit and is not
executed again.

Cache key. The engine writes FNV-1a-64 hashes into manifest.json, but it can
only do so after a run has finished, so the key cannot come from the engine
before the run. Until the engine exposes a pre-run hash, the key is the hash of
the canonical parameter text together with the seed, the years and a command
identity string. If the engine's own hash exists in the output's manifest.json
(field "hash"), it is recorded in done.json for provenance, but it is not used
as the key.

Command. The engine call is pluggable: a list of arguments with the
placeholders {params} (the canonical parameter file written for the run),
{out} (the run's output folder), {seed}, and {years}. The default is the alpha
binary in tools/ne-engine. Tests use a stub command that writes a fake output.
Note that the alpha `batch` subcommand takes no seed argument, so the seed is
only used in the key until the engine accepts one.

Replicates use distinct seeds (base_seed + r). Each run is logged as one JSON
line in runs.jsonl under the cache folder, with its status (cached, ran or
failed), return code, and seconds.

Only the standard library is used.
"""
from __future__ import annotations

import argparse
import json
import os
import shutil
import subprocess
import sys
import time
import uuid
from concurrent.futures import ProcessPoolExecutor
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Mapping, Sequence

HERE = Path(__file__).resolve().parent
ALPHA_BIN = HERE.parent / "ne-engine" / "target" / "release" / "ne-engine"
MAX_WORKERS = 32
DEFAULT_COMMAND_ID = "ne-engine-batch-v1"
DEFAULT_YEARS = 230
MANIFEST_NAME = "manifest.json"
PARAMS_NAME = "params.txt"
DONE_NAME = "done.json"

_FNV_OFFSET = 0xCBF29CE484222325
_FNV_PRIME = 0x100000001B3
_MASK64 = (1 << 64) - 1


# --------------------------------------------------------------------- hashing
def fnv1a64(data: bytes) -> int:
    """FNV-1a, 64-bit, the same function the engine uses for manifest hashes."""
    h = _FNV_OFFSET
    for b in data:
        h ^= b
        h = (h * _FNV_PRIME) & _MASK64
    return h


def fnv_hex(h: int) -> str:
    """16 lowercase hex digits, as the engine writes them."""
    return f"{h & _MASK64:016x}"


# ------------------------------------------------------------ parameter text
def _coerce(value: str):
    try:
        return float(value)
    except ValueError:
        return value


def parse_param_text(text: str) -> dict:
    """Parse `name = value` lines. Blank lines and `#` comments are skipped."""
    params: dict = {}
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.split("#", 1)[0].strip()
        if not line:
            continue
        if "=" not in line:
            raise ValueError(f"line {lineno}: expected 'name = value', got {raw!r}")
        name, value = (s.strip() for s in line.split("=", 1))
        if not name or not value:
            raise ValueError(f"line {lineno}: empty name or value")
        if name in params:
            raise ValueError(f"line {lineno}: duplicate parameter {name!r}")
        params[name] = _coerce(value)
    return params


def canonical_params(params) -> str:
    """Canonical text: sorted `name=value` lines, floats in repr form.

    Accepts a dict or the text of a parameter file. Two spellings of the same
    value (for example `1` and `1.0`) give the same text.
    """
    if isinstance(params, str):
        params = parse_param_text(params)
    lines = []
    for name in sorted(params):
        value = params[name]
        if isinstance(value, bool):
            raise TypeError(f"{name}: booleans are not parameters")
        if isinstance(value, (int, float)):
            value = repr(float(value))
        else:
            value = str(value)
        lines.append(f"{name}={value}")
    return "\n".join(lines) + "\n"


def run_key_text(params, seed: int, years: int, command_id: str) -> str:
    """The exact text that the cache key hashes."""
    head = (
        "schema=1\n"
        f"command={command_id}\n"
        f"seed={int(seed)}\n"
        f"years={int(years)}\n"
    )
    return head + canonical_params(params)


def cache_key(params, seed: int, years: int, command_id: str = DEFAULT_COMMAND_ID) -> str:
    return fnv_hex(fnv1a64(run_key_text(params, seed, years, command_id).encode("utf-8")))


def engine_manifest_hash(out_dir) -> str | None:
    """The engine's own hash from manifest.json, if the run wrote one."""
    path = Path(out_dir) / MANIFEST_NAME
    if not path.is_file():
        return None
    try:
        data = json.loads(path.read_text())
    except (OSError, ValueError):
        return None
    value = data.get("hash") if isinstance(data, dict) else None
    return str(value) if value else None


# ------------------------------------------------------------------ run model
@dataclass(frozen=True)
class RunSpec:
    name: str
    params: Mapping
    seed: int
    years: int = DEFAULT_YEARS


@dataclass
class RunResult:
    name: str
    key: str
    seed: int
    status: str            # "cached", "ran" or "failed"
    out_dir: str
    returncode: int | None = None
    seconds: float = 0.0
    engine_manifest_hash: str | None = None
    error: str | None = None
    extra: dict = field(default_factory=dict)


def replicate_specs(name: str, params, base_seed: int, reps: int,
                    years: int = DEFAULT_YEARS) -> list[RunSpec]:
    """One RunSpec per replicate, with seeds base_seed, base_seed + 1, ..."""
    if reps < 1:
        raise ValueError("reps must be at least 1")
    return [RunSpec(name=f"{name}-r{r:02d}", params=params, seed=base_seed + r, years=years)
            for r in range(reps)]


def default_command() -> list[str]:
    """The alpha engine's batch call. Placeholders are filled in per run."""
    return [str(ALPHA_BIN), "batch", "1", "{years}", "1",
            "{out}/stand_annual.csv", "{out}/trees_annual.csv", "", "{params}"]


def _fill(arg: str, values: Mapping[str, str]) -> str:
    for key, val in values.items():
        arg = arg.replace("{" + key + "}", val)
    return arg


# ------------------------------------------------------------------ execution
def _execute(job: dict) -> dict:
    """Run one job in a worker process. Writes into a partial folder, then renames it
    into the cache only if the command succeeds."""
    t0 = time.monotonic()
    key, final = job["key"], Path(job["final"])
    work = final.parent / f"{key}.partial-{os.getpid()}-{uuid.uuid4().hex[:8]}"
    out: dict = {"key": key, "status": "failed", "returncode": None,
                 "engine_manifest_hash": None, "error": None}
    try:
        work.mkdir(parents=True)
        params_path = work / PARAMS_NAME
        params_path.write_text(job["params_text"])
        values = {"params": str(params_path), "out": str(work),
                  "seed": str(job["seed"]), "years": str(job["years"])}
        argv = [_fill(a, values) for a in job["command"]]
        proc = subprocess.run(argv, cwd=str(work), capture_output=True, text=True,
                              timeout=job.get("timeout"))
        out["returncode"] = proc.returncode
        if proc.returncode != 0:
            out["error"] = (proc.stderr or proc.stdout or "")[-2000:]
        else:
            out["engine_manifest_hash"] = engine_manifest_hash(work)
            meta = {"key": key, "name": job["name"], "seed": job["seed"],
                    "years": job["years"], "command_id": job["command_id"],
                    "returncode": proc.returncode,
                    "engine_manifest_hash": out["engine_manifest_hash"]}
            (work / DONE_NAME).write_text(json.dumps(meta, indent=2, sort_keys=True))
            if final.exists():
                shutil.rmtree(work)          # another worker finished the same key first
            else:
                os.replace(work, final)
            out["status"] = "ran"
    except subprocess.TimeoutExpired:
        out["error"] = f"timed out after {job.get('timeout')} s"
    except OSError as exc:                  # for example, the engine binary is missing
        out["error"] = f"{type(exc).__name__}: {exc}"
    finally:
        if work.exists():
            shutil.rmtree(work, ignore_errors=True)
    out["seconds"] = time.monotonic() - t0
    return out


def _cached(final: Path) -> bool:
    return (final / DONE_NAME).is_file()


def run_batch(specs: Sequence[RunSpec], cache_root, command=None,
              workers: int = MAX_WORKERS, timeout: float | None = None,
              command_id: str = DEFAULT_COMMAND_ID,
              log_path=None) -> list[RunResult]:
    """Run every spec, using the cache where possible. Results follow spec order.

    command     argument list with {params}, {out}, {seed}, {years} placeholders.
                Defaults to the alpha binary.
    workers     process-pool size, capped at MAX_WORKERS.
    """
    cache_root = Path(cache_root)
    cache_root.mkdir(parents=True, exist_ok=True)
    command = list(command) if command is not None else default_command()
    workers = max(1, min(int(workers), MAX_WORKERS))
    log_path = Path(log_path) if log_path else cache_root / "runs.jsonl"

    keys, texts, finals = [], [], []
    for spec in specs:
        text = canonical_params(spec.params)
        key = cache_key(spec.params, spec.seed, spec.years, command_id)
        keys.append(key)
        texts.append(text)
        finals.append(cache_root / key)

    results: dict[int, RunResult] = {}
    pending: dict[str, list[int]] = {}      # key -> spec indices waiting on it
    jobs: dict[str, dict] = {}
    for i, spec in enumerate(specs):
        key, final = keys[i], finals[i]
        if _cached(final):
            done = json.loads((final / DONE_NAME).read_text())
            results[i] = RunResult(spec.name, key, spec.seed, "cached", str(final),
                                   returncode=done.get("returncode"),
                                   engine_manifest_hash=done.get("engine_manifest_hash"))
        elif key in jobs:
            pending[key].append(i)           # identical run already queued
        else:
            jobs[key] = {"key": key, "final": str(final), "name": spec.name,
                         "seed": spec.seed, "years": spec.years,
                         "params_text": texts[i], "command": command,
                         "command_id": command_id, "timeout": timeout}
            pending[key] = [i]

    if jobs:
        with ProcessPoolExecutor(max_workers=min(workers, len(jobs))) as pool:
            futures = {pool.submit(_execute, job): key for key, job in jobs.items()}
            for fut in futures:
                out = fut.result()
                key = out["key"]
                for i in pending[key]:
                    spec = specs[i]
                    results[i] = RunResult(
                        spec.name, key, spec.seed, out["status"], str(finals[i]),
                        returncode=out["returncode"], seconds=out["seconds"],
                        engine_manifest_hash=out["engine_manifest_hash"],
                        error=out["error"])
                    if i != pending[key][0]:
                        results[i].status = "cached" if out["status"] == "ran" else "failed"
                        results[i].extra["duplicate_of"] = spec.name
                        results[i].seconds = 0.0

    ordered = [results[i] for i in range(len(specs))]
    _log(log_path, ordered)
    return ordered


def _log(log_path: Path, results: Sequence[RunResult]) -> None:
    log_path.parent.mkdir(parents=True, exist_ok=True)
    stamp = time.strftime("%Y-%m-%dT%H:%M:%S")
    with log_path.open("a") as fh:
        for r in results:
            rec = asdict(r)
            rec["time"] = stamp
            fh.write(json.dumps(rec, sort_keys=True) + "\n")


# ------------------------------------------------------------------------ CLI
def main(argv: Sequence[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    ap.add_argument("params", help="parameter file (name = value lines)")
    ap.add_argument("--cache", default=str(HERE / "out" / "cache"))
    ap.add_argument("--name", default=None, help="run name (default: parameter file stem)")
    ap.add_argument("--reps", type=int, default=1)
    ap.add_argument("--seed", type=int, default=1, help="base seed; replicate r uses seed + r")
    ap.add_argument("--years", type=int, default=DEFAULT_YEARS)
    ap.add_argument("--workers", type=int, default=MAX_WORKERS)
    ap.add_argument("--timeout", type=float, default=None)
    ap.add_argument("--command-id", default=DEFAULT_COMMAND_ID)
    ap.add_argument("--sim", nargs="+", default=None,
                    help="command and arguments, with {params} {out} {seed} {years}; default: alpha")
    args = ap.parse_args(argv)

    params = parse_param_text(Path(args.params).read_text())
    name = args.name or Path(args.params).stem
    specs = replicate_specs(name, params, args.seed, args.reps, args.years)
    results = run_batch(specs, args.cache, command=args.sim, workers=args.workers,
                        timeout=args.timeout, command_id=args.command_id)
    counts: dict[str, int] = {}
    for r in results:
        counts[r.status] = counts.get(r.status, 0) + 1
        print(f"{r.status:7s} {r.name} seed={r.seed} key={r.key} {r.out_dir}", file=sys.stderr)
    print(json.dumps(counts, sort_keys=True))
    return 0 if counts.get("failed", 0) == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
