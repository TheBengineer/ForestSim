---
title: Single-stand growth run, step 2 first pass
slug: docs-scenes-ne-stand-simulated-run-md
source_path: /home/ben/projects/ForestSim/docs/scenes/ne-stand-simulated-run.md
group: scenes
kind: scene
status: read
tags: [northeast, stand-growth, simulation, basal-area, site-index, validation]
data_refs: []
summary: First single-stand growth run of the Northeast simulator, 50 years in 10-year cycles with mortality and light off and a placeholder site index of 60 ft, with BA, DBH and height checks.
---

# Single-stand growth run, step 2 first pass

## What it is

A project scene note (status write-up, not a published source) recording the first run of the single-stand simulator `tools/ne_stand_sim.py`. It starts from the step 1 generated stand and projects it 50 years in 10-year cycles, printing a year-by-year table of trees per acre, basal area (total and saw), QMD, the B-line and A-line values, and mean height. It also reports four pass or fail checks taken from the design doc.

## Key facts

- Run length and cycle: 50 years, 10-year cycles (source, top of "Output").
- Trees per acre held at 158.3 for every year, since mortality and ingrowth are off (Output table).
- Year 0 total BA 64.75 ft2/ac, saw BA 35.95, QMD 8.66 in, mean height 50.9 ft (Output table, year 0 row).
- Year 50 total BA 137.38 ft2/ac, saw BA 103.06, QMD 12.61 in, mean height 76.1 ft (Output table, year 50 row).
- Total BA growth over years 0 to 20 is 27.25 ft2/ac, about 1.36 ft2/ac/yr (derived from the year 0 and year 20 rows; the source says "about 1.4").
- B-line 62.4 and A-line 119.5, printed as constants in the table (units not stated in the source; presumably ft2/ac).
- Total BA first exceeds the A-line between year 30 (106.51) and year 40 (121.62) (derived from the table; source says "about year 40").
- Maximum BA minus A-line at year 50 is 17.9 ft2/ac (printed in check d; 137.38 minus 119.5 = 17.88, derived consistent).
- First-cycle DBH growth for trees 5 in and up ranges 0.068 to 0.169 in/yr (check c); the test window is 0.02 to 0.35 in/yr, and 100 percent of trees fall inside it.
- No DBH decreases: 0 of the trees shrank (check b).
- Two white pines out of 1,583 trees are above the curve's age-400 limit at site index 60 (source, "What the run shows").
- 1,583 trees in the run is 158.3 per acre over the 10-acre block (derived from the source's 10-acre block statement).
- RELHT reference is the mean height of the 40 largest trees per acre, which is 400 trees in the block (source, "Modelling choices").
- BAL offset is 0, with a placeholder range of 0 to 2 in (source, "Modelling choices").
- Reference rate cited from the silviculture note, p.10: 1.5 to 2.0 ft2/ac/yr for 60 to 80 ft2 stands (quoted in the source, not checked here).

## Use in this project

This is the first end-to-end check that the single-stand simulator produces plausible basal area, diameter and height growth before mortality, light and harvest are added. It answers whether BA-by-age growth and DBH growth look sane for a 60 ft site index stand, and it flags that mortality (MWT) is needed before any run past about year 30 means anything.

## Caveats

- These are simulator outputs, not field measurements. They are not evidence of model accuracy by themselves.
- Site index 60 ft is a placeholder, so the growth comparison is not a calibrated check.
- Mortality is off, so the A-line failure at year 50 is expected and is not a model defect.
- The 1.5 to 2.0 ft2/ac/yr reference comes from the source's citation of a silviculture note. That note was not opened for this KB entry.
- The source describes the BAL offset and the small-tree handling as placeholders or not implemented (FVS-NE blend for trees under 5 in is missing).
- Yellow birch crown width is flagged in the source as still suspect.
- Constants and their status live in `tools/ne_constants.py`, which was not read for this entry.
- Age-class versus measured-age comparisons are not made in this note.

## Related

Named in the source but not linked here, because the note slugs were not confirmed: `docs/scenes/ne-stand-generator-one-stand.md` (step 1 stand), `docs/plans/ne-stand-simulator-design.md` (design doc with the test list), and `tools/ne_constants.py` (constants and status).
