---
title: PLAN_V4 light-first stand simulator plan (revision 4)
slug: tools-tuning-plan-v4-md
source_path: /home/ben/projects/ForestSim/tools/tuning/PLAN_V4.md
group: tuning-doc
kind: plan
status: read
tags: [stand-simulator, light-model, optimiser, calibration, northern-hardwood, new-england, sugar-maple, hemlock]
data_refs: [docs/research/nrs132-appendix-tables.csv, tools/tuning/registry.csv]
summary: Revision 4 project plan for a light-first, optimiser-fitted northern hardwood stand simulator, with its unknowns, gates, budget and phases.
---

# PLAN_V4 light-first stand simulator plan (revision 4)

## What it is
Internal project plan (revision 4, undated in the file) for a living-tree stand-growth simulator built to be fitted by an optimiser. It covers domain scope (upland northern and transition hardwood on loam, southern and central New England), data roles, validation levels, the ten fitted unknowns and sourced fixed values, the Rust light, carbon, allocation, mortality and stand-dynamics architecture, the evaluation gates, the Python optimiser harness, and the phase plan. It consolidates revisions 2 and 3 plus external and internal reviews. Markers used in the file: (decided), [R4], [open].

## Key facts
- Fitted unknowns: at most ten, with the diffuse share added as an eleventh tuned variable (range 0.1 to 0.5, marked [ph]); the file says this exceeds the cap and is reported as such. (§5, note R7)
- Table of ten fitted unknowns ranges: fertility multiplier 0.5 to 1.2; stem allocation 0.2 to 0.45; fine-root:leaf 0.5 to 1.5; fine-root turnover 0.5 to 1.5 per yr; reserve 1 to 5 years of maintenance; shade H:D plasticity 0 to 1; crown lateral plasticity 0 to 1; effective seed input 10^3 to 10^5 per acre per yr (log scale); background mortality 0.3 to 1.5 %/yr; crown transmission multiplier 0.7 to 1.3. (§5 table)
- Sourced fixed values include quantum yield 0.04 to 0.06 and construction cost 1.2 to 1.5 g glucose per g; latitude 44 degrees N. (§5)
- Sun passes: spring leaf-off pass at solar noon (12:00 local solar time), default mid-April; leaf-on production uses two passes from SE and SW at ±45° from south, each at solar-noon altitude, half weight each. (§6.1)
- Hemlock test crown geometry: base 6 m, apex 20 m, base radius 3.5 m. (§6.1)
- Full reference sweep: direction count set by convergence, estimated at about 100 to 300 directions per year (estimate, to be tested; the earlier 24 to 48 figure is withdrawn). (§6.1, [R6])
- Production cost: 3 sun directions per year (2 leaf-on, 1 spring) plus diffuse directions. (§6.1, Cost)
- Ray step for clump experiments: 0.2 m numerical marching; the engine must use analytic intersection. (§6.1)
- Stand gates (Level 3): leaf area index 4 to 7; stand GPP about 1200 to 1500 g C per m² per yr (Harvard Forest eddy flux); NPP about 10 to 13 t per ha per yr (Whittaker 1974). (§8)
- Plausibility: second-largest implausibility of 3 or less defines a plausible set. (§8)
- Optimiser budget, stated in the plan: a wave of 300 design points × 4 to 5 seeds = 1,200 to 1,500 four-stand runs, i.e. 4,800 to 7,500 stand-runs of 230 years, about 1.1 to 1.7 million stand-years per wave (derived by us from the plan's own counts; the file's arithmetic is consistent). Total 3 to 5 million stand-years. (§9)
- Stated runtime at 0.5 s per stand-year: "about 1.5 to 3 days on 16 cores" (§9). Our check: 3 to 5 million × 0.5 s ÷ 16 cores gives about 1.1 to 1.8 days (derived; the file's figure does not reproduce). At 2 s the file says 6 to 12 days.
- Phase 0 cheap tests: seed variance across 10 seeds; target correlation across 261 existing runs; timing of the existing ray tracer on 10,000 crowns. (§10, phase 0)
- Red-team scenarios: 11 listed before any calibrated run, plus the water-contrast scenario that was removed. (§8)
- Open item 14 and 13 relevant to data: spring pass date (default mid-April); stem-map test data for the approximation test. (§13)

## Use in this project
Defines the model's parameter list, fitting range and validation gates, so any tuning run or data source can be checked against the plan's stated ranges and rules. It is the reference for which numbers are fitted, which are sourced (GTR-NRS-132 site index, Litton et al. 2007, Canham et al. 1994 and others) and which are development benchmarks rather than pass criteria.

## Caveats
- Plan document, not measured data. Its values are design ranges and targets, and it states its own limitations and open items.
- Revision 4 contains an internal inconsistency: the file says ten fitted unknowns, then lists eleven with the diffuse share. The count is reported as over cap.
- The runtime figure (1.5 to 3 days on 16 cores at 0.5 s per stand-year) does not match the plan's own totals under our check (derived; see Key facts).
- GTR-NRS-132 Table 17: the file marks as unverified whether it is measured or SIMTIM output. Until verified, it is not safe to treat as measured.
- Several items are [open] or [ph] (placeholder): starting stand, climate normal versus weather sequence, diffuse sky direction count, root uptake saturating form, crown lateral growth rule, and drainage multiplier sources.
- Canham et al. 1994 is both a parameter source and a candidate check for crown transmission; the plan forbids using it as the test.
- Revision history: earlier files PLAN_V3.md (rev 2) and PLAN_V3_R3.md (rev 3) are referenced but not read for this note. BRIEF.md and DRAINAGE_DRAFT.md are cited by name only.
- The data_refs list is the best match only. This plan contains no measured stand data of its own; the NRS-132 and registry links reflect the sources the plan names.

## Related
No linked notes (slugs not confirmed). Plain-text references in the source: PLAN_V3.md, PLAN_V3_R3.md, DRAINAGE_DRAFT.md, BRIEF.md, params.rs, GTR-NRS-132 (Leak, Yamasaki and Holleran 2014).
