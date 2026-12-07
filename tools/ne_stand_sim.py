#!/usr/bin/env python3
"""Single-stand growth simulator (step 2 of docs/research/ne-stand-generator-plan.md).

Grows one generated stand (tools/ne_stand_generator.py) forward in 10-year cycles with the
FVS-NE diameter, height and crown-ratio equations. All constants come from tools/ne_constants.py
and carry their status there. Light layer: OFF (not sourced). Mortality: OFF (MWT not sourced).
Site index: a placeholder (SITE_INDEX_BASE). See docs/plans/ne-stand-simulator-design.md.

Within a 10-year cycle, BAL and stand BA are held at their start-of-cycle values; DBH is updated
each year (the design's "iterate ABAG for 10 years" step).

Units: DBH in, height ft, basal area ft2 (per tree) and ft2/ac (per stand), ABAG ft2/yr (inferred).
"""

import argparse
import csv
import math
import sys

import ne_constants as C
import ne_stand_generator as gen

ACRES = gen.ACRES
BA_PER_IN2 = 0.005454154


# ---------------------------------------------------------------- stand metrics
def tree_ba(dbh):
    return BA_PER_IN2 * dbh * dbh


def stand_ba_per_acre(trees):
    return sum(tree_ba(t["dbh"]) for t in trees) / ACRES


def bal_per_tree(trees):
    """Basal area per acre of trees larger than each tree (offset from constants)."""
    off = C.BAL_CLASS_OFFSET_IN.value
    order = sorted(range(len(trees)), key=lambda i: trees[i]["dbh"])
    dbhs = [trees[i]["dbh"] for i in order]
    bas = [tree_ba(d) for d in dbhs]
    # suffix sums of BA for trees with dbh > dbh_i + off (strictly larger in the default offset 0)
    suffix = [0.0] * (len(order) + 1)
    for j in range(len(order) - 1, -1, -1):
        suffix[j] = suffix[j + 1] + bas[j]
    out = [0.0] * len(trees)
    import bisect
    for rank, i in enumerate(order):
        thresh = trees[i]["dbh"] + off
        j = bisect.bisect_right(dbhs, thresh)
        out[i] = suffix[j] / ACRES
    return out


def relht_per_tree(trees):
    """RELHT = height / mean height of the 40 largest trees per acre (block: 40 * ACRES trees)."""
    n_top = min(len(trees), int(40 * ACRES))
    top = sorted(trees, key=lambda t: t["dbh"], reverse=True)[:n_top]
    mean_top = sum(t["height"] for t in top) / len(top)
    return [t["height"] / mean_top for t in trees]


# ---------------------------------------------------------------- growth
def potbag(code, dbh, si):
    g = C.DIAM_GROWTH[code]
    return g["B1"] * si * (1.0 - math.exp(-g["B2"] * dbh)) * C.POTBAG_FACTOR.value


def gmod(code, bal):
    g = C.DIAM_GROWTH[code]
    return max(C.GMOD_FLOOR.value, math.exp(-g["B3"] * bal))


def carmean_ht(code, age, si):
    """HT = b6 + b1 * SI^b2 * (1 - exp(b3*A))^(b4 * SI^b5)."""
    h = C.HEIGHT_GROWTH[code]
    base = h["b1"] * si ** h["b2"]
    expo = h["b4"] * si ** h["b5"]
    frac = 1.0 - math.exp(h["b3"] * age)
    if frac <= 0:
        return h["b6"]
    return h["b6"] + base * frac ** expo


def age_from_height(code, ht, si, lo=1.0, hi=400.0):
    """Invert the Carmean curve by bisection (HT increases with age)."""
    target = ht
    if carmean_ht(code, hi, si) < target:
        return hi
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if carmean_ht(code, mid, si) < target:
            lo = mid
        else:
            hi = mid
    return 0.5 * (lo + hi)


def cycle_growth(trees, si, years):
    """Advance the stand by one growth cycle. Mutates trees in place."""
    ba_stand = stand_ba_per_acre(trees)
    bals = bal_per_tree(trees)
    relhts = relht_per_tree(trees)
    for t, bal, relht in zip(trees, bals, relhts):
        code = t["species"]
        g_mod = gmod(code, bal)
        # height: potential growth over 10 years of age, scaled by PHMOD
        age0 = age_from_height(code, t["height"], si)
        pot_h = carmean_ht(code, age0 + years, si) - carmean_ht(code, age0, si)
        phmod = (1.0 - (1.0 - g_mod) * (1.0 - relht)) * C.PHMOD_FACTOR.value
        t["height"] = t["height"] + pot_h * phmod
        # diameter: iterate annual basal-area growth (ft2/yr) for the cycle, BAL fixed
        ba = tree_ba(t["dbh"])
        for _ in range(years):
            ba += potbag(code, math.sqrt(ba / BA_PER_IN2), si) * g_mod
        t["dbh"] = math.sqrt(ba / BA_PER_IN2)
        # crown ratio: Holdaway eq. with the stand BA at cycle start; change capped at 1 point/yr
        if code in gen.CROWN_RATIO:
            new_cr = gen.crown_ratio_pct(code, t["dbh"], ba_stand)
            old_cr = t["cr"]
            cap = 1.0 * years
            t["cr"] = old_cr + max(-cap, min(cap, new_cr - old_cr))
            if code in gen.CROWN_WIDTH:
                t["fcw"] = gen.crown_width_ft(code, t["dbh"], t["cr"], 0.0)
    return trees


# ---------------------------------------------------------------- summary
def summary(trees, year):
    n = len(trees) / ACRES
    ba = stand_ba_per_acre(trees)
    saw = sum(tree_ba(t["dbh"]) for t in trees if t["dbh"] > C.GENERATOR["sawtimber_min_dbh"].value) / ACRES
    dq = math.sqrt(ba / (n * BA_PER_IN2)) if n else 0.0
    return dict(year=year, tpa=n, ba=ba, saw_ba=saw, qmd=dq,
                b_line=gen.b_line(n), c_line=gen.c_line(n), a_line=gen.a_line(n),
                mean_ht=sum(t["height"] for t in trees) / len(trees))


def run(args):
    mix = gen.parse_mix(args.mix)
    trees = gen.generate(args.site_class, mix, args.ba, args.seed, args.hopkins)
    for t in trees:
        t.setdefault("age", None)
    si = args.si
    years = int(C.SIM["years"].value if args.years is None else args.years)
    cycle = int(C.GROWTH_CYCLE_YEARS.value)
    rows = [summary(trees, 0)]
    start = [dict(t) for t in trees]
    first_cycle = None
    for y in range(cycle, years + 1, cycle):
        cycle_growth(trees, si, cycle)
        if first_cycle is None:
            first_cycle = [t["dbh"] - s["dbh"] for t, s in zip(trees, start)]
        rows.append(summary(trees, y))
    return trees, rows, start, first_cycle


def check(trees, start, rows, first_cycle):
    """Tests from the design doc (a)-(d). Returns a list of (name, passed, detail)."""
    out = []
    # (a) year-0 stand matches the generator output
    s0 = rows[0]
    gen_ba = sum(tree_ba(t["dbh"]) for t in start) / ACRES
    out.append(("a: year-0 BA equals generator", abs(s0["ba"] - gen_ba) < 1e-6,
                f"BA {s0['ba']:.3f} vs {gen_ba:.3f}"))
    # (b) no negative or shrinking diameters
    shrink = sum(1 for t, s in zip(trees, start) if t["dbh"] < s["dbh"] - 1e-9)
    out.append(("b: no DBH decreases", shrink == 0, f"{shrink} trees shrank"))
    # (c) first-cycle diameter growth per tree, in/yr, for trees with DBH >= 5 (large-tree equations)
    cyc = C.GROWTH_CYCLE_YEARS.value
    rates = [d / cyc for t, d in zip(start, first_cycle) if t["dbh"] >= 5.0]
    lo, hi = min(rates), max(rates)
    frac_in = sum(1 for r in rates if 0.02 <= r <= 0.35) / len(rates)
    out.append(("c: first-cycle DBH growth 0.02-0.35 in/yr for trees >= 5 in",
                frac_in >= 0.95, f"range {lo:.3f} to {hi:.3f} in/yr; {frac_in*100:.0f}% in range"))
    # (d) BA does not exceed the A-line. Mortality is OFF, so this is expected to fail
    # once growth fills the stand; report it, do not hide it.
    worst = max(r["ba"] - r["a_line"] for r in rows)
    out.append(("d: BA stays below A-line (mortality OFF, expected to fail late)",
                worst <= 0, f"max BA minus A-line = {worst:.1f} ft2/ac"))
    return out


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--site-class", default="enriched")
    ap.add_argument("--mix", default="SM=35,YB=15,AB=15,RM=10,WA=5,EH=10,WP=5,RS=5")
    ap.add_argument("--ba", type=float, default=65.0)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--hopkins", type=float, default=C.GENERATOR["hopkins_index"].value)
    ap.add_argument("--si", type=float, default=C.SITE_INDEX_BASE.value, help="site index, ft at base age 50 (placeholder)")
    ap.add_argument("--years", type=int, default=None)
    ap.add_argument("--csv", help="write final trees to this CSV")
    args = ap.parse_args(argv)

    trees, rows, start, first_cycle = run(args)
    print(f"site index {args.si} ft (placeholder); light OFF; mortality OFF")
    print(f"{'year':>5} {'TPA':>7} {'BA':>7} {'saw BA':>7} {'QMD':>6} {'B-line':>7} {'A-line':>7} {'mean HT':>8}")
    for r in rows:
        print(f"{r['year']:>5} {r['tpa']:>7.1f} {r['ba']:>7.2f} {r['saw_ba']:>7.2f} {r['qmd']:>6.2f} "
              f"{r['b_line']:>7.1f} {r['a_line']:>7.1f} {r['mean_ht']:>8.1f}")
    for name, ok, detail in check(trees, start, rows, first_cycle):
        print(f"[{'PASS' if ok else 'FAIL'}] {name}: {detail}")
    if args.csv:
        with open(args.csv, "w", newline="") as f:
            w = csv.writer(f)
            w.writerow(["tree_id", "species", "dbh_in", "height_ft", "crown_ratio_pct", "crown_width_ft"])
            for i, t in enumerate(trees, 1):
                w.writerow([i, t["species"], f"{t['dbh']:.2f}", f"{t['height']:.1f}",
                            "" if t["cr"] is None else f"{t['cr']:.1f}",
                            "" if t["fcw"] is None else f"{t['fcw']:.1f}"])
        print(f"wrote {args.csv}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
