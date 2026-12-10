---
title: One generated NE stand (step 1 output)
slug: docs-scenes-ne-stand-generator-one-stand-md
source_path: /home/ben/projects/ForestSim/docs/scenes/ne-stand-generator-one-stand.md
group: scenes
kind: scene
status: read
tags: [northeast-us, synthetic-stand, stand-generator, sugar-maple, basal-area, diameter-distribution, fvs-ne, stocking]
data_refs: []
summary: Step 1 output of the Northeast stand generator, a 10-acre block of 1,583 trees at 64.75 ft² per acre built from FVS-NE height and crown equations.
---

# One generated NE stand (step 1 output)

## What it is

A scene note written by the project (ForestSim) that documents one generated mixed hardwood-conifer stand from `tools/ne_stand_generator.py`. It lists the inputs, the rules used, per-acre stand summaries, stems by diameter class, height and crown values by species, a virtual prism check, and open items. It is a model output, not a field-measured stand. The companion tree list is `docs/scenes/ne-stand-generator-one-stand-trees.csv`. The note is step 1 of the plan in `docs/research/ne-stand-generator-plan.md`; no light, growth, or 3 × 3 tile is included.

## Key facts

- Block: 10 acres, 1,583 trees (source header). Per-acre values are block totals divided by 10, so 1,583 / 10 = 158.3 trees per acre, matching the stand summary.
- Generated basal area: 64.75 ft²/ac against a 65 ft²/ac target, a 0.25 ft²/ac (−0.4%) shortfall from whole-tree rounding (Stand summary table).
- Trees per acre (3 in DBH and up): 158.3; quadratic mean DBH 8.66 in (Stand summary table).
- Sawtimber basal area (over 10.5 in): 35.9 ft²/ac, against the guide minimum of 25 ft²/ac (Stand summary table).
- Hardwood B-line at 158 TPA: 62.4 ft²/ac, so the stand sits 2.3 ft²/ac above it. C-line 44.1 and A-line 119.5 ft²/ac at the same density. Lines were read by eye from the silviculture note's Figure 2 (±5–10 ft²/ac, ±50 TPA).
- Species mix by basal-area share: sugar maple 35%, yellow birch 15%, American beech 15%, red maple 10%, eastern hemlock 10%, white ash 5%, eastern white pine 5%, red spruce 5%.
- Largest species by count and basal area: sugar maple, 55.3 trees/ac and 22.65 ft²/ac (By species table).
- Diameter rule (proposed default, not sourced as a target): reverse-J with a factor q = 1.5 per 2-in class, midpoints 4 to 22 in (Rules used, item 1).
- Stems in the 3–5 in class: 53.7 trees/ac, 4.69 ft²/ac. Stems in the 21–23 in class: 1.4 trees/ac, 3.70 ft²/ac (Stems by DBH class table).
- Basal area per class peaks in the 9–11 in class at 8.73 ft²/ac (Stems by DBH class table).
- Prism check, 100 points, BAF 10: basal area 64.90 ft²/ac (sd 27.1, standard error about 2.7); trees 156.1 per acre (sd 103.9); mean counted DBH 12.5 in (Virtual prism check).
- Crown ratio at 8 in: sugar maple 49.8%, eastern hemlock 57.9%, white ash 39.8% (Crown dimensions table, BA 65, Hopkins index 0).
- Crown width at 16 in: sugar maple 27.6 ft, red maple 34.4 ft, hemlock 26.9 ft. Yellow birch shows 53.1 ft, flagged as suspect (Crown dimensions table).
- Height at 10 in DBH (FVS-NE curve values): sugar maple 63.7 ft, hemlock 56.1 ft, red spruce 52.4 ft (Height by class table).
- Target basal area for the block: 65 × 10 = 650 ft² (derived by us from the stated target and acreage).

## Use in this project

Provides a concrete, reproducible synthetic stand (10 acres, 158 trees per acre, 65 ft²/ac) for the Northeast simulator, with stocking checked against the guide's residual range, the B-line, and the sawtimber minimum. It is the first test scene for growth and light work downstream.

## Caveats

- Stand values are generator outputs under stated assumptions. They are not compared against any measured plot in this note, and the height and crown values are "not checked against site data".
- Crown-ratio units (basal area in ft²/ac and DBH in inches) are inferred from the equation text, not stated in the source. Confirm before coding growth.
- Yellow birch crown width at 16 in (53.1 ft) is implausible relative to other species. The Table 4.4.1 text extract had misaligned columns; check equation 37101 against the PDF.
- Red spruce has no forest-grown crown-width row, so those cells are blank.
- Diameter distribution q = 1.5 is a proposed default from a second-pass note, not a sourced target. The guide's sigmoid shape is the alternative.
- Site class is recorded but changes no numbers. Species share one diameter distribution, which is a simplification.
- Stems under 3 in DBH are not generated, so the 158 TPA count excludes seedlings and saplings.
- Stocking lines are approximations read from a figure, and extrapolated past 600 trees/ac.
- Hopkins index is fixed at 0 and the island location is not chosen.
- Sugar maple and hemlock height uses Curtis-Arney, though the note marks them "C / W"; the default is an open item.
- Red spruce uses the spruce/fir height row; hemlock has its own row.

## Related

No linked notes confirmed in this pass.
