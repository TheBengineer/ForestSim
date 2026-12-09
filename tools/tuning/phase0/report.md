# Phase 0 report (T07): cheap tests on alpha

Scope: the alpha engine (`tools/ne-engine`) built as is, and driven only through its CLI (`batch`, `probe`, `params`) and the existing tuning helpers (`run_tuning.py`, `targets.py`). No alpha source was changed. The alpha binary built without errors in this worktree (`cargo build --release`, no external crates).

## Summary

- **Seed noise is small against the bands.** Across 10 seeds of the 4-stand alpha batch, the largest sigma over half-width is 0.34 (F_ba560). 0 of the 30 stand targets have sigma at or above their half-width. The default batch misses most bands by a systematic amount, not by seed noise. The batch-to-batch check reproduces the saved default run 0 to 5.0e-05.
- **Targets are highly redundant.** Of 37 targets, 34 pairs have |Spearman| >= 0.9. The effective number of independent targets is 11 (Li and Ji), 29 (Nyholt), and the participation ratio is 4.1. The grading should use the lower estimate when it decides how far a miss is significant.
- **Sphere light is slow at about 10,000 crowns.** One simulated year costs about 678 to 1096 ms at 9,656 to 10,419 trees per acre. The flat light costs about 59 to 62 ms at the same count, so the sphere is roughly 10 to 20 times more expensive per year.

## Test 1: seed variance of the alpha batch at default parameters

Method. One seed is one alpha batch: 4 stands, 230 years, the tuner's flags (`pasture,establish,light,vigor,si60`), default parameters written as in run 0 of the tuner. Stands are seeded by their id, so seed k uses stand ids 4k to 4k+3 from one 40-stand CLI run. With `pasture` and `si60`, all stands share parameters, so the only per-stand difference is the seed (and the block origin). Each target is graded as the tuner grades it. Sigma is the sample standard deviation over the 10 batch means. The probe targets (P1 to P7) come from a single seedling, so they have no seed dependence and sigma is 0 by construction. Check: batch 0 matches saved run 0 of `out/20261208-202116` to 5.0e-05 on all 37 targets.

| target | group | band | half-width | mean over seeds | sigma (seed) | sigma / half-width | seeds outside band |
|---|---|---|---|---|---|---|---|
| P1 (probe, no stand) | seedling | 0.33 to 0.5 | 0.085 | 0.45 | 0 | 0 | 0 of 10 |
| P2 (probe, no stand) | seedling | 13 to 17 | 2 | 11.7 | 0 | 0 | 10 of 10 |
| P3 (probe, no stand) | seedling | 6 to 8 | 1 | 6.811 | 0 | 0 | 0 of 10 |
| P4 (probe, no stand) | seedling | 1.8 to 2.4 | 0.3 | 2.287 | 0 | 0 | 0 of 10 |
| P5 (probe, no stand) | seedling | 0.4 to 0.7 | 0.15 | 0.9716 | 1.17e-16 | 7.8e-16 | 10 of 10 |
| P6 (probe, no stand) | seedling | 1 to 2 | 0.5 | 1.925 | 0 | 0 | 0 of 10 |
| P7 (probe, no stand) | seedling | 1 to 2 | 0.5 | 1.392 | 0 | 0 | 0 of 10 |
| E1 | expert | 8000 to 1.2e+04 | 2000 | 5232 | 29.4 | 0.0147 | 10 of 10 |
| E2 | expert | 3 to 5 | 1 | 5.573 | 0.0126 | 0.0126 | 10 of 10 |
| M_QMD49 | model | 5.4 to 6.6 | 0.6 | 9.725 | 0.0501 | 0.0836 | 10 of 10 |
| M_QMD67 | model | 7.2 to 8.8 | 0.8 | 12.45 | 0.108 | 0.135 | 10 of 10 |
| M_QMD87 | model | 9 to 11 | 1 | 14.28 | 0.163 | 0.163 | 10 of 10 |
| M_QMD114 | model | 10.8 to 13.2 | 1.2 | 14.45 | 0.387 | 0.322 | 10 of 10 |
| M_QMD157 | model | 12.6 to 15.4 | 1.4 | 16.7 | 0.322 | 0.23 | 10 of 10 |
| M_BA30 | model | 77.35 to 104.6 | 13.65 | 169.4 | 1.14 | 0.0835 | 10 of 10 |
| M_BA49 | model | 86.7 to 117.3 | 15.3 | 206.1 | 1.94 | 0.127 | 10 of 10 |
| M_BA87 | model | 93.5 to 126.5 | 16.5 | 137 | 3.5 | 0.212 | 10 of 10 |
| M_BA157 | model | 98.6 to 133.4 | 17.4 | 170.2 | 2.83 | 0.163 | 10 of 10 |
| M_BA230 | model | 101.1 to 136.8 | 17.85 | 178.3 | 4.27 | 0.239 | 10 of 10 |
| F_ba560 | fia | 66 to 86 | 10 | 170.7 | 3.39 | 0.339 | 10 of 10 |
| F_ba585 | fia | 80 to 108 | 14 | 137.4 | 3.19 | 0.228 | 10 of 10 |
| F_ba5125 | fia | 88 to 127 | 19.5 | 159.8 | 2.64 | 0.135 | 10 of 10 |
| F_ht540 | fia | 42 to 54 | 6 | 42.71 | 0.263 | 0.0438 | 0 of 10 |
| F_ht560 | fia | 47 to 59 | 6 | 56.74 | 0.275 | 0.0458 | 0 of 10 |
| F_ht585 | fia | 50 to 64 | 7 | 61.32 | 1.15 | 0.164 | 0 of 10 |
| F_ht5125 | fia | 49 to 70 | 10.5 | 50.41 | 1.33 | 0.127 | 1 of 10 |
| F_qmd560 | fia | 8.3 to 10.5 | 1.1 | 11.39 | 0.0791 | 0.0719 | 10 of 10 |
| F_qmd585 | fia | 9.1 to 11.5 | 1.2 | 14.21 | 0.131 | 0.109 | 10 of 10 |
| F_qmd5125 | fia | 9.6 to 14 | 2.2 | 14.84 | 0.23 | 0.105 | 10 of 10 |
| F_saw40 | fia | 8 to 30 | 11 | 21.13 | 1.15 | 0.104 | 0 of 10 |
| F_saw60 | fia | 22 to 45 | 11.5 | 134.1 | 3.04 | 0.264 | 10 of 10 |
| F_saw85 | fia | 38 to 70 | 16 | 130.1 | 3.17 | 0.198 | 10 of 10 |
| F_saw125 | fia | 52 to 94 | 21 | 138.8 | 2.1 | 0.0999 | 10 of 10 |
| F_tpa540 | fia | 84 to 162 | 39 | 570 | 6.5 | 0.167 | 10 of 10 |
| F_tpa560 | fia | 120 to 174 | 27 | 241.4 | 6.84 | 0.254 | 10 of 10 |
| F_tpa585 | fia | 116 to 180 | 32 | 125 | 3.21 | 0.1 | 0 of 10 |
| F_tpa5125 | fia | 84 to 196 | 56 | 133.6 | 5.79 | 0.103 | 0 of 10 |

Reading. A batch mean is an average of 4 stands, so the sigma for a single stand is roughly twice the batch sigma (if the stands are independent). Even then, the largest ratio stays near 0.7, so seed noise alone does not fill a band. Misses in E1 (TPA at 10 years: mean 5,232 against 8,000 to 12,000) and in most model and FIA targets are systematic.

## Test 2: Spearman correlation across the 261 runs

Method. The `x_<id>` columns of `out/20261208-202116/runs.csv` (261 runs by 37 targets) are ranked per target, with average ranks for ties, and the Pearson correlation of the ranks is the Spearman matrix. The effective count of independent targets uses the eigenvalues of that matrix: Li and Ji (2005) and Nyholt (2004). The participation ratio is shown as a cross-check. The full 37 by 37 matrix is in `spearman_matrix.csv` in the raw folder.

| quantity | value |
|---|---|
| runs | 261 |
| targets in matrix | 37 (dropped, constant across runs: none) |
| targets used | 37 |
| effective independent targets, Li and Ji | 11.0 |
| effective independent targets, Nyholt | 28.9 |
| participation ratio (sum lambda)^2 / sum lambda^2 | 4.1 |
| largest eigenvalues | 15.03, 9.06, 3.98, 2.49, 2.14 |
| pairs with |Spearman| >= 0.9 | 34 |

| target A | target B | Spearman |
|---|---|---|
| P2 | P3 | +1.000 |
| M_BA87 | F_ba585 | +0.998 |
| M_QMD87 | F_qmd585 | +0.998 |
| M_QMD49 | F_qmd560 | +0.992 |
| M_QMD67 | F_qmd560 | +0.988 |
| M_QMD114 | F_qmd5125 | +0.988 |
| M_QMD49 | M_QMD67 | +0.974 |
| M_BA157 | M_BA230 | +0.974 |
| M_BA157 | F_ba5125 | +0.972 |
| M_BA230 | F_ba5125 | +0.964 |
| F_ba585 | F_saw85 | +0.958 |
| M_BA87 | F_saw85 | +0.956 |
| M_QMD157 | F_qmd5125 | +0.956 |
| M_BA49 | F_ba560 | +0.955 |
| F_ba5125 | F_saw125 | +0.945 |
| F_ht540 | F_ht560 | +0.942 |
| M_BA49 | F_tpa540 | +0.938 |
| M_BA87 | F_ba5125 | +0.936 |
| M_BA87 | M_BA230 | +0.935 |
| M_BA230 | F_ba585 | +0.933 |
| F_saw85 | F_saw125 | +0.933 |
| F_ba585 | F_ba5125 | +0.929 |
| M_QMD114 | M_QMD157 | +0.926 |
| M_BA30 | M_BA49 | +0.923 |
| M_BA87 | M_BA157 | +0.922 |

(9 more pairs in spearman_matrix.csv in the raw folder.)

Reading. The estimates disagree (11 against 29). The eigenvalues are dominated by a few directions, and the participation ratio of about 4 says the targets move mostly together. The high pairs are within families: the model and FIA basal area and QMD targets for the same age, and FIA height at neighbouring ages. P2 and P3 (seedling heights at year 10, open and shaded) rank the runs identically.

## Test 3: sphere light at about 10,000 crowns (timing through the CLI)

Method. The CLI cannot set a crown count, so the probe uses a parameter file that raises seed rain to 1100 trees per acre per year (inside the tunable range). A pasture from seed then reaches about 10,000 trees by year 11. The stand is one 1-acre block, single-threaded. The timing is the batch's own compute time. The marginal cost of a step is the median time of a run one year longer minus the median time of a run of the current length, which is valid because the trajectory is deterministic. The same probe with flat light is shown for comparison. Its trajectory has slightly more trees at each year, so the rows compare at similar counts, not identical ones.

| light | step from year | crowns (trees per acre) at that year | median batch time to that year, s | marginal cost of the step, ms |
|---|---|---|---|---|
| sphere | 10 | 9656 | 1.90 | 1096 |
| sphere | 11 | 10105 | 2.99 | 678 |
| sphere | 12 | 10419 | 3.67 | 724 |
| flat | 10 | 9703 | 0.23 | 62 |
| flat | 11 | 10208 | 0.29 | 59 |
| flat | 12 | 10552 | 0.35 | 61 |

Seed rain 1100 trees per acre per year. Median of 9 repeats per run. Determinism check (year-10 count equal across run lengths): pass (9656 trees per acre at year 10).

Reading. The sphere step is 678 to 1096 ms per simulated year at 9,656 to 10,419 crowns, so the single-stand estimate has a wide spread. The flat light costs 59 to 62 ms per year at the same count. The light step is therefore the dominant cost of a sphere-light stand, and the sphere is about 11 to 19 times slower than flat light per year at this crown count. A 230-year run was not timed.

## Files

- `tools/tuning/phase0/common.py`, `seed_variance.py`, `correlation.py`, `sphere_timing.py`, `report.py`: the tests. Run `python3 tools/tuning/phase0/report.py` to regenerate this report.
- Raw outputs for this run: `/tmp/claude-1000/s/621278778888/scratchpad/phase0` (not committed).
