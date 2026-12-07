#!/usr/bin/env python3
"""Stand generator, step 1 of docs/research/ne-stand-generator-plan.md.

Input:  a site class label, a species mix (basal-area shares), a target basal area.
Output: one 1-acre stand as a list of trees (species, DBH, height), plus a summary
        of basal area and trees per acre, checked against the silviculture note's
        stocking lines and a virtual 10-factor prism plot.

Sources (all in docs/research/):
  - Height-diameter: FVS-NE Table 4.1.1 (ne-stand-generator-plan.md, generator inputs).
  - Stocking lines: ne-northern-hardwood-silviculture.md sec. 3.1 (branch research/ne-silviculture),
    read by eye from Figure 2; treated as +/-5-10 ft2 and +/-50 trees/ac.
  - Residual target: USDA NRS-132 p.9, 60-80 ft2/ac with >=25 ft2 sawtimber.

Not implemented (open, see the scene doc):
  - Crown ratio (species-to-group map missing) and crown width (equation forms missing).
  - Diameter-distribution rule per site class (no density targets in the guide).
    The rule used here (reverse-J, q = 1.5 per 2-in class) is an assumption, not a source value.
  - Stems below 3 in DBH (FVS-NE blend to bud-width height is not implemented).
  - Site class has no numeric effect yet; it is validated and recorded only.
"""

import argparse
import csv
import math
import random
import sys

# ---------------------------------------------------------------- species
# Height-diameter coefficients from FVS-NE Table 4.1.1 (copied into the plan note).
# eq: "C" = Curtis-Arney, "W" = Wykoff. Species marked "C / W" in the note use C here
# (an assumption; recorded as open in the scene doc).
SPECIES = {
    "SM": dict(name="Sugar maple", eq="C", P2=209.8555, P3=2.9528, P4=-0.3679, dbw=0.2,
               B1=4.4834, B2=-4.5431),
    "RM": dict(name="Red maple", eq="W", P2=268.5564, P3=3.1143, P4=-0.2941, dbw=0.2,
               B1=4.3379, B2=-3.8214),
    "YB": dict(name="Yellow birch", eq="W", P2=170.5253, P3=2.6883, P4=-0.4008, dbw=0.1,
               B1=4.4388, B2=-4.0872),
    "AB": dict(name="American beech", eq="W", P2=526.1393, P3=3.8923, P4=-0.2259, dbw=0.1,
               B1=4.4772, B2=-4.7206),
    "WA": dict(name="White ash", eq="W", P2=91.3528, P3=6.9961, P4=-1.2294, dbw=0.2,
               B1=4.5959, B2=-6.4497),
    "YP": dict(name="Yellow-poplar", eq="C", P2=625.7697, P3=3.8732, P4=-0.2335, dbw=0.2,
               B1=4.6892, B2=-4.9605),
    "EH": dict(name="Eastern hemlock", eq="C", P2=266.4562, P3=3.9931, P4=-0.3860, dbw=0.1,
               B1=4.5084, B2=-6.0116),
    # Spruce/fir row covers BF, RS, NS, BS, PI, WS; "RS" (red spruce) uses it here.
    "RS": dict(name="Red spruce (spruce/fir row)", eq="C", P2=2163.9468, P3=6.2688,
               P4=-0.2161, dbw=0.1, B1=4.5084, B2=-6.0116),
    "WP": dict(name="Eastern white pine", eq="C", P2=2108.8442, P3=5.6595, P4=-0.1856,
               dbw=0.4, B1=4.6090, B2=-6.1896),
}

# Site classes from ne-site-class-design.md and the Table 19/20 names in the silviculture note.
# Recorded only; no numeric effect until the site-class rule is written.
SITE_CLASSES = (
    "enriched",
    "fine till",
    "sandy till",
    "dry hardpan",
    "shallow or loose rock",
    "wet or poorly drained",
)

# ---------------------------------------------------------------- crown width
# FVS-NE sec. 4.4, Table 4.4.1, forest-grown rows; equation source 01 (Bechtold 2003) for all
# species below. Source from the last two digits of the equation number.
# Form (source 01):
#   DBH > 5 in: FCW = a1 + a2*DBH + a3*DBH^2 + a4*CR + a5*HI
#   DBH < 5 in: FCW = [a1 + a2*5 + a3*5^2 + a4*CR + a5*HI] * (DBH/5)
# CR is crown ratio in percent; HI is the Hopkins index; a3 = 0 when blank.
# Crown ratio itself is NOT computed yet (its equation form is not recorded), so FCW
# cannot be output for a tree. The function takes CR as an argument for when it is.
CROWN_WIDTH = {
    "SM": dict(eq="31801", a1=4.9399, a2=1.0727, a3=0.0, a4=0.1096, a5=0.0493),
    "RM": dict(eq="31601", a1=2.7563, a2=1.4212, a3=0.0143, a4=0.0993, a5=0.0276),
    "YB": dict(eq="37101", a1=-1.1151, a2=2.2888, a3=0.0493, a4=0.0985, a5=0.0396),
    "AB": dict(eq="53101", a1=3.9361, a2=1.1500, a3=0.0, a4=0.1237, a5=0.0691),
    "WA": dict(eq="54101", a1=1.7625, a2=1.3413, a3=0.0, a4=0.0957, a5=0.0),
    "YP": dict(eq="62101", a1=3.3543, a2=1.1627, a3=0.0, a4=0.0857, a5=0.0),
    "EH": dict(eq="26101", a1=6.1924, a2=1.4491, a3=-0.0178, a4=0.0341, a5=0.0),
    "WP": dict(eq="12901", a1=0.3914, a2=0.9923, a3=0.0, a4=0.1080, a5=0.0),
}
# Notes: the a5 column is blank (0) for WA, YP, EH, WP in the plan note's table.
# Red spruce has no forest-grown crown-width row in the table, so it is not in this dict.


def hopkins_index(elevation_ft, latitude, longitude):
    """Hopkins bioclimatic index used by FVS-NE (plan note, second pass)."""
    return (elevation_ft - 887.0) / 100.0 + (latitude - 39.54) * 4.0 + (-82.52 - longitude) * 1.25


def crown_width_ft(code, dbh, cr_pct, hi):
    """Forest-grown crown width (ft), FVS-NE source-01 form. cr_pct is crown ratio in percent."""
    c = CROWN_WIDTH[code]
    if dbh > 5.0:
        return c["a1"] + c["a2"] * dbh + c["a3"] * dbh * dbh + c["a4"] * cr_pct + c["a5"] * hi
    at5 = c["a1"] + c["a2"] * 5.0 + c["a3"] * 25.0 + c["a4"] * cr_pct + c["a5"] * hi
    return at5 * (dbh / 5.0)


# ---------------------------------------------------------------- stocking
BAF = 10.0            # 10-factor prism, ft2/ac per counted tree
PRISM_K = 0.364       # counted if DBH(in) >= 0.364 * distance(ft)
ACRE_FT2 = 43560.0
ACRE_SIDE_FT = math.sqrt(ACRE_FT2)


def ba_per_tree_ft2(dbh_in):
    return 0.005454154 * dbh_in * dbh_in


def b_line(tpa):
    """Hardwood B-line (fully stocked), ft2/ac, linear from 65 at 0 to 55 at 600 trees/ac.
    Read by eye from Figure 2 (silviculture note sec. 3.1). Extrapolated past 600 at the same slope."""
    return 65.0 - 10.0 * tpa / 600.0


def c_line(tpa):
    """Hardwood C-line (minimal residual), ft2/ac, 50 at 0 to 35 at 400 trees/ac (by eye)."""
    return 50.0 - 15.0 * tpa / 400.0


def a_line(tpa):
    """Hardwood A-line (upper bound), ft2/ac, 125 at 0 to 90 at 1000 trees/ac (by eye)."""
    return 125.0 - 35.0 * tpa / 1000.0


# ---------------------------------------------------------------- diameter rule (ASSUMPTION)
# Reverse-J distribution: stems per 2-in class fall by a factor q per class.
# q = 1.5 is the Leak et al. 1987 value named in the plan note; applying it per 2-in class
# is an assumption. Classes are midpoints 4..22 in (3-5, 5-7, ... 21-23).
DIAM_MIDPOINTS = list(range(4, 24, 2))
Q_FACTOR = 1.5
SAWTIMBER_MIN_DBH = 10.5   # guide Table 5: sawtimber > 10.5 in


def class_ba_shares():
    """Fraction of stand basal area in each diameter class (sums to 1)."""
    stems = [Q_FACTOR ** (-k) for k in range(len(DIAM_MIDPOINTS))]
    ba = [s * ba_per_tree_ft2(d) for s, d in zip(stems, DIAM_MIDPOINTS)]
    tot = sum(ba)
    return [b / tot for b in ba]


# ---------------------------------------------------------------- height
def height_ft(code, dbh):
    sp = SPECIES[code]
    if sp["eq"] == "C":
        return 4.5 + sp["P2"] * math.exp(-sp["P3"] * dbh ** sp["P4"])
    return 4.5 + math.exp(sp["B1"] + sp["B2"] / (dbh + 1.0))


# ---------------------------------------------------------------- generator
def allocate(ba_target, mix, shares):
    """Return {(species, class_index): integer trees per acre}, largest-remainder rounding
    so the stand total is an exact integer."""
    raw = {}
    for code, frac in mix.items():
        for k, d in enumerate(DIAM_MIDPOINTS):
            ba_cell = ba_target * frac * shares[k]
            raw[(code, k)] = ba_cell / ba_per_tree_ft2(d)
    total = int(round(sum(raw.values())))
    floors = {key: int(math.floor(v)) for key, v in raw.items()}
    short = total - sum(floors.values())
    order = sorted(raw, key=lambda key: raw[key] - floors[key], reverse=True)
    for key in order[:short]:
        floors[key] += 1

    # Whole trees cannot hit the BA target exactly. Add or remove single trees, one at a
    # time, while that brings stand BA closer to target (BA error ends below one small tree).
    def ba_of(counts):
        return sum(n * ba_per_tree_ft2(DIAM_MIDPOINTS[k]) for (code, k), n in counts.items())

    for _ in range(100000):
        err = ba_target - ba_of(floors)
        best, best_err = None, abs(err)
        for key in raw:
            d = DIAM_MIDPOINTS[key[1]]
            for step in (+1, -1):
                if step < 0 and floors[key] == 0:
                    continue
                new_err = err - step * ba_per_tree_ft2(d)
                if abs(new_err) < best_err - 1e-12:
                    best, best_err = (key, step), abs(new_err)
        if best is None:
            break
        key, step = best
        floors[key] += step
    return {key: n for key, n in floors.items() if n > 0}


def generate(site_class, mix, ba_target, seed):
    if site_class not in SITE_CLASSES:
        raise ValueError(f"unknown site class {site_class!r}; use one of {SITE_CLASSES}")
    unknown = [c for c in mix if c not in SPECIES]
    if unknown:
        raise ValueError(f"species without height coefficients: {unknown}")
    if abs(sum(mix.values()) - 1.0) > 1e-6:
        raise ValueError("mix shares must sum to 1")

    shares = class_ba_shares()
    counts = allocate(ba_target, mix, shares)

    rng = random.Random(seed)
    trees = []
    for (code, k), n in sorted(counts.items()):
        d = DIAM_MIDPOINTS[k]
        h = height_ft(code, d)
        for _ in range(n):
            trees.append(dict(species=code, dbh=d, height=h,
                              x=rng.uniform(0, ACRE_SIDE_FT), y=rng.uniform(0, ACRE_SIDE_FT)))
    return trees


# ---------------------------------------------------------------- checks
def summarize(trees):
    n = len(trees)
    ba = sum(ba_per_tree_ft2(t["dbh"]) for t in trees)
    saw_ba = sum(ba_per_tree_ft2(t["dbh"]) for t in trees if t["dbh"] > SAWTIMBER_MIN_DBH)
    by_species = {}
    for t in trees:
        s = by_species.setdefault(t["species"], dict(n=0, ba=0.0))
        s["n"] += 1
        s["ba"] += ba_per_tree_ft2(t["dbh"])
    dq = math.sqrt(ba / n / 0.005454154) if n else 0.0
    return dict(tpa=n, ba=ba, saw_ba=saw_ba, dq=dq, by_species=by_species)


def prism_plots(trees, grid=10):
    """Virtual 10-factor prism on a torus (wrap at the acre edges), grid x grid points.
    Each counted tree adds BAF ft2/ac; each counted tree adds BAF/BA_i trees/ac."""
    L = ACRE_SIDE_FT
    step = L / grid
    results = []
    for i in range(grid):
        for j in range(grid):
            px, py = (i + 0.5) * step, (j + 0.5) * step
            ba_est = 0.0
            tpa_est = 0.0
            counted = []
            for t in trees:
                dx = abs(t["x"] - px)
                dy = abs(t["y"] - py)
                dx = min(dx, L - dx)
                dy = min(dy, L - dy)
                dist = math.hypot(dx, dy)
                if t["dbh"] >= PRISM_K * dist:
                    ba_est += BAF
                    tpa_est += BAF / ba_per_tree_ft2(t["dbh"])
                    counted.append(t["dbh"])
            mean_d = sum(counted) / len(counted) if counted else 0.0
            results.append(dict(ba=ba_est, tpa=tpa_est, mean_dbh=mean_d))
    return results


def stats(values):
    m = sum(values) / len(values)
    sd = math.sqrt(sum((v - m) ** 2 for v in values) / (len(values) - 1))
    return m, sd


def parse_mix(text):
    mix = {}
    for part in text.split(","):
        code, share = part.split("=")
        mix[code.strip().upper()] = float(share) / 100.0
    return mix


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--site-class", default="enriched", help="one of: " + "; ".join(SITE_CLASSES))
    ap.add_argument("--mix", default="SM=35,YB=15,AB=15,RM=10,WA=5,EH=10,WP=5,RS=5",
                    help="basal-area shares in percent, e.g. SM=35,YB=15,...")
    ap.add_argument("--ba", type=float, default=65.0, help="target basal area, ft2/ac (guide 60-80 residual)")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--csv", help="write the tree list to this CSV path")
    args = ap.parse_args(argv)

    mix = parse_mix(args.mix)
    trees = generate(args.site_class, mix, args.ba, args.seed)
    s = summarize(trees)

    print(f"site class: {args.site_class}")
    print(f"target BA: {args.ba:.1f} ft2/ac; generated BA: {s['ba']:.2f} ft2/ac")
    print(f"trees per acre: {s['tpa']}; quadratic mean DBH: {s['dq']:.2f} in")
    print(f"sawtimber (>{SAWTIMBER_MIN_DBH} in) BA: {s['saw_ba']:.2f} ft2/ac (guide minimum 25)")
    print(f"B-line at this TPA: {b_line(s['tpa']):.1f}; C-line: {c_line(s['tpa']):.1f}; A-line: {a_line(s['tpa']):.1f}")
    print("by species (trees/ac, ft2/ac):")
    for code in sorted(s["by_species"]):
        v = s["by_species"][code]
        print(f"  {code}: {v['n']}, {v['ba']:.2f}")

    plots = prism_plots(trees)
    ba_m, ba_sd = stats([p["ba"] for p in plots])
    tpa_m, tpa_sd = stats([p["tpa"] for p in plots])
    d_m, d_sd = stats([p["mean_dbh"] for p in plots])
    print(f"prism ({len(plots)} points): BA {ba_m:.2f} (sd {ba_sd:.2f}); "
          f"TPA {tpa_m:.1f} (sd {tpa_sd:.1f}); mean counted DBH {d_m:.2f} in (sd {d_sd:.2f})")

    if args.csv:
        with open(args.csv, "w", newline="") as f:
            w = csv.writer(f)
            w.writerow(["tree_id", "species", "dbh_in", "height_ft", "x_ft", "y_ft"])
            for i, t in enumerate(trees, 1):
                w.writerow([i, t["species"], t["dbh"], f"{t['height']:.1f}",
                            f"{t['x']:.1f}", f"{t['y']:.1f}"])
        print(f"wrote {args.csv}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
