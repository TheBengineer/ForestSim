---
title: Wave 3 build questions (tuning)
slug: tools-tuning-wave3-questions-txt
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE3_QUESTIONS.txt
group: tuning-doc
kind: notes
status: read
tags: [wave3, light-model, sim-loop, verification, parameters, units, open-questions]
data_refs: [tools/tuning/registry.csv]
summary: Wave 3 worker log of open questions from the verify, light-model (R0, C1, C2, C3) and sim-loop branches, covering units, tolerances and PM decisions still needed.
---

# Wave 3 build questions (tuning)

## What it is

Internal plain-text status log (49 lines, no author name or date) written by the Wave 3 build workers for the ForestSim project. Each line is tagged with its work stream: `wave3/verify`, `wave3/c2-fragment`, `wave3/c1-voxel`, `wave3/r0`, `wave3/sim-loop` and `wave3/c3-cv`. It records what each branch built, which conventions were chosen, and what the project manager (PM) must decide or wire up before acceptance. It is not a published paper or dataset, and it contains no measured stand data. It does cite SPEC sections, BUILD_PLAN items, WAVE1/WAVE2 question numbers, and a registry fixture.

## Key facts

- Branch bases: the worktrees were on commit 2cc4eb6, and each branch was re-created from beta at 3ed18f3 (lines 1, 17, 26, 47).
- Breast height used by the verify check is 1.37 m (BREAST_HEIGHT_M) (line 6).
- Energy and carbon checks use relative tolerance 1e-9 scaled by term magnitude, with a floor of 1 (so 1e-9 absolute for small terms). Leaf re-bin uses 1e-12 relative (line 5). These tolerances are the worker's choice, not from the spec.
- Full-scene C1 voxel ray count: 16,384 rays per direction at 0.5 m on a 64 m block, and 65,536 at 0.25 m (line 22). Both values are consistent with (64 / cell size)^2.
- C1 single-crown vertical-beam error: 3.6% at 0.5 m and 1.2% at 0.25 m, against a 5% acceptance limit (line 23).
- C1 occupancy sub-sample count SUBSAMPLES = 4 (line 23).
- C2 and R0 ray grid: cfg.floor_cell_m, with 0.25 m recommended for the R0 comparison to match the WAVE1 Q32 per-crown grid (lines 12, 9). Analytic single-crown value converges at about h^1.2 in grid size (line 12).
- C2 scale for S3 dense scene: about 2,000 crowns. Timing not yet measured (line 16). Torus shadows reach about 290 m at the lowest sun (SPEC section 12, item 9) (line 14).
- C3 control-variate test: 15 of 46 sky directions gives 31 to 38% sparse error with the control variate (summer 7 to 8.5%). Without the control variate, summer error is 5.3 to 6.2%. The target was a one-third reduction in sky-pass cost, which was not met (line 46).
- Demo sim constants (placeholders in sim.rs, not yet in the registry): STEM_FRACTION 0.6, CLUMPING 0.8, HOPKINS_INDEX 40, LIGHT_EMA_WEIGHT 0.5, WOOD_DENSITY 400,000 g/m³, DEMO_LAD 0.25 m²/m³, DEMO_SAPWOOD_FRACTION 0.3, LATERAL_SECTORS 8 (line 35).
- Default seed input is 0.05 seedlings per m² of block (line 34). WAVE1 Q6 gives a range of 0.247 to 24.7 per m² (line 34). The registry fixture stores seed_input in seedlings per acre on a log scale (line 34).
- Default par_scale is 3.5 mol PAR per sin-alpha hour, with a source tag of NSRDB (line 33).
- Conifer carbon duration fractions are {spring 0.2, summer 0.8}. Deciduous trees use {spring 0, summer 1} and get no spring light (line 40).
- Demo starting stand is 16 trees (line 35).
- Mortality and crown-width coefficients are one value for all species (crown width uses SUGAR_MAPLE_CW_CHECK for every species) (line 36).

## Use in this project

This note answers which simulator parameters, units and conventions are still open before the Wave 3 light models (R0, C1, C2, C3) and the sim loop can be accepted. It is the main pointer to the registry rows and placeholder constants that the parameter file still needs.

## Caveats

- Status log, not a finished report. Many lines are open decisions for the PM rather than results.
- Units are contradictory in places. LightResult.absorbed is documented as per m² of ground, but the energy identity only closes with block-total mol PAR·m² (lines 11, 18, 25). Output columns named ft2 receive mol PAR per m² (line 37). These need a PM ruling.
- No measured stand data are in this file. The accuracy and ray-count figures come from the workers' own test runs and are unverified against a second run.
- Several values are placeholders or fixtures marked [ph] or from the registry fixture, not measured forest data.
- The line 6 breast-height check is a height guard, not a DBH check, because trees have no below-breast-height DBH field.
- Timing at scale (S3, about 2,000 crowns) was not benchmarked for any model.
- The C3 acceptance result is a failed target, not a passing one.

## Related

- No related notes are linked, since the slugs of other KB source notes are not confirmed.
