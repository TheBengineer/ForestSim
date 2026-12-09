#!/usr/bin/env python3
"""Grading report for a beta run (BUILD_PLAN §5 Agent C, T36).

  python3 tools/tuning/report_beta.py STAND_CSV --out DIR [--title TEXT]

Reads a batch stand CSV (one row per stand per logged year), grades it against the targets in
docs/research/published-stand-data.csv, and writes into DIR:
  report.md            verdict, group means, per-target table with residuals and sigmas
  implausibility.svg   bar chart of I per target (bars clipped at 10; missing values shown as 10)
"""
import argparse
import csv
import math
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
if HERE not in sys.path:
    sys.path.insert(0, HERE)

import svg  # noqa: E402
from grading import grade_stand_rows  # noqa: E402
from targets_beta import build_targets  # noqa: E402

BAR_CLIP = 10.0


def _fmt(x, nd=2):
    if x is None:
        return "missing"
    if isinstance(x, float) and math.isinf(x):
        return "inf"
    return f"{x:.{nd}f}"


def render_markdown(result, title, n_stands):
    verdict = "PLAUSIBLE" if result["plausible"] else "NOT PLAUSIBLE"
    lines = [f"# {title}", "",
             f"**Verdict: {verdict}** (cutoff I <= {result['cutoff']:g})", "",
             f"- Replicate stands: {n_stands}",
             f"- Second-largest I: {_fmt(result['second_largest_I'])}",
             f"- Largest I: {_fmt(result['max_I'])} ({result['max_I_target']})",
             f"- Largest group mean: {result['max_group']} = {_fmt(result['max_group_mean'])}",
             f"- Targets above cutoff: {result['n_near_failure']} of {len(result['targets'])}",
             f"- Targets with no model value: {result['n_missing']}", "",
             "## Group means", "", "| Group | Mean I |", "|---|---|"]
    for g, v in result["group_mean"].items():
        lines.append(f"| {g} | {_fmt(v)} |")
    lines += ["", "## Targets", "",
              "| ID | Group | Side | Data d | Band | Model m | Residual m-d | sigma total | I | Label |",
              "|---|---|---|---|---|---|---|---|---|---|"]
    for r in sorted(result["targets"], key=lambda r: r["I"], reverse=True):
        side = "lower" if r["one_sided"] else "two"
        band = f"[{_fmt(r['lo'], 1)}, {_fmt(r['hi'], 1)}]"
        lines.append(f"| {r['id']} | {r['group']} | {side} | {_fmt(r['d'], 2)} | {band} | {_fmt(r['model'], 2)} | "
                     f"{_fmt(r['residual'], 2)} | {_fmt(r['sigma_total'], 2)} | {_fmt(r['I'])} | {r['label']} |")
    lines += ["", "Sigma terms: observation (band half-width, one sigma), process (standard error of the replicate "
              "mean, or 5% of d with one replicate), numerical (1% of d). All fractions are placeholders [ph] "
              "until T07 and the convergence tests.", ""]
    return "\n".join(lines)


def render_svg(result, path, title):
    ranked = sorted(result["targets"], key=lambda r: r["I"], reverse=True)
    rows = []
    for r in ranked:
        v = r["I"]
        shown = BAR_CLIP if (math.isinf(v) or v > BAR_CLIP) else v
        rows.append((f"{r['id']} ({r['group']})", shown))
    svg.bar_chart(path, title, rows, f"implausibility I (cutoff {result['cutoff']:g}; bars clipped at {BAR_CLIP:g})")


def render(result, out_dir, title="Beta grading report", n_stands=None, targets=None):
    os.makedirs(out_dir, exist_ok=True)
    md_path = os.path.join(out_dir, "report.md")
    svg_path = os.path.join(out_dir, "implausibility.svg")
    with open(md_path, "w") as f:
        f.write(render_markdown(result, title, n_stands if n_stands is not None else 0))
    render_svg(result, svg_path, title)
    return {"report": md_path, "chart": svg_path}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("stand_csv")
    ap.add_argument("--out", required=True)
    ap.add_argument("--title", default="Beta grading report")
    args = ap.parse_args(argv)
    with open(args.stand_csv, newline="") as f:
        rows = list(csv.DictReader(f))
    targets = build_targets()
    result = grade_stand_rows(rows, targets)
    n_stands = len({r.get("stand_id", "0") for r in rows})
    paths = render(result, args.out, args.title, n_stands, targets)
    print("PLAUSIBLE" if result["plausible"] else "NOT PLAUSIBLE",
          f"second-largest I={_fmt(result['second_largest_I'])}")
    for p in paths.values():
        print(p)
    return 0


if __name__ == "__main__":
    sys.exit(main())
