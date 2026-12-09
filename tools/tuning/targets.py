"""Grading targets, built from the data we have (docs/research) and the professor's and expert's
descriptions as relayed by the user. Each target is a band [lo, hi] on one simulated value.

Groups (each group counts equally in the loss, so the 20 FIA class bands do not outweigh the rest):
  seedling  - professor's description of seedling growth (probe scenarios)
  expert    - Robbo Holleran's statements, as relayed (simplified; no plot counts)
  model     - NE-578 / SIMTIM and NRS-132 Table 17 simulated stands (SI 60, unthinned)
  fia       - FIA state medians by age class, band = lowest to highest state

Stand targets use stand age = years since the pasture was seeded (year 0 = age 0).
"""
import csv
import os

HERE = os.path.dirname(os.path.abspath(__file__))
PUBLISHED = os.path.join(HERE, "..", "..", "docs", "research", "published-stand-data.csv")

FIA_CLASS_AGE = {"31-50": 40, "51-70": 60, "71-100": 85, "101-150": 125}
FIA_AGES = [40, 60, 85, 125]


def _band(value, pct):
    return (value * (1 - pct), value * (1 + pct))


def seedling_targets():
    """Professor (relayed): 4-6 in at years 1-2; then 1-2 ft/yr for about 10 years, up to 24 in/yr;
    a 10-year-old tree 7 ft and 0.5 in DBH when shaded, 15 ft and 2 in DBH in full sun."""
    return [
        dict(id="P1", group="seedling", label="open: height at year 2, ft (4-6 in)",
             probe=("open", 2, "height"), lo=0.33, hi=0.50),
        dict(id="P2", group="seedling", label="open: height at year 10, ft (15 ft)",
             probe=("open", 10, "height"), lo=13.0, hi=17.0),
        dict(id="P3", group="seedling", label="shade: height at year 10, ft (7 ft)",
             probe=("stand_shade", 10, "height"), lo=6.0, hi=8.0),
        dict(id="P4", group="seedling", label="open: DBH at year 10, in (2 in)",
             probe=("open", 10, "dbh"), lo=1.8, hi=2.4),
        dict(id="P5", group="seedling", label="shade: DBH at year 10, in (0.5 in)",
             probe=("stand_shade", 10, "dbh"), lo=0.4, hi=0.7),
        dict(id="P6", group="seedling", label="open: peak height growth in a year, ft/yr (up to 2)",
             probe=("open", None, "peak"), lo=1.0, hi=2.0),
        dict(id="P7", group="seedling", label="open: mean height growth, years 3-12, ft/yr (1-2)",
             probe=("open", None, "mean3_12"), lo=1.0, hi=2.0),
    ]


def expert_targets():
    """Holleran (relayed): about 10,000 trees per acre at 10 years, most 0.5 in DBH; typical DBH
    about 4 in at 20 years (read as the QMD of trees 5 in and up). Simplified, no plot counts."""
    return [
        dict(id="E1", group="expert", label="TPA at age 10 (about 10,000)",
             stand=("tpa", 10), lo=8000.0, hi=12000.0),
        dict(id="E2", group="expert", label="QMD at age 20, in (typical DBH 4 in)",
             stand=("qmd5", 20), lo=3.0, hi=5.0),
    ]


def _published_rows():
    rows = []
    with open(PUBLISHED, newline="") as f:
        seen = set()
        for r in csv.DictReader(f):
            key = tuple(r.values())
            if key in seen:  # the file repeats some FIA rows
                continue
            seen.add(key)
            rows.append(r)
    return rows


def model_targets():
    """NE-578 / SIMTIM residual basal area (+-15%) and NRS-132 Table 17 overstory QMD (+-10%),
    both for unthinned SI 60 northern hardwood. Model outputs, so bands are judgement."""
    out = []
    for r in _published_rows():
        if r["data_kind"] != "model (simulation)" or not r["stand_age_yr"]:
            continue
        age = int(float(r["stand_age_yr"]))
        # The BA plateau from age 114 on is one fact, so only 30, 49, 87, 157 and 230 are kept.
        if r["basal_area_ft2_ac"] and age in (30, 49, 87, 157, 230):
            lo, hi = _band(float(r["basal_area_ft2_ac"]), 0.15)
            out.append(dict(id=f"M_BA{age}", group="model", label=f"BA (5 in and up) at age {age}, ft2/ac (NE-578/SIMTIM)",
                            stand=("ba5", age), lo=lo, hi=hi))
        if r["qmd_in"]:
            # NRS-132 Table 17 gives the overstory mean DBH; the 5-in-and-up QMD is the nearest output.
            lo, hi = _band(float(r["qmd_in"]), 0.10)
            out.append(dict(id=f"M_QMD{age}", group="model", label=f"QMD (5 in and up) at age {age}, in (NRS-132 Table 17 overstory)",
                            stand=("qmd5", age), lo=lo, hi=hi))
    return out


def fia_targets():
    """FIA state medians by age class (NH, ME, VT, MA, CT, RI, NY, PA). Band = lowest to highest
    state median. Trees 5 in and up; stand age from the class midpoint."""
    by = {}  # (metric, age) -> list of values
    metric_col = {"tpa5": "trees_per_acre", "ba5": "basal_area_ft2_ac", "qmd5": "qmd_in",
                  "ht5": "stand_height_ft", "saw": "sawtimber_or_large_tree_ba_ft2_ac"}
    for r in _published_rows():
        if not r["source"].startswith("USDA Forest Service FIA"):
            continue
        cls = r["stand_age_yr"].split(" ")[0]
        if cls not in FIA_CLASS_AGE:
            continue
        age = FIA_CLASS_AGE[cls]
        for m, col in metric_col.items():
            if r[col]:
                by.setdefault((m, age), []).append(float(r[col]))
    labels = {"tpa5": "TPA (5 in and up)", "ba5": "basal area (5 in and up), ft2/ac", "qmd5": "QMD (5 in and up), in",
              "ht5": "mean height (5 in and up), ft", "saw": "sawtimber BA (10.5 in and up), ft2/ac"}
    out = []
    for (m, age), vals in sorted(by.items(), key=lambda kv: (kv[0][0], kv[0][1])):
        # age 40 BA and QMD conflict with the NE-578 and NRS-132 values at 30-49 years; left out
        if age == 40 and m in ("ba5", "qmd5"):
            continue
        out.append(dict(id=f"F_{m}{age}", group="fia", label=f"FIA {labels[m]} at age {age}",
                        stand=(m, age), lo=min(vals), hi=max(vals)))
    return out


def all_targets():
    return seedling_targets() + expert_targets() + model_targets() + fia_targets()


def relative_miss(x, lo, hi):
    """0 inside the band; otherwise distance to the nearest edge, relative to the band midpoint."""
    if x is None:
        return 1.0
    mid = 0.5 * (lo + hi)
    scale = abs(mid) if abs(mid) > 1e-9 else 1.0
    if x < lo:
        return (lo - x) / scale
    if x > hi:
        return (x - hi) / scale
    return 0.0


if __name__ == "__main__":
    for t in all_targets():
        print(f"{t['id']:10s} {t['group']:8s} [{t['lo']:9.3f}, {t['hi']:9.3f}]  {t['label']}")
    print(len(all_targets()), "targets")
