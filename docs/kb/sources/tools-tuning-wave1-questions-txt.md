---
title: Wave 1 build questions log
slug: tools-tuning-wave1-questions-txt
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE1_QUESTIONS.txt
group: tuning-doc
kind: notes
status: read
tags: [wave1, simulator-tuning, registry, grading, light-model, doe, open-questions]
data_refs: [tools/tuning/registry.csv, docs/research/published-stand-data.csv, docs/research/nrs132-appendix-tables.csv]
summary: Log of 42 open decisions and judgment calls made by the wave 1 build agents for the ForestSim tuning registry, grading, contracts, DOE, reference tracer, and phase 0 probes.
---

# Wave 1 build questions log

## What it is

A 42-line working log written by the wave 1 build agents (tags `[wave1/registry]`, `[wave1/grading]`, `[wave1/contracts]`, `[wave1/doe]`, `[wave1/reference]`, `[wave1/phase0]`) while building the ForestSim tuning tools. It records where a build agent could not find a source, read the spec differently from the plan, or chose a value the spec did not fix. It is an internal engineering log, not a citable publication, and it has no author beyond the agent tags and no date beyond the branch names. Each line is a question or a decision that the project owner still has to confirm.

## Key facts

- Fertility range is 0.75 to 1.25 in the spec (SPEC s12 item 5), against 0.5 to 1.2 in PLAN_V4 s5. The spec value was used (lines 2).
- Eight registry parameters have no numeric value in the plan or spec: `amax_ref`, `dark_resp_ref`, `leaf_on_doy`, `crown_transmission_canham`, `wood_density`, `lma`, `leaf_lifespan`, `crown_allometry`. They are listed as pending rows (line 3).
- `c_br` has no value, only a `[ph]` marker in SPEC s12 item 3 (line 4).
- Seed input for stand density is stored in SI as stems per m² per year. The source range is 1e3 to 1e5 stems per acre, and the stored value is the geometric midpoint, 1e4 per acre (line 6).
- Derived: 1e4 stems per acre ÷ 4046.8564 m² per acre ≈ 2.47 stems per m² per year (derived by this note from the conversion in line 6).
- Placeholder check bounds (not sourced): phi 0 to 1, e_min 0 to 1 m/yr, theta_max 0 to 45 degrees. The spec values are 0.3, 0.1 m/yr, and 10 degrees (line 8).
- E1 grading band is widened to 5,000 to 15,000 trees per acre, with sigma_obs = 5,000. This is a chosen default, not a sourced value (line 12).
- Sawtimber (SAW) is basal area of trees with DBH at least 11 in (27.94 cm), following `published-stand-data.csv`. The alpha simulator uses 10.5 in (lines 19).
- Default block side is 60 m, matching the SPEC s11 synthetic scene. The spec gives no default (line 22).
- Reference tracer scale for S3: about 2,000 crowns on a 60 m plot, median crown radius 0.8 m, base height 0.3 to 1.5 m, and about 24,000 crown cells per direction (line 34).
- Direction count for S3 is about 4,500 sun directions plus 512 sky directions, at about 0.6 s per direction. The log estimates roughly 45 minutes total (line 34). Derived: 5,012 directions × 0.6 s ≈ 50 minutes, so the log's estimate is slightly low.
- Sun directions are every third day from May to September (day of year 121 to 271), at 10-minute steps, above the horizon only, weighted by sin(altitude) × dt in hours (line 35).
- Per-cell extinction is k = 0.5 per metre, uniform across scenes, as in `raycount.py` (line 36).
- Crown shell layout is 3 equal-volume shells by 4 equal-height slices for deciduous crowns, and 1 by 4 for cones (line 37).
- Seedling probe: raising seed rain to 1,100 per acre per year reaches about 10,000 trees by year 11. Timing is about 1 s per simulated year at 10,000 crowns. Repeat runs varied about 40 percent (line 40).
- Effective target count disagrees by method: Li-Ji gives 11, Nyholt gives 29, and participation ratio gives 4. All three are reported and none is chosen (line 41).
- GP emulator held-out coverage fell to 0.71 to 0.75 when the nugget was fitted freely. An optional nugget floor was added to fix this (line 28).
- History matching keeps about 30 percent of the pool when K = 2 with the second-largest rule, so the largest-implausibility rule is used for K < 3 (line 29).
- Light tracer matches the float64 evaluation of the raycount formula to 3e-11. The stored `matrices.npz` is float32 with errors up to 1e-2, so the 1e-6 acceptance check cannot pass against it (line 31).

## Use in this project

This log answers "which numbers and conventions are still guesses?" before fitting or grading. It is most useful when deciding which registry rows need source pages, which grading sigmas and SAW thresholds to confirm, and which tracer and phase 0 choices to revisit.

## Caveats

- This is a decision log, not a data source. Most lines are unresolved questions, and the file is not evidence for any simulator value.
- Several items are explicitly placeholders (`[ph]` in the spec, sigma conventions, check bounds, E1 band). Do not treat them as measured.
- Lines refer to `BUILD_PLAN.md` and `SPEC_BETA.md`, which the log says are untracked in the main checkout and not on branch `beta`. Those files were not opened for this note, so the spec citations here are as quoted by the log and were not checked.
- Numbers in the Key facts are copied from the log. Items marked derived were calculated in this note.
- The log uses both imperial and SI units (acres, stems per m², inches, cm). Check units on each use.

## Related

No related notes are linked. The files discussed are `tools/tuning/registry.csv`, `docs/research/published-stand-data.csv`, and `docs/research/nrs132-appendix-tables.csv`.
