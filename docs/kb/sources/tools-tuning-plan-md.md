---
title: Tuning plan: design of experiments for the engine's placeholders
slug: tools-tuning-plan-md
source_path: /home/ben/projects/ForestSim/tools/tuning/PLAN.md
group: tuning-doc
kind: plan
status: read
tags: [sugar-maple, seedling, parameter-tuning, design-of-experiments, ne-engine, stand-density, basal-area, fia]
data_refs: []
summary: Plan and results log for tuning the ne-engine placeholder parameters against seedling, expert, NRS-132, NE-578 and FIA targets, with the blocking structural failures.
---

# Tuning plan: design of experiments for the engine's placeholders

## What it is

Internal project plan in `tools/tuning/PLAN.md` for setting the ne-engine placeholder parameters, with a
design of experiments (Latin hypercube, then refinement), a 42-band target set, a loss function, and
logged results from two tuning runs (run IDs 20261208-201640 and 20261208-202116). It is an engineering
document, not a published source. It covers the design, the targets, the outputs used for grading, the
results, known limits, and open review questions. The targets are drawn from existing tables (NRS-132 Table 17,
NE-578 / SIMTIM stands, FIA state medians, a professor's seedling description, Holleran's expert statements), not from new data.

## Key facts

- 35 scalar placeholders plus the sugar maple shade exponent are in `tools/ne-engine/src/params.rs` (stated in the plan, Adjustability section). The design uses 32 free parameters (Design, Open questions). The plan does not explain the gap.
- Sourced values fixed out of the design unless `--include-sourced`: height multiplier 0.8, growth floor 0.5, diameter factor 0.7 (Adjustability section).
- Target bands: 42 total (Targets section). Split: seedling 7, expert 2, model 13, fia 20 (counts stated; the total of 42 is also stated, consistent with the split).
- Model targets: QMD at ages 49, 67, 87, 114, 157 (NRS-132 Table 17, ±10%); BA at ages 30, 49, 67, 87, 114, 157, 196, 230 (NE-578 / SIMTIM, ±15%) (Targets section).
- FIA targets: ages 40, 60, 85, 125 (class midpoints); TPA (5 in and up), BA, QMD, mean height (5 in and up), sawtimber BA. Band runs from lowest to highest state median (Targets section).
- Seedling targets: open height year 2 0.33–0.5 ft; open height year 10 13–17 ft; shade height year 10 6–8 ft; open DBH year 10 1.8–2.4 in; shade DBH year 10 0.4–0.7 in; peak open height growth 1–2 ft/yr; mean open growth years 3–12 1–2 ft/yr (Targets section).
- Expert targets: TPA at age 10 of 8,000–12,000; QMD at age 20 of 3–5 in (Targets section).
- Design size: stage 1 is a 200-run Latin hypercube over 32 factors (log-scaled where range spans 20× or more); stage 2 is 60 runs within ±25% of each range around the best stage-1 set. The whole design took 38 s (Design section).
- Run 20261208-201640 (261 runs, before review changes): default loss 0.324 with 12 of 42 targets in band; best run 221 loss 0.055 with 10 of 42 in band (First results section).
- Run 20261208-201640 best run 221: QMD at age 157 about 3.9 in against a target of 12.6–15.4 in (First results section).
- Run 20261208-202116 (after review changes): no feasible run. Default largest score 10.2, sum 74. Best run 204 largest score 3.8, sum 38, 10 of 37 in band (Result after review section).
- Stand BA at 30 years about 170 ft²/ac in the tuning output, against 77–105 ft²/ac for NE-578 (Result after review section).
- 5-inch QMD at 49 years 9.8 in in the tuning output, against 5.4–6.6 in for NRS-132 (Result after review section).
- Best run 204 TPA at 10 years is 430, against 8,000–12,000 expert band (Result after review section).
- Shade diameter at year 10 is about 0.8 in against 0.5 in, about 0.3 in too large (Known limits section; the 0.3 in gap is derived as 0.8 − 0.5).
- Loss is the mean over four groups of the mean squared relative miss per group, with each group weighted equally (Loss section; the 20 FIA bands are counted as one group, not 20 terms).

## Use in this project

Answers how the placeholder parameters should be set, and why the current structural model cannot match the published stand data (basal area and QMD at older ages) regardless of parameter choice. It also records which targets block a feasible fit. Use it with the parameter registry (`tools/tuning/registry.csv`) and the NRS-132 and NE-578 tables when deciding which targets to keep.

## Caveats

- Plan and log, not measured data. Run-result numbers are as written in the plan; they were not re-checked against the run output files in this pass.
- Run IDs contain a date stamp (2026-12-08 implied); the plan itself does not state the date.
- Stand targets assume the pasture start is comparable to an unthinned even-aged stand. FIA plots include past harvests and mixed species. NE-578 rows are SIMTIM output for sugar-maple-dominated stands, so they are model output, not field measurements.
- The 35 vs 32 parameter count is not reconciled in the plan.
- FIA class midpoints and state medians are approximations. The 2-in and 4-in expert and FIA bands use min-max ranges, not percentiles (stated as unresolved).
- Species composition is not graded; the pasture seeds every species in proportion to seed shares.
- Open items per the plan: seedlings still carry seedling DBH in growth; no density limit on diameter growth; the objective may be wrong given the trade-off between small-tree and large-tree targets.
- The probe is a single seedling, not a stand. Charts are SVG and were not checked in a browser.
- Stand-observations IDs for the NE-578 and NRS-132 rows are not named in the plan, so data_refs point to table files rather than specific row IDs.

## Related

- Related notes are not linked: the other KB note slugs were not verified during this pass.
- Parameter source registry: `tools/tuning/registry.csv` (no note slug yet).
