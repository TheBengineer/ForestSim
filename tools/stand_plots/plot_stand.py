#!/usr/bin/env python3
"""Plot stand basal area and trees per acre against stand age.

Reads docs/research/stand-observations.csv (the one data file) and any simulation run
folders given with --run. Writes two PNGs to docs/research/plots/.

    ~/.venvs/forestsim-plots/bin/python tools/stand_plots/plot_stand.py
    ~/.venvs/forestsim-plots/bin/python tools/stand_plots/plot_stand.py \
        --run LABEL=/path/to/run_dir

Observations with a known age are plotted as points. Observations that only give an age class
are drawn as horizontal bars across the class. Open-ended classes (for example old-growth,
over 150 years) are drawn as a bar with an arrow. Model output is drawn as hollow markers.
Simulation runs are drawn as lines from the run's first year.

See tools/stand_plots/README.md for how to add data.
"""
import argparse
import csv
import hashlib
import pathlib

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402

ROOT = pathlib.Path(__file__).resolve().parents[2]
DATA = ROOT / "docs" / "research" / "stand-observations.csv"
OUT_DIR = ROOT / "docs" / "research" / "plots"

KIND_STYLE = {
    "measured_plot": dict(color="#1b6e4a", marker="o", label="Measured plot"),
    "measured_median": dict(color="#2a5db0", marker="s", label="FIA state median (age class)"),
    "model": dict(color="#b5532a", marker="o", label="Model (NE-578, not measured)"),
    "simulated": dict(color="#6b3fa0", marker=None, label="This simulator"),
}

BA_NOTE = "Basal area, ft²/ac (per row's minimum dbh)"
TPA_NOTE = "Trees per acre (per row's minimum dbh)"


def jitter(key):
    """Stable position in [0, 1) from a row id, so the plot is the same on every run."""
    return int(hashlib.md5(key.encode()).hexdigest()[:8], 16) / 0xFFFFFFFF


def num(s):
    try:
        return float(s)
    except (TypeError, ValueError):
        return None


def load_observations():
    with DATA.open() as f:
        return list(csv.DictReader(f))


def age_span(row):
    """Return (x, lo, hi, open_ended) for plotting, or None if no age is usable."""
    exact = num(row["stand_age_yr"])
    if exact is not None:
        return exact, exact, exact, False
    lo, hi = num(row["age_min_yr"]), num(row["age_max_yr"])
    if lo is None:
        return None
    if hi is None:
        return (lo + lo + 40) / 2, lo, lo + 40, True
    return (lo + hi) / 2, lo, hi, False


def load_run(path):
    p = pathlib.Path(path) / "stand_annual.csv"
    with p.open() as f:
        rows = list(csv.DictReader(f))
    start = int(rows[0]["year"])
    ages = [int(r["year"]) - start for r in rows]
    return {
        "age": ages,
        "ba": [float(r["ba_all_ft2_ac"]) for r in rows],
        "tpa": [float(r["tpa_all_ac"]) for r in rows],
    }


def plot(metric, runs, out_path, title, ylabel, note):
    fig, ax = plt.subplots(figsize=(9, 5.5))
    seen = set()
    for row in load_observations():
        value = num(row[metric])
        span = age_span(row)
        if value is None or span is None:
            continue
        x, lo, hi, open_ended = span
        style = KIND_STYLE.get(row["data_kind"], KIND_STYLE["measured_plot"])
        label = style["label"] if style["label"] not in seen else None
        seen.add(style["label"])
        filled = row["status"] != "unverified"
        if lo != hi and row["data_kind"] == "measured_plot":
            # Plots known only by age class: spread them across the class so they do not stack.
            x = lo + (hi - lo if not open_ended else 40) * jitter(row["id"])
            ax.plot([x], [value], marker="o", color=style["color"], alpha=0.6,
                    markerfacecolor=style["color"] if filled else "white", label=label, linestyle="")
        elif lo != hi:
            # Class medians (FIA): bar across the class, marker at its centre.
            ax.hlines(value, lo, hi, color=style["color"], alpha=0.55, linewidth=3)
            if open_ended:
                ax.annotate("", xy=(hi, value), xytext=(hi - 8, value),
                            arrowprops=dict(arrowstyle="->", color=style["color"]))
            ax.plot([x], [value], marker=style["marker"], color=style["color"],
                    markerfacecolor=style["color"] if filled else "white", label=label, linestyle="")
        else:
            ax.plot([x], [value], marker=style["marker"], color=style["color"],
                    markerfacecolor=style["color"] if filled else "white", label=label, linestyle="")
    for name, run in runs:
        ax.plot(run["age"], run[metric_key(metric)], color=KIND_STYLE["simulated"]["color"],
                linewidth=2, label=f"Simulated: {name}")
    ax.set_xlabel("Stand age (years)")
    ax.set_ylabel(ylabel)
    ax.set_title(title)
    ax.grid(alpha=0.3)
    ax.legend(fontsize=8, loc="best")
    fig.text(0.01, 0.01, note, fontsize=7, color="#555")
    fig.tight_layout(rect=(0, 0.03, 1, 1))
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    fig.savefig(out_path, dpi=150)
    plt.close(fig)
    print("wrote", out_path)


def metric_key(metric):
    return {"ba_ft2_ac": "ba", "tpa": "tpa"}[metric]


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--run", action="append", default=[], metavar="LABEL=DIR",
                    help="simulation run folder containing stand_annual.csv")
    args = ap.parse_args()
    runs = []
    for spec in args.run:
        label, _, path = spec.partition("=")
        runs.append((label, load_run(path)))
    plot("ba_ft2_ac", runs, OUT_DIR / "basal_area_by_age.png",
         "Basal area by stand age, New England and simulated",
         "Basal area (ft²/ac)",
         BA_NOTE + ". Bars are FIA class medians. Plots known only by age class are spread across "
         "their class for display, so their x position within a class is not a measured age.")
    plot("tpa", runs, OUT_DIR / "trees_per_acre_by_age.png",
         "Trees per acre by stand age, New England and simulated",
         "Trees per acre",
         TPA_NOTE + ". Simulated lines count all trees and seedlings. Class-only plots are spread "
         "across their class for display.")


if __name__ == "__main__":
    main()
