---
title: Beta simulator build plan (tools/tuning/BUILD_PLAN.md)
slug: tools-tuning-build-plan-md
source_path: /home/ben/projects/ForestSim/tools/tuning/BUILD_PLAN.md
group: tuning-doc
kind: plan
status: read
tags: [build-plan, beta-simulator, light-model, parameter-tuning, rust, numpy, forest-simulation]
data_refs: []
summary: Work breakdown for the beta forest simulator on branch beta: 34 tasks (T01-T37) in four waves, light-model branch rules, a numpy-only tuning layer, and risks.
---

# Beta simulator build plan (tools/tuning/BUILD_PLAN.md)

## What it is

Planning document for the beta forest simulator (new Rust crate `tools/ne-beta/`, branch `beta`), kept in the tuning folder. It lists the build tasks with goals, inputs, outputs, files, acceptance tests and size estimates, then the dependency graph, the four parallel waves, the branch rules for unsettled design choices, and the risks with their cheapest tests. It is undated in the file body, and it cites SPEC_BETA.md, PLAN_V4.md, BLOCKERS_OPUS.md and RESEARCH_APPROX.md as its sources; none of those were read for this note.

## Key facts

- 34 tasks: T01-T07 (contracts and phase-0), T10-T18 (light), T20-T29 (biology and engine), T30-T37 (tuning layer). Counted from the task tables (derived).
- Size classes: S at most half a day, M about 1-2 days, L about 3-5 days of agent work (§1 header).
- Four waves, at most 6 concurrent agents; Wave 1 is agents A-F, and Wave 4 starts after T12, T14-T16 and T26 merge (§4).
- Compute: 32 cores on the build machine; fitting limited to 3 days per fit stage (§7, item 3).
- Python is numpy-only; scipy and scikit-learn are not installed (§0 header, §7 item 1).
- Default crown cell layout: 3 shells × 4 slices (`n_shell` × `n_slice`); hemlock uses 1 × 4 (T02).
- Site latitude 44° (Agent A, T02 site definition).
- Reference scenes for the light tests: S1 has 160 crowns, S3 is a dense year-10 stand of about 2,000 crowns, and S2 is S1 with 3 × 4 cells (T13).
- Reference ray counts: 4,000 sun and 512 sky directions (T13); the Agent E brief uses a 0.25 m ray grid, sun every third day May-September at 10-minute steps, and 512 sky directions.
- Direction sets: about 200 stratified sun directions for summer; 46 Fibonacci sky directions rotated each year (T11).
- Registry: 11 unknowns (10 plus diffuse share 0.1-0.5, marked `[ph]`); fertility range 0.75-1.25, marked `[ph]` (T30, Agent B).
- Numerical config in the registry: 200 sun directions, 46 sky directions, 3 × 4 cells, 1 m floor grid, torus (Agent B).
- Phase-0 seed test: 10 seeds of the alpha batch; correlation over 261 runs in `out/20261208-202116` (T07, Agent F).
- Grading rule: implausibility I = |m − d| / √(Σσ²); a parameter set is plausible when the second-largest I is at most 3 and no group mean is above 3 (Agent C).
- Morris acceptance test: on a 10-dimensional test function with 4 active factors, the active 4 must rank first (Agent D).
- GP acceptance: held-out 95% intervals must cover at least 90% of points (T34, Agent D).
- Seedling load risk: 10,000 seedlings per acre judged too costly; benchmark planned with 20,000 seedlings in cohorts (§6).
- Light model branch R1: C1 voxel is chosen only if it passes blocker 7 on S1-S4 and is at least 2× faster than C2; otherwise C2 fragment buffer (§3).

## Use in this project

Shows the planned order of work for the beta light model, the biology engine and the parameter-fitting layer, and which design choices (light model, overlap attribution, starting stand, seed boundary) are still open. It is the place to check which tuning inputs (registry, targets, grading thresholds) the fitting pipeline is expected to use.

## Caveats

- This is a plan, not a result. Sizes and wave timings are estimates, and no task is marked done in the file.
- Several referenced inputs were not read here: SPEC_BETA.md, PLAN_V4.md, BLOCKERS_OPUS.md and RESEARCH_APPROX.md. Items cited as "§12" or "PLAN_V4 §5" are only as sound as those documents.
- Where SPEC_BETA §5 and §12 disagree, the plan says §12 governs. The conflicting §5 text is not reproduced here.
- The registry row values (ranges, `[ph]` placeholders, the 11 unknowns) are described, not listed; the actual values live in `tools/tuning/registry.csv`, which was not read for this note.
- The 1 m floor grid, 200 sun directions and 0.25 m ray grid appear in different tasks and the reference brief; the file does not reconcile them explicitly.
- Counts in the Key facts (34 tasks, 4 waves, 11 unknowns) are read from the text or derived by counting; they are not independently checked against the other repo files.
- No data values from the hard-data list are cited, so `data_refs` is empty.

## Related

- [Published stand data (CSV)](../sources/docs-research-published-stand-data-csv.md): the file that T31 says the targets are read from.
- [Stand observations (CSV)](../sources/docs-research-stand-observations-csv.md): observation rows that the reference and calibration targets draw on.
