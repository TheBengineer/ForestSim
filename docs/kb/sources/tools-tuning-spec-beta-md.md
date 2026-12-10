---
title: Specification, beta (plan v4, phase 0)
slug: tools-tuning-spec-beta-md
source_path: /home/ben/projects/ForestSim/tools/tuning/SPEC_BETA.md
group: tuning-doc
kind: design
status: read
tags: [simulator-spec, light-model, ray-tracing, carbon-allocation, hemlock, northeast-forest, tuning-parameters]
data_refs: []
summary: Draft simulator specification (beta, plan v4 phase 0) covering light passes, carbon, roots, allocation, mortality, recruitment, and measured ray-direction convergence error.
---

# Specification, beta (plan v4, phase 0)

## What it is
Internal design specification for the beta version of the ForestSim individual-tree simulator, marked "draft" in its header. It is part of the tuning folder and follows PLAN_V4.md. It states the model equations and rules for time steps, tree and seedling state, two light passes (spring leaf-off and leaf-on, plus diffuse sky), carbon, roots, leaf economics, allocation, mortality, recruitment, verification invariants, and the accepted blocker decisions. It includes one measured table of ray-direction convergence error on a synthetic 160-crown stand (section 11). Items still marked TBD or [ph] (placeholder) are listed in the text.

## Key facts
- Site latitude is 44 degrees N (section 1).
- Spring sun uses two directions, SE and SW (azimuth ±45° from south), at solar-noon altitude on the March leaf-off date, default 21 March, altitude about 46° (section 2.1). The 46° value is derived: 90° − 44° at equinox.
- Leaf-on sun sampling uses about 200 stratified directions a year for under 5% error on sparse-light cells (section 2.2). Section 12 item 9 and the budget note use different counts (see Caveats).
- Diffuse sky uses 46 Fibonacci directions, about 3% error overall and 4% on sparse-light cells, against a 512-direction reference (section 2.3).
- Ray-convergence reference: 1,246 sun directions (weekly days May–September, 15-minute steps) and 512 sky directions, on 160 ellipsoid crowns over 60 × 60 m with a 1 m floor grid (section 11).
- Stratified sun error, all cells (relative RMSE): 15% at 32 directions, 5.2% at 128, 2.8% at 256, 1.3% at 512. Random sampling is 16%, 7.6%, 5.0%, 3.1% at the same counts (section 11 table).
- Fixed-grid sun error is lowest at 32 and 128 directions (9%, 3.4%) but rises to 5.9% at 256 and 5.7% at 512 (section 11 table).
- Sparse-light cells, stratified sun: 6.5% at 128, 3.5% at 256, 1.6% at 512 directions. Random needs about 512 for the same accuracy (section 11).
- Sky convergence (Fibonacci): 16 directions gives 7.7% (9.4% sparse), 46 gives 3.2% (4.0%), 128 gives 1.4% (section 11).
- Light budget: about 250 directions a year, which is about 80× the PLAN_V4 section 6.1 estimate of 3 (derived ratio: 250 / 3 ≈ 83) (budget note).
- Deciduous crowns use 3 equal-volume shells × 4 height slices, giving 12 segments per crown. Hemlock uses 1 × 4, or 4 segments (section 12 item 2). The per-crown segment count of 12 is derived from the stated layering.
- Root:leaf mass ratio range is 0.5–1.5, a fitted unknown (section 4).
- Fertility range is written as 0.5–1.2 in section 4 and as 0.75–1.25 [ph] in section 12 item 5. The ranges disagree.
- Lateral growth constants: φ = 0.3, e_min = 0.1 m/yr, θ_max = 10° [ph] (section 12 item 4).
- Diffuse share assumed 0.3, searched in tuning over 0.1–0.5 [ph] (section 12 item 8).
- Approximation acceptance per crown: median error ≤ 2%, 95th percentile ≤ 10%, 10-year bias ≤ 1%, stand total within 1%, sparse-cell RMSE ≤ 5% (section 12 item 7).
- Hemlock third (solar-noon) pass is added if spring sparse-cell RMSE > 10% [ph] or more than 5% of seedling outcomes flip [ph] (section 12 item 10).
- Closed-canopy bias trigger: B > +15% [ph], or a 5-point change in seedling survival (section 12 item 11).
- Direction-count test scenes: hardwood and hemlock-mixed at ages 10, 40, and 100, against about 4,000 sun and 512 sky directions. Candidate sun counts are {64, 128, 200, 256, 400}, sky {16, 46, 64}, with 30 replicates (section 12 item 9).

## Use in this project
This spec sets the light-model method and its acceptance thresholds, which answer how much sun-direction and sky-direction sampling is enough for the simulator. It also records the carbon, allocation, mortality, and recruitment equations that the tuning parameters plug into. The convergence table is the main measured evidence in the file and supports the choice of direction counts.

## Caveats
- The file is a draft. Several items are TBD, including substep count, carbon reserve scaling, mortality functional forms, seed kernel scale, and layer definition. Values marked [ph] are placeholders until sourced.
- Section 4 contradicts itself. One paragraph says the uptake term is dropped, while a later bullet defines a saturating uptake U_i = F · u(R_i). Section 12 item 6 then drops uptake again. The current position is item 6, but section 4 still contains both.
- Direction counts conflict: section 2.2 says about 200, section 12 item 9 lists candidates, and the budget note says about 250 a year. None is confirmed as final.
- Section 11 convergence errors are relative to a 1,246-direction reference, not to a physical truth. They come from one stand and one season. The scene uses ellipsoids for all crowns, including conifers, so hemlock results are not represented by it.
- Section 2.1 notes the spring two-pass method may overstate floor light under closed canopy and is untested on hemlock stems.
- The table in section 11 is a measured result on a synthetic stand. It is not field data and has no row in the hard-data list.
- The file references PLAN_V4.md, BLOCKERS_OPUS.md, clump_cone.py, and registry.csv. None of these were read for this note, and no values were taken from them.
- Derived values in Key facts are marked as derived. All other numbers are stated in the spec itself.

## Related
- No related notes are linked. The spec cites PLAN_V4.md, BLOCKERS_OPUS.md, and tools/tuning/registry.csv, but no matching notes were verified.
