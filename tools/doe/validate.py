#!/usr/bin/env python3
"""Check the tuned parameter set on seeds not used for tuning (2, 3, 4), same 250-year pasture run."""
import csv, json, sys
from pathlib import Path
DIR = Path(__file__).resolve().parent
sys.path.insert(0, str(DIR))
import doe  # noqa: E402

best = {r["parameter"]: float(r["best_value"]) for r in csv.DictReader((DIR / "best_params.csv").open())}
obs = doe.rh.load_observations(doe.OBS)
out = DIR / "validation.csv"
rows = []
for seed in (2, 3, 4):
    doe.SEED = seed
    res = doe.run_one(f"validate_seed{seed}", best, doe.YEARS, obs, "validate")
    rows.append({"seed": seed, "loss": res.get("loss"), "rmse_log_ba": res.get("rmse_log_ba"),
                 "rmse_log_tpa": res.get("rmse_log_tpa"), "returncode": res.get("returncode")})
    print(rows[-1], flush=True)
with out.open("w", newline="") as fh:
    w = csv.DictWriter(fh, fieldnames=list(rows[0].keys()))
    w.writeheader(); w.writerows(rows)
print("wrote", out)
