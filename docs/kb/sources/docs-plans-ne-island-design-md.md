---
title: Island design (draft, revision 2)
slug: docs-plans-ne-island-design-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-island-design.md
group: plans
kind: design
status: read
tags: [island-simulation, stand-model, new-england, tiled-map-rendering, seasons, web-app, performance-budget]
data_refs: []
summary: Draft design for a browser-based New England island simulation of about 160 x 100 km with 100,000 stands, tiled rendering, a seasonal clock and generated trees.
---

# Island design (draft, revision 2)

## What it is

Internal design draft for a standalone web app that simulates and renders a forest island about one New England state in size. It is undated in the file, marked "design only, no code", and says it supersedes `ne-island-forest.md` where they differ. Revision 2 corrects revision 1 on stand counts, the seasons clock and seasonal claims. It covers platform, scale, three levels of detail, rendering, the clock, the tiled map engine, stand state, and a performance budget.

## Key facts

- Island extent 160 x 100 km = 16,000 km² = 1.6 million ha (derived from the stated dimensions; section "Decided: the larger island").
- Doc compares the island to Vermont (24,900 km²) and New Hampshire (23,200 km²) as "two-thirds of" each (stated in doc, not checked here; section "Decided: the larger island").
- Management stands 5–30 ha, averaging about 15 ha, giving about 100,000 stands (stated); 1.6 M ha / 15 ha ≈ 107,000 (derived, consistent).
- Operations: about 500 per stand per year, so about 50 M operations per year for 100,000 stands (derived: 100,000 × 500).
- At 1 year per 4 s this is about 12.5 M operations per second (derived: 50 M / 4 s); faster growth uses a decade step so cost stays near 5 M operations per simulated year (stated).
- Seasons clock: slowest setting 1 year per 4 s, so one season ≈ 1 s (derived: 4 s / 4 seasons); alternative 1 year per 8 s gives 2 s seasons (stated).
- Revision-1 fast growth rate was 4 years per second, about two frames per season at 30 fps (stated, section "Seasons: one clock").
- Fit check: a 15–20 year selection cycle at 1 year per 4 s takes 60–80 s (derived), fitting a 360 s scene several times (stated).
- Small-island option: about 40 x 25 km (100,000 ha) on a 25 m raster with about 3000 stands averaging 33 ha, about 500 cells each (stated; 100,000 ha / 3000 ≈ 33 ha is derived and consistent).
- Simulation raster for full island: about 1600 x 1000 cells = 1.6 M cells at 100 m (stated; derived 1600 × 1000 = 1.6 M); per-cell layers about 26 MB as Float32 (stated; derived 1.6 M × 4 bytes × 4 layers ≈ 26 MB).
- At 100 m a cell is 1 ha; one overview pixel is about 80 m at full-island zoom (stated).
- Per-stand state: about 6 species × 10 diameter classes; 4000 stands ≈ 2 M operations per year (stated).
- Stand table upload about 40 KB for 4000 stands (stated).
- Tile size 512 x 512 px; per-frame dirty-tile budget about 2 to 4 tiles (stated).
- Hillshade lit from 315° (northwest) at 45° sun height (stated).
- Island-wide tree count around 10^8, not stored (stated, order-of-magnitude only).
- Performance target 60 fps on a current flagship phone and laptop; all cost figures are estimates to check at stage 0 (stated).

## Use in this project

Frames the scale and cost question for the island build: stand count (100,000 vs a smaller proof set), operations per second for the worker, and the 1 year per 4 s slowest clock that sets how long a season lasts. It also defines the stand histogram as the single source of truth that the tree view and canopy texture are drawn from.

## Caveats

- Design draft, not built or measured. Per-operation costs (500 ops per stand per year) and frame-rate targets are explicitly estimates.
- Season appearance claims (green-up order, autumn colours, tamarack turning gold, frozen lakes white) are marked by the doc itself as unverified against sources.
- Vermont marble width and the Monkton and Danby ages are marked unverified in the doc (see its referenced research note, not read here).
- Revision 1 numbers (2000–4000 stands of 2–20 ha) are superseded; the doc notes they implied 400–800 ha stands on this area.
- Open decisions remain: seasons clock (1 s seasons vs 8 s slowest setting), language (TypeScript or C to WebAssembly), marking display, first-build stand count, and island area.
- "Species list and growth model" is listed as not decided, pending silviculture research review.
- The referenced `ne-island-forest.md` (superseded revision) was not read for this note.
- Source file is plain markdown and was fully readable.

## Related

- Companion files named in the doc but not linked here (slug not confirmed): `ne-island-forest.md`, and a research note on the Vermont marble and Monkton/Danby ages.
