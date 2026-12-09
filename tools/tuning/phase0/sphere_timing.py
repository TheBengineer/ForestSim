"""Test 3: timing of alpha's sphere light at about 10,000 crowns, through the existing CLI only.

The CLI cannot set a crown count, so the probe grows a pasture from seed with a parameter file that
raises seed rain (seed_rain_per_acre_yr = 1100, inside the tunable range). With the tuner's FLAGS plus
`sphere`, the stand passes about 10,000 trees per acre at about year 11. Every tree is a crown, so the
tree count is the crown count.

Timing: the batch prints its own compute time (stderr "in X s"), which excludes process start-up and
CSV writing. For a fixed seed the trajectory is deterministic, and a run of Y+1 years repeats a run of Y
years exactly, so the marginal cost of one simulated year at N crowns is
    step(Y) = median T(Y+1) - median T(Y),   with N = tree count at year Y.
The same probe is repeated with `light` (flat) to show how much of the step is the sphere light.
One thread, so the timings are not disturbed by parallel work.
"""
import os
import re
import statistics
import subprocess

from common import BIN, FLAGS, ensure_dir, md_table, read_stand_rows

SEED_RAIN = 1100
YEARS = (10, 11, 12, 13)
REPS = 9
TIME_RE = re.compile(r" in ([0-9.]+) s ")


def batch(years, flags, pfile, out_csv):
    res = subprocess.run([BIN, "batch", "1", str(years), "1", out_csv, "", flags, pfile],
                         capture_output=True, text=True)
    if res.returncode != 0:
        raise RuntimeError(res.stderr[-500:])
    secs = float(TIME_RE.search(res.stderr).group(1))
    _, rows = read_stand_rows(out_csv)
    tpa = {int(r["year"]): float(r["tpa"]) for r in rows}
    return secs, tpa


def run(raw_dir):
    raw = ensure_dir(raw_dir)
    pfile = os.path.join(raw, "seed_rain_probe.txt")
    with open(pfile, "w") as f:
        f.write(f"seed_rain_per_acre_yr = {SEED_RAIN!r}\n")
    base = "pasture,establish,si60"

    # Determinism: year-10 tree count must match between runs of different length.
    _, tpa_a = batch(YEARS[0], base + ",sphere", pfile, os.path.join(raw, "t_sphere_a.csv"))
    _, tpa_b = batch(YEARS[-1], base + ",sphere", pfile, os.path.join(raw, "t_sphere_b.csv"))
    deterministic = tpa_a[YEARS[0]] == tpa_b[YEARS[0]]

    timings = {}
    counts = {}
    for label, flags in (("sphere", base + ",sphere"), ("flat", base + ",light")):
        for y in YEARS:
            secs = []
            for r in range(REPS):
                s, tpa = batch(y, flags, pfile, os.path.join(raw, f"t_{label}_{y}.csv"))
                secs.append(s)
            timings[(label, y)] = statistics.median(secs)
            counts[(label, y)] = tpa[y]

    steps = []
    for label in ("sphere", "flat"):
        for y in YEARS[:-1]:
            steps.append(dict(light=label, year=y, crowns=counts[(label, y)],
                              step=timings[(label, y + 1)] - timings[(label, y)],
                              total=timings[(label, y)]))
    return dict(deterministic=deterministic, tpa_year10=tpa_a[YEARS[0]], steps=steps, reps=REPS,
                timings=timings, seed_rain=SEED_RAIN)


def table(res):
    rows = []
    for s in res["steps"]:
        rows.append([s["light"], s["year"], f"{s['crowns']:.0f}", f"{s['total']:.2f}",
                     f"{s['step'] * 1000:.0f}"])
    head = ["light", "step from year", "crowns (trees per acre) at that year", "median batch time to that year, s",
            "marginal cost of the step, ms"]
    out = [md_table(head, rows), ""]
    out.append(f"Seed rain {res['seed_rain']} trees per acre per year. Median of {res['reps']} repeats per run. "
               f"Determinism check (year-10 count equal across run lengths): {'pass' if res['deterministic'] else 'FAIL'}"
               f" ({res['tpa_year10']:.0f} trees per acre at year 10).")
    return "\n".join(out)


if __name__ == "__main__":
    import sys
    raw = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "phase0")
    print(table(run(raw)))
