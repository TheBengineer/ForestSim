---
title: Cheaper light approximations and tests (research note)
slug: tools-tuning-research-approx-md
source_path: /home/ben/projects/ForestSim/tools/tuning/RESEARCH_APPROX.md
group: tuning-doc
kind: report
status: read
tags: [light-transmittance, ray-tracing, voxel-grid, variance-reduction, gpu, performance-optimization, approximation-testing]
data_refs: []
summary: Ranks cheaper per-year light methods (voxel propagation, A-buffer, sun-band quadrature, QMC, temporal reuse, GPU) with estimated speed-ups and the tests each needs; no code written.
---

# Cheaper light approximations and tests (research note)

## What it is
An internal research note (labelled as an Opus research note, undated in the file) on how to make the per-year light calculation cheaper in the ForestSim summer pass. It sets acceptance criteria taken from SPEC_BETA §12 item 7, estimates the cost of the current parallel-ray design, and ranks candidate methods (exact and approximate) with expected speed-ups and risks. It also covers whether to move light to the GPU, and recommends deferring that. No code was written; speed-ups are order-of-magnitude estimates, and literature or hardware claims are marked *(unverified)* in the source.

## Key facts
- Acceptance criteria (SPEC_BETA §12 item 7, lines 3-8): per-crown median error ≤ 2%, 95th percentile ≤ 10%; NPP sign wrong for ≤ 1% of trees; stand total within 1%; sparse-cell RMSE ≤ 5%; 10-year bias ≤ 1%.
- Direction budget per year (line 3): about 250 directions = 200 stratified sun, 46 sky, 2 spring.
- Raycount test scene (lines 22-23, 25-30): `out/raycount/matrices.npz` holds floor transmission only, with TS = 1,246 sun directions × 3,600 cells and TV = 512 sky directions × 3,600 cells. The scene has 160 crowns, one uniform K per crown, and no layers. Seed 3.
- Dense year-10 variant needed for tests (line 28): about 2,000 small crowns on a 60 × 60 m area.
- Stems by year (line 20): year 10 is about 10,000 stems and is the worst year for cost.
- Baseline ray count (derived from lines 13-15): a 64 m block at 0.25 m ray spacing is about 65,000 rays per direction (256 × 256 grid), or about 16 M rays per year at 250 directions.
- Baseline CPU time (derived, lines 16-17): at an unverified 10-30 M rays/s per core, about 0.5-1.5 s per stand-year on one core.
- Voxel grid size (derived, lines 60-62): 64 × 64 × 32 m at 0.5 m is 128 × 128 × 64, about 1.05 M voxels. Σk in f32 is about 4 MB; the owner list adds about 10-20 MB. At 0.25 m it is about 8.4 M voxels (about 100 MB, 8× the cost).
- Voxel propagation cost (line 65): about 1 M voxel operations per direction, about 0.26 G per year at 250 directions, estimated 0.1-0.3 s per stand-year (unverified). Cost does not depend on stem count.
- Hybrid tracing cost (derived, line 87): tracing true rays from about 10,000 small crowns (8 rays × 60 steps × 250 directions) is about 1.2 G DDA steps per year, judged too expensive.
- Stochastic screen-door error (lines 41-43): a sapling covering 10-30 pixels at p ≈ 0.5 has about 20-30% error per pass; reaching 2% median needs about 100 or more repeats.
- Sun-band plus sky quadrature (lines 136-139): about 60-100 sun bins plus 25-30 off-band sky directions, about 120 directions instead of 250 (about 2×, estimate). A fixed grid gave 5.9% error at 256 directions (line 141, cited as §11 in the source, not in this file).
- Temporal accumulation (lines 112-114): trace about 50 of 200 sun and 12 of 46 sky strata per year; running mean over 4 years; about 4× cheaper (estimate). Main risk is a release lag of about 4 years after a neighbour dies.
- Variance reduction (lines 122, 127): scrambled Sobol or QMC about 1.3-2× fewer directions; control variate about 2× (both estimates, not measured).
- Ranking (lines 154-158): voxel propagation with small crowns reading the field, 5-20× at year 10 and 2-5× at year 100; A-buffer rasterisation 3-10×; packet/frustum tracing 2-4×.
- GPU estimates (lines 181, 198-205): desktop GPU 1-3 G simple rays/s (unverified); year-10 speed-up over a 16-core CPU is 3-10× for ray casting and 5-15× for voxels; phone GPU below a desktop CPU.
- GPU per-year transfer (line 205): crowns up about 0.6 MB (10,000 × about 64 B), results down about 0.6 MB.
- GPU parity tolerances (lines 228-232): per-crown absorbed light median ≤ 1e-4 relative, maximum ≤ 1e-3; floor cells ≤ 1e-5 absolute; stand total ≤ 1e-6 relative.
- Recommended first tests (lines 167-172): sun-band quadrature plus control variate on `matrices.npz` (floor criteria), then voxel propagation at 0.5 m and 0.25 m against a per-crown reference.

## Use in this project
This note decides which speed-up to build for the summer light pass, and how many directions any geometry method has to handle. It is the reference for choosing between voxel propagation, exact A-buffer rasterisation, and direction reduction, and for the GPU defer decision (PLAN_V4 §10, GPU after phase 6).

## Caveats
- Most speed-ups and timings are estimates; the source marks many hardware and literature claims as *(unverified)*. Nothing here has been measured.
- The raycount scene has no per-crown reference, no layers, and only floor matrices, so none of the per-crown or NPP-sign criteria can be tested yet. The per-crown reference and dense year-10 scene are stated prerequisites (§0).
- The 0.5 s per stand-year target and the SPEC_BETA §12 item 7 criteria are quoted from the source; the spec itself is not in this file and was not checked.
- Referenced sections not in this file: SPEC_BETA §12, PLAN_V4 §10, and "§11" (the 5.9% fixed-grid result).
- The file has no date or version; the ranking and recommendation may have changed since it was written.
- Derived numbers (ray counts, voxel counts, step counts, memory) were recomputed from the stated dimensions and are marked as derived above.

## Related
- [NE crown light handoff](../sources/docs-plans-ne-crown-light-handoff-md.md): the crown light work this note builds on (relationship inferred from the topic, not checked against its content).
