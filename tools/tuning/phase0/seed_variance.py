"""Test 1: seed variance of the alpha batch at default parameters.

One seed = one alpha batch (4 stands, 230 years, the tuner's FLAGS). Stands are seeded by their id,
so batch k uses stand ids 4k..4k+3 from one 40-stand CLI run. With pasture and si60 every stand has
the same parameters, so the only per-stand difference is the seed (and the block origin). Batch 0 is
the tuner's default run, which is checked against the saved run 0 of the 261-run output.

Each target is graded exactly as the tuner grades it (run_tuning.target_value). The probe targets
(P1-P7) do not depend on any stand, so their seed sigma is zero by construction.
"""
import csv
import math
import os
import subprocess

from common import (BIN, FLAGS, STAND_YEARS, STANDS_PER_BATCH, T, band_half, default_param_file,
                    ensure_dir, md_table, read_stand_rows, run_probe, target_values, R)

N_SEEDS = 10


def run(raw_dir, runs_dir):
    raw = ensure_dir(raw_dir)
    pfile, _ = default_param_file(raw)
    probe = run_probe(pfile)
    tgts = T.all_targets()

    n_stands = N_SEEDS * STANDS_PER_BATCH
    stands = os.path.join(raw, "seed_batch_stands.csv")
    res = subprocess.run([BIN, "batch", str(n_stands), str(STAND_YEARS), "2", stands, "", FLAGS, pfile],
                         capture_output=True, text=True)
    if res.returncode != 0 or not os.path.exists(stands):
        raise RuntimeError(res.stderr[-500:])
    header, rows = read_stand_rows(stands)

    per_seed = []  # one {target id: value} per seed
    for k in range(N_SEEDS):
        ids = set(range(k * STANDS_PER_BATCH, (k + 1) * STANDS_PER_BATCH))
        sub = os.path.join(raw, f"seed_{k:02d}_stands.csv")
        with open(sub, "w", newline="") as f:
            w = csv.DictWriter(f, fieldnames=header)
            w.writeheader()
            w.writerows(r for r in rows if int(r["stand_id"]) in ids)
        per_seed.append(target_values(tgts, probe, R.parse_stands(sub)))

    # Check: batch 0 should reproduce the saved default run (run 0) of the 261-run output.
    check = None
    runs_csv = os.path.join(runs_dir, "runs.csv")
    if os.path.exists(runs_csv):
        with open(runs_csv, newline="") as f:
            r0 = next(r for r in csv.DictReader(f) if r["run_id"] == "0")
        diffs = [abs(per_seed[0][t["id"]] - float(r0[f"x_{t['id']}"])) for t in tgts]
        check = max(diffs)

    stats = []
    for t in tgts:
        xs = [s[t["id"]] for s in per_seed]
        m = sum(xs) / len(xs)
        sd = math.sqrt(sum((x - m) ** 2 for x in xs) / (len(xs) - 1))
        half = band_half(t)
        outside = sum(1 for x in xs if x < t["lo"] or x > t["hi"])
        stats.append(dict(id=t["id"], group=t["group"], lo=t["lo"], hi=t["hi"], half=half, mean=m, sd=sd,
                          ratio=sd / half if half > 0 else float("nan"), outside=outside,
                          probe=("probe" in t)))
    return stats, check


def table(stats):
    rows = []
    for s in stats:
        note = " (probe, no stand)" if s["probe"] else ""
        rows.append([s["id"] + note, s["group"], f"{s['lo']:.4g} to {s['hi']:.4g}", f"{s['half']:.4g}",
                     f"{s['mean']:.4g}", f"{s['sd']:.3g}", f"{s['ratio']:.3g}", f"{s['outside']} of {N_SEEDS}"])
    head = ["target", "group", "band", "half-width", "mean over seeds", "sigma (seed)", "sigma / half-width",
            "seeds outside band"]
    return md_table(head, rows)


if __name__ == "__main__":
    import sys
    raw = sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "out", "phase0")
    runs = sys.argv[2] if len(sys.argv) > 2 else "/home/ben/projects/ForestSim/tools/tuning/out/20261208-202116"
    st, chk = run(raw, runs)
    print(table(st))
    print("max |batch 0 - saved run 0|:", chk)
