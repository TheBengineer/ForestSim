---
title: Light-first stand simulator plan, revision 3
slug: tools-tuning-plan-v3-r3-md
source_path: /home/ben/projects/ForestSim/tools/tuning/PLAN_V3_R3.md
group: tuning-doc
kind: plan
status: read
tags: [northern-hardwood, new-england, light-model, calibration, optimiser, sugar-maple, simulator-design]
data_refs: [docs/research/nrs132-appendix-tables.csv, docs/research/fia-species-dbh-northeast.csv, docs/research/bartlett-compartment-stand-metrics.csv]
summary: Revision 3 design plan for a light-driven New England hardwood stand simulator, covering modelling rules, ten fitted unknowns, data roles, validation gates and build phases.
---

# Light-first stand simulator plan, revision 3

## What it is

Project design plan (no author or date line in the file) for a living-tree stand-growth simulator written in Rust, to be fitted by a Python optimiser that drives the binary. It is revision 3 of the plan, folding in an internal Opus review and external reviews from gpt, gemini and Grok; changes are marked [R3] and user decisions are marked (decided). It covers scope (upland northern and transition hardwood stands on loam in southern and central New England), the six configuration categories, the ten fitted unknowns, sourced fixed parameters, the light, carbon, allocation, mortality and dynamics modules, evaluation gates, the optimiser harness, eight build phases, and open questions. It contains design rules and targets, not measured data.

## Key facts

- Domain v1: upland northern hardwood and transition hardwood, southern and central New England, loam; water treated as non-limiting at steady state (Scope and goal, Principles).
- Fitted unknowns capped at about ten; the table lists 10 rows (Unknowns section, line 42 onward).
- Site fertility multiplier on photosynthetic capacity 0.5 to 1.2; stem allocation fraction 0.2 to 0.45; fine-root:leaf mass ratio 0.5 to 1.5 (Unknowns table).
- Fine-root turnover 0.5 to 1.5 per year; reserve before death 1 to 5 years of maintenance (Unknowns table).
- Effective seed input 10^3 to 10^5 per acre per year on a log scale; background mortality 0.3 to 1.5 percent per year (Unknowns table).
- Extinction or clumping multiplier on crown transmission 0.7 to 1.3; shade height:diameter and crown lateral plasticity both 0 to 1 (Unknowns table).
- Reviewers estimate 12 to 25 unknowns if every species were free, so species differences use a shared-plus-delta hierarchy (Per-species hierarchy).
- v1 species list has 8 species: sugar maple, American beech, yellow birch, red maple, white ash, red oak, eastern hemlock, white pine (Per-species hierarchy; count derived).
- Sourced fixed values include quantum yield 0.04 to 0.06 and construction cost 1.2 to 1.5 g glucose per g; sapwood respiration uses Q10 = 2 (Ryan 1991) (Sourced section).
- Sun approximation (decided): two passes from SE and SW at ±45 degrees from south, each at solar-noon altitude with half the day's weight; single solar-noon pass is the fallback (Decisions made).
- Spring leaf-off pass uses solar noon (12:00 local solar time) on one representative date, default mid-April (Architecture item 1, R3 note).
- Overcast diffuse from 16 to 46 sky directions, chosen by a convergence test (Architecture item 1).
- Stand gates: leaf area index 4 to 7; stand GPP about 1200 to 1500 g C per m² per year (Harvard Forest eddy flux); NPP about 10 to 13 t per ha per year (Whittaker 1974) (Stand gates).
- Mechanistic gates: energy conservation within 1 percent; stability under grid halving and 3×3 tiling within 2 percent; floor light 1 to 5 percent under closed sugar maple; sugar maple compensation light about 1 to 2 percent (Evaluation).
- Optimiser budget: 300 design points × 3 to 5 seeds × about 4 stands gives 3,600 to 6,000 stand-runs per wave (derived); target 0.5 s per stand-year, re-scope above 2 s (Budget).
- Plausibility cut-off: a parameter set is plausible if its second-largest implausibility is 3 or less (Plausibility).
- Phase 0 cheap tests use 10 seeds for seed variance, the 261 existing runs for target correlation, and 10,000 crowns for ray-tracer timing (Phases and gates, phase 0).

## Use in this project

Defines how the simulator will be built, how its light and growth mechanisms will be verified before fitting, and which data sources may constrain parameters, serve as calibration targets, or be held back for locked validation. It answers the questions of which unknowns are fitted, what ranges they take, and what gates must pass before stand-level calibration.

## Caveats

- This is a design document. Its numbers are ranges, targets and gates, not measurements from the research CSVs; the data_refs above link by topic (site index tables, FIA medians, Bartlett inventory), not by any value quoted in the plan.
- Locked validation datasets are listed as "to be sourced" (Hubbard Brook, Bartlett, Harvard Forest, FIA remeasurements); none is confirmed as available here.
- Literature citations (Canham et al. 1994, Litton et al. 2007, Gill and Jackson 2000, Richardson et al. 2013, Purves et al. 2007, Pacala et al. 1994 and 1996, Kobe et al. 1995, Whittaker 1974, and others) are cited by name only; the plan does not give tables or pages for most of them and they were not verified in this note.
- The NRS-132 reference (Leak, Yamasaki and Holleran 2014) is stated to be checked by web search, not from the document itself.
- Internal tension to resolve: the decided sun approximation (two SE and SW passes at solar-noon altitude) sits alongside a decided "full sun sweep, not a fixed 60 degree sun" and an architecture item describing a sun sweep with jitter; the sweep wording and the two-pass approximation need reconciling.
- The drainage multiplier values depend on DRAINAGE_DRAFT.md, which was not read for this note; open question 4 says its source chapters are still to be read.
- Several sections point to a previous revision (PLAN_V3.md) and to BRIEF.md and params.rs, which were not read here.
- Expert and relayed inputs (professor's seedling description, Holleran statements) are weak sources by the plan's own grading.

## Related

- [Bartlett compartment stand metrics](../sources/docs-research-bartlett-compartment-stand-metrics-csv.md)
- [FIA species DBH, Northeast](../sources/docs-research-fia-species-dbh-northeast-csv.md)
