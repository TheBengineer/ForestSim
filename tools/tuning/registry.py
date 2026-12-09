"""Parameter registry for the beta simulator (BUILD_PLAN T04 and T30).

Reads registry.csv next to this file, validates every row, writes a parameter
file of `name = value` lines, and prints counts by status.

Usage:
    python3 registry.py                      # validate, write out/registry_params.txt, print summary
    python3 registry.py --out PATH           # write the parameter file to PATH
    python3 registry.py --check PARAMFILE    # reject unknown keys and out-of-domain values
    python3 registry.py --registry OTHER.csv # use another registry file

Columns (BUILD_PLAN T04): name, unit, category, kind, value, lo, hi, scale,
species, source, page, status, note.

Categories: 1 site, 2 light, 3 carbon and roots, 4 allocation and crown,
5 mortality and recruitment, 6 numerical and execution configuration.

Kinds: tuned (fitted unknown, has lo and hi), fixed (sourced or placeholder
constant), config (numerical configuration recorded in the manifest).

Statuses: sourced (page recorded and read), ph (source cited but page unread,
or a [ph] range), placeholder (no source yet), locked (decided by the user or
the spec), config (numerical setting).

A fixed row with an empty value is "pending": it is valid only with status ph
or placeholder, and it is left out of the parameter file.
"""

from __future__ import annotations

import argparse
import csv
import math
import re
import sys
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_REGISTRY = HERE / "registry.csv"
DEFAULT_OUT = HERE / "out" / "registry_params.txt"

COLUMNS = ["name", "unit", "category", "kind", "value", "lo", "hi",
           "scale", "species", "source", "page", "status", "note"]
KINDS = {"tuned", "fixed", "config"}
STATUSES = {"sourced", "ph", "placeholder", "locked", "config"}
SCALES = {"linear", "log"}
PENDING_STATUSES = {"ph", "placeholder"}
NAME_RE = re.compile(r"^[a-z][a-z0-9_]*$")


class RegistryError(Exception):
    """Raised for any row or file that fails validation."""


def _to_float(text: str, field: str, name: str) -> float:
    try:
        value = float(text)
    except ValueError as exc:
        raise RegistryError(f"{name}: {field} '{text}' is not a number") from exc
    if not math.isfinite(value):
        raise RegistryError(f"{name}: {field} '{text}' is not finite")
    return value


def load_rows(path: Path) -> list[dict]:
    """Read the CSV and return the rows as dicts with stripped strings."""
    with path.open(newline="", encoding="utf-8") as handle:
        reader = csv.DictReader(handle)
        if reader.fieldnames is None or list(reader.fieldnames) != COLUMNS:
            raise RegistryError(
                f"header must be exactly {','.join(COLUMNS)}; got {reader.fieldnames}")
        rows = []
        for line_no, raw in enumerate(reader, start=2):
            if None in raw:
                raise RegistryError(f"line {line_no}: too many fields")
            rows.append({k: (v or "").strip() for k, v in raw.items()})
    if not rows:
        raise RegistryError("registry has no rows")
    return rows


def validate_row(row: dict, line_no: int) -> dict:
    """Validate one row. Returns the row with numeric fields converted."""
    name = row["name"]
    where = f"line {line_no} ({name or 'no name'})"
    if not NAME_RE.match(name):
        raise RegistryError(f"{where}: name must match {NAME_RE.pattern}")
    for field in ("unit", "species", "source", "page", "note"):
        if not row[field] and field != "note":
            raise RegistryError(f"{where}: {field} is empty")
    try:
        category = int(row["category"])
    except ValueError as exc:
        raise RegistryError(f"{where}: category must be an integer 1-6") from exc
    if not 1 <= category <= 6:
        raise RegistryError(f"{where}: category {category} outside 1-6")
    if row["kind"] not in KINDS:
        raise RegistryError(f"{where}: kind '{row['kind']}' not in {sorted(KINDS)}")
    if row["status"] not in STATUSES:
        raise RegistryError(f"{where}: status '{row['status']}' not in {sorted(STATUSES)}")
    if row["scale"] not in SCALES:
        raise RegistryError(f"{where}: scale '{row['scale']}' not in {sorted(SCALES)}")

    lo = _to_float(row["lo"], "lo", where) if row["lo"] else None
    hi = _to_float(row["hi"], "hi", where) if row["hi"] else None
    if lo is not None and hi is not None and lo > hi:
        raise RegistryError(f"{where}: lo {lo} is above hi {hi}")
    if row["scale"] == "log" and (lo is None or lo <= 0):
        raise RegistryError(f"{where}: log scale needs lo > 0")

    if row["kind"] == "tuned":
        if lo is None or hi is None:
            raise RegistryError(f"{where}: tuned rows need lo and hi")
        if row["status"] == "config":
            raise RegistryError(f"{where}: tuned rows cannot have status config")

    if row["value"] == "":
        if not (row["kind"] == "fixed" and row["status"] in PENDING_STATUSES):
            raise RegistryError(
                f"{where}: empty value allowed only for fixed rows with status ph or placeholder")
        value = None
    else:
        value = _to_float(row["value"], "value", where)
        if lo is not None and value < lo:
            raise RegistryError(f"{where}: value {value} below lo {lo}")
        if hi is not None and value > hi:
            raise RegistryError(f"{where}: value {value} above hi {hi}")

    return {**row, "category": category, "value_num": value, "lo_num": lo, "hi_num": hi}


def load_registry(path: Path) -> list[dict]:
    """Load and validate the whole registry. Names must be unique."""
    rows = load_rows(path)
    seen: set[str] = set()
    out = []
    for index, row in enumerate(rows, start=2):
        valid = validate_row(row, index)
        if valid["name"] in seen:
            raise RegistryError(f"line {index}: duplicate name {valid['name']}")
        seen.add(valid["name"])
        out.append(valid)
    return out


def write_params(rows: list[dict], path: Path, registry_path: Path) -> tuple[int, list[str]]:
    """Write `name = value` lines for rows with a value. Returns (written, pending names)."""
    path.parent.mkdir(parents=True, exist_ok=True)
    pending = []
    lines = [
        "# beta parameter file generated by registry.py",
        f"# registry: {registry_path.name}",
        "# format: name = value; the loader rejects unknown keys and out-of-domain values",
    ]
    written = 0
    for row in rows:
        if row["value_num"] is None:
            pending.append(row["name"])
            continue
        lines.append(f"{row['name']} = {row['value_num']:.10g}")
        written += 1
    for name in pending:
        lines.append(f"# pending (no value yet): {name}")
    path.write_text("\n".join(lines) + "\n", encoding="utf-8")
    return written, pending


def check_params(rows: list[dict], path: Path) -> list[str]:
    """Check a parameter file against the registry. Returns a list of problems."""
    by_name = {row["name"]: row for row in rows}
    problems = []
    seen = set()
    for line_no, raw in enumerate(path.read_text(encoding="utf-8").splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        if "=" not in line:
            problems.append(f"line {line_no}: expected name = value")
            continue
        key, _, text = line.partition("=")
        key, text = key.strip(), text.strip()
        if key not in by_name:
            problems.append(f"line {line_no}: unknown key {key}")
            continue
        if key in seen:
            problems.append(f"line {line_no}: duplicate key {key}")
        seen.add(key)
        row = by_name[key]
        try:
            value = float(text)
        except ValueError:
            problems.append(f"line {line_no}: {key} value '{text}' is not a number")
            continue
        if row["lo_num"] is not None and value < row["lo_num"]:
            problems.append(f"line {line_no}: {key} = {value} below lo {row['lo_num']}")
        if row["hi_num"] is not None and value > row["hi_num"]:
            problems.append(f"line {line_no}: {key} = {value} above hi {row['hi_num']}")
    return problems


def print_summary(rows: list[dict]) -> None:
    """Print row counts by status, kind and category."""
    print(f"rows: {len(rows)}")
    print("by status:")
    for status, count in sorted(Counter(r["status"] for r in rows).items()):
        print(f"  {status:<12} {count}")
    print("by kind:")
    for kind, count in sorted(Counter(r["kind"] for r in rows).items()):
        print(f"  {kind:<12} {count}")
    print("by category:")
    for cat, count in sorted(Counter(r["category"] for r in rows).items()):
        print(f"  {cat:<12} {count}")
    pending = [r["name"] for r in rows if r["value_num"] is None]
    print(f"pending values (no number yet): {len(pending)}")
    for name in pending:
        print(f"  {name}")
    tuned = [r["name"] for r in rows if r["kind"] == "tuned"]
    print(f"tuned unknowns: {len(tuned)}")


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[1])
    parser.add_argument("--registry", type=Path, default=DEFAULT_REGISTRY)
    parser.add_argument("--out", type=Path, default=DEFAULT_OUT,
                        help="parameter file to write")
    parser.add_argument("--check", type=Path, default=None,
                        help="check this parameter file against the registry and exit")
    args = parser.parse_args(argv)

    try:
        rows = load_registry(args.registry)
    except RegistryError as exc:
        print(f"registry invalid: {exc}", file=sys.stderr)
        return 1

    if args.check is not None:
        problems = check_params(rows, args.check)
        if problems:
            for problem in problems:
                print(problem, file=sys.stderr)
            return 1
        print(f"parameter file ok: {args.check}")
        return 0

    written, pending = write_params(rows, args.out, args.registry)
    print_summary(rows)
    print(f"wrote {written} values to {args.out} ({len(pending)} pending)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
