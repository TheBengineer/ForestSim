"""Beta grading targets (BUILD_PLAN §5 Agent C, PLAN_V4 §8), read from docs/research/published-stand-data.csv.

Each target is one data value d with a one-sigma observation error sigma_obs. Convention for the
published numbers: the band half-width is one sigma, so a value at a band edge scores I = 1.

Groups (PLAN_V4 §8 calibration grouping; correlated targets count once per group):
  structure   - basal area, QMD, sawtimber BA (NE-578, NRS-132 Table 17, FIA, expert QMD at age 20)
  height_si   - stand mean height, 5 in and up (FIA)
  density     - trees per acre, 5 in and up (FIA)
  recruitment - expert TPA at age 10 (E1), widened because deer browse is not modelled (R8)

FIA basal area and sawtimber are one-sided: harvests only lower observed values, so the model is
penalised only when it falls below the lowest state median (one_sided == "lower").

Units are the output layer's imperial units (ft2/ac, in, ft, trees/ac), as in the batch CSV.
Stand age is years since the pasture was seeded. Seedling probes (professor's description) are not
in the batch CSV schema and are not graded here.
"""
import csv
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
PUBLISHED = os.path.join(HERE, "..", "..", "docs", "research", "published-stand-data.csv")

GROUPS = ("structure", "height_si", "density", "recruitment")

FIA_CLASS_AGE = {"31-50": 40, "51-70": 60, "71-100": 85, "101-150": 125}
FIA_METRIC_COL = {
    "tpa5": "trees_per_acre",
    "ba5": "basal_area_ft2_ac",
    "qmd5": "qmd_in",
    "ht5": "stand_height_ft",
    "saw": "sawtimber_or_large_tree_ba_ft2_ac",
}
FIA_LABEL = {
    "tpa5": "TPA (5 in and up)",
    "ba5": "basal area (5 in and up), ft2/ac",
    "qmd5": "QMD (5 in and up), in",
    "ht5": "mean height (5 in and up), ft",
    "saw": "sawtimber BA (10.5 in and up), ft2/ac",
}
FIA_GROUP = {"tpa5": "density", "ba5": "structure", "qmd5": "structure", "ht5": "height_si", "saw": "structure"}
FIA_ONE_SIDED = {"ba5", "saw"}
# Age-40 FIA BA and QMD conflict with the NE-578 and NRS-132 values at 30-49 years; left out (as in targets.py).
FIA_SKIP = {(40, "ba5"), (40, "qmd5")}

NE578_BA_AGES = (30, 49, 87, 157, 230)  # the BA plateau from age 114 on is one fact (as in targets.py)
NE578_BA_SIGMA_FRAC = 0.15  # NE-578 residual BA, the +-15% band used by targets.py, read as one sigma
NRS_QMD_SIGMA_FRAC = 0.10  # NRS-132 Table 17 overstory DBH, +-10% band, read as one sigma
E1_BAND = (5000.0, 15000.0)  # E1 widened from the expert 10,000 TPA (R8 default)
E2_BAND = (3.0, 5.0)  # expert typical DBH at age 20, band from the notes
SIGMA_FLOOR_FRAC = 0.05  # a published spread narrower than 5% of its value is floored at 5%


def load_published(path=PUBLISHED):
    with open(path, newline="") as f:
        return list(csv.DictReader(f))


def _num(s):
    return float(s) if s not in (None, "") else None


def _target(**kw):
    kw.setdefault("one_sided", None)
    kw["lo"] = kw["d"] - kw["sigma_obs"] if kw.get("lo") is None else kw["lo"]
    kw["hi"] = kw["d"] + kw["sigma_obs"] if kw.get("hi") is None else kw["hi"]
    return kw


def model_targets(rows):
    """NE-578 residual BA (Table 7) and NRS-132 Table 17 overstory DBH, both unthinned SI 60 simulations."""
    out = []
    for r in rows:
        if not r["data_kind"].startswith("model"):
            continue
        age = int(float(r["stand_age_yr"]))
        if r["source"].startswith("Solomon & Leak 1986") and age in NE578_BA_AGES and _num(r["basal_area_ft2_ac"]):
            d = _num(r["basal_area_ft2_ac"])
            out.append(_target(id=f"M_BA{age}", group="structure", metric="ba5", age=age, kind="model",
                               label=f"BA (5 in and up) at age {age}, ft2/ac (NE-578 Table 7)",
                               source="Solomon & Leak 1986, NE-578 Table 7", d=d,
                               sigma_obs=NE578_BA_SIGMA_FRAC * d))
        if r["source"].startswith("Leak, Yamasaki") and _num(r["qmd_in"]):
            # NRS-132 gives the overstory mean DBH; the 5-in-and-up QMD is the nearest simulated output.
            d = _num(r["qmd_in"])
            out.append(_target(id=f"M_QMD{age}", group="structure", metric="qmd5", age=age, kind="model",
                               label=f"QMD (5 in and up) at age {age}, in (NRS-132 Table 17 overstory)",
                               source="Leak, Yamasaki & Holleran 2014, NRS-132 Table 17", d=d,
                               sigma_obs=NRS_QMD_SIGMA_FRAC * d))
    return out


def fia_targets(rows):
    """FIA state medians by age class. The file repeats some NH rows, so one row per (state, class) is kept.
    Two-sided targets sit at the midpoint of the lowest and highest state median; one-sided targets use
    the lowest state median as the floor."""
    seen = set()  # (state, class, metric): a repeated row must not count a state twice
    by = {}
    for r in rows:
        if not r["source"].startswith("USDA Forest Service FIA"):
            continue
        cls = r["stand_age_yr"].split(" ")[0]
        if cls not in FIA_CLASS_AGE:
            continue
        age = FIA_CLASS_AGE[cls]
        for m, col in FIA_METRIC_COL.items():
            if _num(r[col]) is None or (r["region"], cls, m) in seen:
                continue
            seen.add((r["region"], cls, m))
            by.setdefault((m, age), []).append(_num(r[col]))
    out = []
    for (m, age) in sorted(by, key=lambda k: (k[0], k[1])):
        if (age, m) in FIA_SKIP:
            continue
        vals = by[(m, age)]
        lo_v, hi_v = min(vals), max(vals)
        half = 0.5 * (hi_v - lo_v)
        sigma = max(half, SIGMA_FLOOR_FRAC * abs(0.5 * (lo_v + hi_v)))
        one_sided = "lower" if m in FIA_ONE_SIDED else None
        d = lo_v if one_sided else 0.5 * (lo_v + hi_v)
        out.append(_target(id=f"F_{m}{age}", group=FIA_GROUP[m], metric=m, age=age, kind="fia",
                           label=f"FIA {FIA_LABEL[m]} at age {age}",
                           source="USDA Forest Service FIA DataMart (state medians)",
                           d=d, sigma_obs=sigma, lo=lo_v, hi=hi_v, one_sided=one_sided))
    return out


def expert_targets(rows):
    """Holleran (relayed by the user, expert statement): E1 TPA at age 10 (widened), E2 typical DBH at age 20."""
    out = []
    expert = [r for r in rows if r["data_kind"].startswith("expert") and r["source"].startswith("Robbo Holleran")]
    for r in expert:
        if r["stand_age_yr"] == "10" and _num(r["trees_per_acre"]):
            d = _num(r["trees_per_acre"])
            lo, hi = E1_BAND
            out.append(_target(id="E1", group="recruitment", metric="tpa5", age=10, kind="expert",
                               label="TPA at age 10 (about 10,000, widened: no deer browse)",
                               source="Robbo Holleran, as relayed", d=d, sigma_obs=0.5 * (hi - lo), lo=lo, hi=hi))
        if r["stand_age_yr"] == "20":
            m = re.search(r"Typical DBH (\d+(?:\.\d+)?) in", r["notes_on_measurement"])
            if m:
                d = float(m.group(1))
                lo, hi = E2_BAND
                out.append(_target(id="E2", group="structure", metric="qmd5", age=20, kind="expert",
                                   label="QMD at age 20, in (typical DBH 4 in)",
                                   source="Robbo Holleran, as relayed", d=d, sigma_obs=0.5 * (hi - lo),
                                   lo=lo, hi=hi))
    return out


def build_targets(path=PUBLISHED):
    rows = load_published(path)
    return model_targets(rows) + fia_targets(rows) + expert_targets(rows)


if __name__ == "__main__":
    ts = build_targets()
    for t in ts:
        side = "lower" if t["one_sided"] else "two"
        print(f"{t['id']:10s} {t['group']:11s} {side:5s} d={t['d']:9.2f} sigma={t['sigma_obs']:8.2f}  {t['label']}")
    print(len(ts), "targets")
