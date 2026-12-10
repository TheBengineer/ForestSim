---
title: Forest scene: growth and management
slug: docs-scenes-forest-md
source_path: /home/ben/projects/ForestSim/docs/scenes/forest.md
group: scenes
kind: scene
status: read
tags: [forest, scene-design, growth-model, forest-management, simulation, fire, harvest-planning]
data_refs: []
summary: Design spec for the forest simulation scene (tron/scene_forest.c): a 6-minute run of yearly growth, fire and seeding, then stand-based logging, roads, sawmills and replanting.
---

# Forest scene: growth and management

## What it is

Design and operation note for the `forest` scene in the tron web build (`tron/scene_forest.c`, run with `./tron_web --scene forest`). It is a software document with no author or date in the file. It covers how to build and run the scene, the scene interface, the two simulation phases (growth and management), what is drawn on screen, and known limits. It contains no measured field data and cites no literature.

## Key facts

- Run length is 360 s: growth 0 to 180 s, management 180 to 360 s (`GROW_SECS 180`, `MGMT_SECS 180`). Source: "Timeline" section.
- Simulated time runs at 4 years per second. Derived: each phase covers about 720 years (180 s x 4). Source: opening paragraph.
- The map is a 120 x 80 cell grid. Source: "The landscape" section.
- Six rivers start on high ground and run downhill until they reach water or a lake. Source: "The landscape" section.
- Fertility: cells within two steps of water are fully fertile, falling to about 35 % at 14 steps. Source: "The landscape" section.
- Growth start: a sparse scatter covering about 8 % of fertile cells. Source: "Phase 1: growth" section.
- Seeding: each tree aged 12 years or more has a 12 % chance per year to drop a seed on a random cell within 3 steps. Source: "Phase 1: growth", step 2.
- Lightning fire starts on a random tree about 0.4 % of years. Source: "Phase 1: growth", step 3.
- Fire spread: a burning cell burns out the next year, becomes ash for 30 years, and ignites each neighbouring tree with a 35 % chance. Source: "Phase 1: growth", step 3.
- Old-age death threshold: `60 + 120 * fertility` years. Source: "Phase 1: growth", step 1.
- Management divides the land into 24 stands (Voronoi split around random seed points). Source: "Phase 2: management".
- Three logging crews start at the first sawmill. Source: "Phase 2: management".
- Road cost per step: 1 base, plus 2 for a tree, 6 for rock, and 40 times the height change. Source: "Phase 2: management", Roads bullet.
- A crew fells up to four of the oldest mature trees a year; mature means age 60 or more. A stand is cut out when fewer than three mature trees remain. Source: "Phase 2: management", Felling bullet.
- Up to ten felled cells a year are replanted, at `PLANT_COST` each. Source: "Phase 2: management", Replanting bullet.
- Up to four sawmills; a new sawmill is surveyed when logs pile up past 40. Source: "Phase 2: management", Sawmills bullet.
- Retry intervals: unreachable stand after 40 years, sawmill site after 60 years. Source: "Notes and limits".

## Use in this project

Defines the rules of the forest scene simulation: growth, seeding, fire, stand selection, road building and replanting. It answers how the scene behaves, not what real stands look like. Use it to interpret scene outputs and to locate where a model parameter lives in the code.

## Caveats

- The numbers above are design constants and rules, not measurements. None is calibrated to field data in this document.
- Units are simulation years and cell steps, not hectares or metres. The "about 720 years" per phase is derived from 180 s x 4 years/s.
- Several constants named in the text (`WAGE`, `PRICE`, `ROAD_COST`, `ROAD_PER_YEAR`, `PLANT_COST`, `MILL_RATE`) have no values in this document. Their values sit in `tron/scene_forest.c` and were not read for this note.
- Health is an index scaled by a fertility-based potential, not a biological measurement. The document warns that a value near 100 is not a biological claim.
- Stand boundaries are fixed Voronoi cells that ignore terrain. Logs are pooled rather than routed along roads.
- Stated limits are model simplifications. Age classes in the panel (0-20, 21-40, 41-60, 61-80, 81+) are simulation ages, not measured ages.
- Source was read in full (115 lines). No OCR or scan issues.

## Related

No related notes are linked. The slugs of other KB notes were not verified for this entry. The code it describes is `tron/scene_forest.c`.
