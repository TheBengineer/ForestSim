---
title: Plan v3 - light-first stand simulator built to be fitted (rev 2)
slug: tools-tuning-plan-v3-md
source_path: /home/ben/projects/ForestSim/tools/tuning/PLAN_V3.md
group: tuning-doc
kind: plan
status: read
tags: [new-england, stand-simulator, light-model, calibration, history-matching, optimiser, parameter-registry, forest-growth]
data_refs: [tools/tuning/registry.csv, docs/research/ne-site-index-curves.csv, docs/research/nrs132-appendix-tables.csv, docs/research/fia-species-dbh-northeast.csv, docs/research/stand-observations.csv]
summary: Phased plan (rev 2) for a Rust light-first New England stand simulator fitted by an optimiser to ten capped unknowns, with mechanistic, stand and held-out gates.
---

# Plan v3 - light-first stand simulator built to be fitted (rev 2)

## What it is
Project planning document in `tools/tuning/PLAN_V3.md`, revision 2, written after an Opus review of revision 1 (changes marked [R2]). It sets out a simulator that grows New England stands from seedling to old growth, driven by absolute light, with a small set of fitted unknowns. It covers architecture (light, carbon, allocation, site, stand dynamics, output, interface, registry), the ten fitted unknowns with ranges, the fixed sourced parameters, calibration and validation data roles, the optimiser harness, and eight phases (0 to 7) with gates. It contains no measured results of its own.

## Key facts
- Unknowns are capped at ten, and the table lists exactly ten (Unknowns section, lines 49-61; cap stated line 15-16).
- Site fertility multiplier on photosynthetic capacity: 0.5-1.2 (line 52; source of range NRS-132 site classes).
- Stem allocation fraction: 0.2-0.45 (line 53; Litton et al. 2007).
- Fine-root:leaf mass ratio 0.5-1.5 (line 54); fine-root turnover 0.5-1.5 per year (line 55; Gill & Jackson 2000).
- Reserve before death: 1-5 years of maintenance (line 56; Richardson et al. 2013).
- Effective seed input (seed rain x seedling survival, combined): 10^3-10^5 per acre per year, log scale (line 59; Ribbens et al. 1994).
- Background mortality: 0.3-1.5 % per year (line 60; Runkle 1982; Lorimer & Frelich 1989).
- Extinction or clumping multiplier on crown transmission: 0.7-1.3 (line 61).
- Runtime budget: 3,000 runs x 4 stands x 230 years on 16 cores in a day, stated as about 0.5 s per stand-year (lines 100-101). Derived check: 3,000 x 4 x 230 = 2.76 million stand-years; divided by 16 cores and 86,400 s gives about 0.50 s per stand-year. Derived by us, consistent with the plan.
- Stand gates (phase 3): leaf area index 4-7; Reineke slope -1.6 +/- 0.2; stand GPP about 1200-1500 g C/m2/yr (Harvard Forest eddy flux); NPP about 10-13 t/ha/yr (Whittaker 1974) (lines 90-91).
- Mechanistic light gates: energy conservation within 1 %; results change under 2 % on grid halving or 3x3 tiling; floor light 1-5 % under closed sugar maple; compensation light for sugar maple seedlings about 1-2 %; single-crown transmission per Canham et al. 1994 (lines 85-89).
- Plausibility: a parameter set is plausible if its second-largest implausibility is 3 or less (line 95).
- Optimiser stages: Stage A Morris screening with about 20 trajectories; Stage B maximin Latin hypercube of 150-300 runs with a Gaussian-process emulator; Stage C minimisation then checks across 10 seeds at SI 50, 60 and 70 (lines 102-104).
- Phase 0 cheap tests: seed variance across 10 seeds; target correlation across the 261 existing runs (stated count, not checked here); timing of the existing ray tracer on 10,000 crowns (lines 110-111, 130-133).
- Calibration data: NE-578 / SIMTIM basal areas; NRS-132 Table 17 quadratic mean diameter; a professor's seedling description; Holleran's statements; FIA state medians by class (lines 79-81).
- Held-out validation (never fitted): Bartlett or Hubbard Brook remeasured plots, Harvard Forest old-field chronosequences, FIA remeasured growth and mortality; FIA is held out now as a first check (lines 82-84).
- Fixed sourced values include quantum yield 0.04-0.06, construction cost 1.2-1.5 g glucose per g (Poorter), and sapwood respiration Q10 = 2 (Ryan 1991) (lines 67-69).
- Parameters dropped from the current `params.rs` are listed at lines 73-76 (for example vigor, disease, light death, self-thinning, SDI onset, age tolerance).
- Phases: 0 clean-up and literature; 1 light module; 2 carbon and allocation for one tree; 3 stand dynamics and site; 4 interface and registry; 5 optimiser harness; 6 fit and validate; 7 browser and GPU (lines 108-127).

## Use in this project
Defines the target model, the ten fitted unknowns and their allowed ranges, which data may calibrate the model and which must stay held out, and the phase gates for the tuning work. It answers which parameters are free, what range each may take, and what must pass before fitting starts.

## Caveats
- A plan, not a result. Gate values and ranges are targets chosen by the authors; none of them is measured here.
- Citations (Litton 2007, Ribbens 1994, Canham 1994, and others) are as written in the plan. They are not verified against the registry or the papers in this session.
- The 261 existing runs, the 0.5 s budget arithmetic, and the NRS-132 and eddy-flux bands are taken from the text. Only the 0.5 s check was recomputed (derived by us).
- Data_refs point to files named or implied by the plan, not to specific row ids; the plan itself does not cite hard-data ids.
- Mentions of `params.rs`, BRIEF.md and the Bartlett and Hubbard Brook datasets were not checked against those files.
- Held-out sources are listed as "to be sourced"; Bartlett data present in the repo has not been assigned to the held-out role by this document.
- Not read: no other source file was consulted for this note.

## Related
None confirmed. No other note slugs were verified, so no links are given.
