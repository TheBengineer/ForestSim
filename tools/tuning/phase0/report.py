"""Phase-0 report (T07): runs the three cheap tests on alpha and writes phase0/report.md.

  python3 tools/tuning/phase0/report.py [raw_dir] [runs_dir]

raw_dir   where the raw CSVs go (default tools/tuning/out/phase0, untracked)
runs_dir  the 261-run tuning output (default: the copy in the main checkout)
"""
import os
import sys

from common import DEFAULT_RAW, DEFAULT_RUNS_DIR, TUNING
import seed_variance
import correlation
import sphere_timing


def main(raw_dir, runs_dir):
    stats, check = seed_variance.run(raw_dir, runs_dir)
    corr = correlation.run(raw_dir, runs_dir)
    timing = sphere_timing.run(raw_dir)

    max_ratio = max((s for s in stats if not s["probe"]), key=lambda s: s["ratio"])
    stand_stats = [s for s in stats if not s["probe"]]
    n_ratio_gt_half = sum(1 for s in stand_stats if s["ratio"] >= 1.0)
    eff = corr["eff"]
    sphere = [s for s in timing["steps"] if s["light"] == "sphere"]
    flat = [s for s in timing["steps"] if s["light"] == "flat"]

    parts = []
    parts.append("# Phase 0 report (T07): cheap tests on alpha\n")
    parts.append(
        "Scope: the alpha engine (`tools/ne-engine`) built as is, and driven only through its CLI "
        "(`batch`, `probe`, `params`) and the existing tuning helpers (`run_tuning.py`, `targets.py`). "
        "No alpha source was changed. The alpha binary built without errors in this worktree "
        "(`cargo build --release`, no external crates).\n")
    parts.append("## Summary\n")
    parts.append(
        f"- **Seed noise is small against the bands.** Across 10 seeds of the 4-stand alpha batch, the largest "
        f"sigma over half-width is {max_ratio['ratio']:.2f} ({max_ratio['id']}). "
        f"{n_ratio_gt_half} of the {len(stand_stats)} stand targets have sigma at or above their half-width. "
        "The default batch misses most bands by a systematic amount, not by seed noise. "
        f"The batch-to-batch check reproduces the saved default run 0 to {check:.1e}.")
    parts.append(
        f"- **Targets are highly redundant.** Of 37 targets, {len(corr['pairs'])} pairs have "
        f"|Spearman| >= 0.9. The effective number of independent targets is {eff['li_ji']:.0f} (Li and Ji), "
        f"{eff['nyholt']:.0f} (Nyholt), and the participation ratio is {eff['pr']:.1f}. "
        "The grading should use the lower estimate when it decides how far a miss is significant.")
    s_range = [s["step"] for s in sphere]
    parts.append(
        f"- **Sphere light is slow at about 10,000 crowns.** One simulated year costs about "
        f"{min(s_range) * 1000:.0f} to {max(s_range) * 1000:.0f} ms at 9,656 to 10,419 trees per acre. The flat light costs about "
        f"{min(s['step'] for s in flat) * 1000:.0f} to {max(s['step'] for s in flat) * 1000:.0f} ms at the same count, "
        "so the sphere is roughly 10 to 20 times more expensive per year.\n")

    parts.append("## Test 1: seed variance of the alpha batch at default parameters\n")
    parts.append(
        "Method. One seed is one alpha batch: 4 stands, 230 years, the tuner's flags "
        "(`pasture,establish,light,vigor,si60`), default parameters written as in run 0 of the tuner. "
        "Stands are seeded by their id, so seed k uses stand ids 4k to 4k+3 from one 40-stand CLI run. "
        "With `pasture` and `si60`, all stands share parameters, so the only per-stand difference is the seed "
        "(and the block origin). Each target is graded as the tuner grades it. Sigma is the sample standard "
        "deviation over the 10 batch means. The probe targets (P1 to P7) come from a single seedling, "
        "so they have no seed dependence and sigma is 0 by construction. "
        f"Check: batch 0 matches saved run 0 of `out/20261208-202116` to {check:.1e} on all 37 targets.\n")
    parts.append(seed_variance.table(stats) + "\n")
    parts.append(
        "Reading. A batch mean is an average of 4 stands, so the sigma for a single stand is roughly twice "
        "the batch sigma (if the stands are independent). Even then, the largest ratio stays near 0.7, so seed "
        "noise alone does not fill a band. Misses in E1 (TPA at 10 years: mean 5,232 against 8,000 to 12,000) and "
        "in most model and FIA targets are systematic.\n")

    parts.append("## Test 2: Spearman correlation across the 261 runs\n")
    parts.append(
        "Method. The `x_<id>` columns of `out/20261208-202116/runs.csv` (261 runs by 37 targets) are ranked "
        "per target, with average ranks for ties, and the Pearson correlation of the ranks is the Spearman "
        "matrix. The effective count of independent targets uses the eigenvalues of that matrix: Li and Ji "
        "(2005) and Nyholt (2004). The participation ratio is shown as a cross-check. The full 37 by 37 matrix "
        "is in `spearman_matrix.csv` in the raw folder.\n")
    parts.append(correlation.table(corr) + "\n")
    parts.append(
        "Reading. The estimates disagree (11 against 29). The eigenvalues are dominated by a few directions, "
        "and the participation ratio of about 4 says the targets move mostly together. The high pairs are "
        "within families: the model and FIA basal area and QMD targets for the same age, and FIA height at "
        "neighbouring ages. P2 and P3 (seedling heights at year 10, open and shaded) rank the runs "
        "identically.\n")

    parts.append("## Test 3: sphere light at about 10,000 crowns (timing through the CLI)\n")
    parts.append(
        "Method. The CLI cannot set a crown count, so the probe uses a parameter file that raises seed rain "
        f"to {timing['seed_rain']} trees per acre per year (inside the tunable range). A pasture from seed then "
        "reaches about 10,000 trees by year 11. The stand is one 1-acre block, single-threaded. The timing is the "
        "batch's own compute time. The marginal cost of a step is the median time of a run one year longer "
        "minus the median time of a run of the current length, which is valid because the trajectory is "
        "deterministic. The same probe with flat light is shown for comparison. Its trajectory has slightly more "
        "trees at each year, so the rows compare at similar counts, not identical ones.\n")
    parts.append(sphere_timing.table(timing) + "\n")
    parts.append(
        f"Reading. The sphere step is {min(s_range) * 1000:.0f} to {max(s_range) * 1000:.0f} ms per simulated year at "
        f"9,656 to 10,419 crowns, so the single-stand estimate has a wide spread. The flat light costs "
        f"{min(s['step'] for s in flat) * 1000:.0f} to {max(s['step'] for s in flat) * 1000:.0f} ms per year at the same "
        "count. The light step is therefore the dominant cost of a sphere-light stand, and the sphere is about "
        f"{min(s_range) / max(s['step'] for s in flat):.0f} to {max(s_range) / min(s['step'] for s in flat):.0f} times "
        "slower than flat light per year at this crown count. A 230-year run was not timed.\n")

    parts.append("## Files\n")
    parts.append(
        "- `tools/tuning/phase0/common.py`, `seed_variance.py`, `correlation.py`, `sphere_timing.py`, `report.py`: "
        "the tests. Run `python3 tools/tuning/phase0/report.py` to regenerate this report.\n"
        f"- Raw outputs for this run: `{raw_dir}` (not committed).\n")
    return "\n".join(parts)


if __name__ == "__main__":
    raw = sys.argv[1] if len(sys.argv) > 1 else DEFAULT_RAW
    runs = sys.argv[2] if len(sys.argv) > 2 else DEFAULT_RUNS_DIR
    text = main(raw, runs)
    out = os.path.join(os.path.dirname(os.path.abspath(__file__)), "report.md")
    with open(out, "w") as f:
        f.write(text)
    print("wrote", out)
