#!/usr/bin/env python3
"""Light-delivery check.

1. Light model comparison: the same pasture stand (tuned defaults) under each light model, 30 years.
2. Solar flux sweep: par_scale (incident PAR per sine-hour) from 0.5x to 2x the current 3.5, 250 years, light c2.

For each run it reports the absorbed share of incident light per year (absorbed PAR per ground area divided by
incident PAR over the leaf-on season), LAI, and basal area, so the flux and the canopy response can be read together.
"""
import csv, json, subprocess, sys, time
from collections import defaultdict
from pathlib import Path

DIR = Path(__file__).resolve().parent
SIM = DIR.parents[1] / "tools" / "ne-beta" / "target" / "release" / "sim"
REG = DIR.parents[1] / "tools" / "tuning" / "registry.csv"
OUT = DIR / "flux"
AREA_M2 = 64.0 * 64.0            # torus side 64 m (manifest site)
LEAF_ON_SINT_H = 1182.0          # integral of sin(alpha) dt over leaf-on days, hours (computed from the site latitude)
BASE_SCALE = 3.5
SCALES = [0.5, 0.75, 1.0, 1.5, 2.0]   # multipliers of BASE_SCALE


def run(name, args):
    out = OUT / name
    if (out / "stand_annual.csv").exists():
        return out
    cmd = [str(SIM), "run", "--registry", str(REG), "--stand", "pasture", "--start-year", "2000",
           "--seed", "1", "--threads", "4", "--out", str(out)] + args
    t = time.time()
    subprocess.run(cmd, check=True, capture_output=True, text=True)
    print(f"{name}: {time.time()-t:.0f} s", flush=True)
    return out


def summarise(out, scale, years_every=(5, 10, 15, 20, 25, 50, 100, 150, 200, 249)):
    ab = defaultdict(float)
    for r in csv.DictReader((out / "trees_annual.csv").open()):
        y = int(r["year"]) - 2000
        ab[y] += float(r["absorbed_spring_mol"]) + float(r["absorbed_summer_mol"]) + float(r["absorbed_sky_mol"])
    stand = {int(r["year"]) - 2000: r for r in csv.DictReader((out / "stand_annual.csv").open())}
    rows = []
    for y in years_every:
        if y not in stand or y not in ab:
            continue
        incident = scale * LEAF_ON_SINT_H
        share = (ab[y] / AREA_M2) / incident if incident else float("nan")
        s = stand[y]
        rows.append((y, round(share, 3), round(float(s["lai"]), 2), round(float(s["ba_all_ft2_ac"]), 1), round(float(s["tpa_all_ac"]), 0)))
    return rows


def main():
    OUT.mkdir(exist_ok=True)
    results = {}
    for light in ["open", "r0", "c2"]:  # c3 panics in c3_cv.rs:153 (sky cell absorbed > entering); excluded until fixed
        results[f"light_{light}"] = summarise(run(f"light_{light}_30y", ["--light", light, "--years", "30"]), BASE_SCALE)
    for m in SCALES:
        val = BASE_SCALE * m
        results[f"scale_{val:.3f}"] = summarise(run(f"scale_{val:.3f}_250y", ["--light", "c2", "--years", "250", "--set", f"par_scale={val}"]), val)
    with (OUT / "summary.csv").open("w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["run", "year", "absorbed_share", "lai", "ba_all_ft2_ac", "tpa_all"])
        for k, rows in results.items():
            for r in rows:
                w.writerow([k, *r])
    print("wrote", OUT / "summary.csv")


if __name__ == "__main__":
    sys.exit(main())
