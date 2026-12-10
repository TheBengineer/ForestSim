---
title: Handoff: island forest project (2026-12-07)
slug: docs-plans-handoff-island-forest-md
source_path: /home/ben/projects/ForestSim/docs/plans/handoff-island-forest.md
group: plans
kind: plan
status: read
tags: [island, forest-simulation, handoff, stand-generator, silviculture, basal-area, geology]
data_refs: []
summary: Restart handoff for the island forest project (saved 2026-12-07): repo layout, decided design values, nine open questions, verified work, and research facts.
---

# Handoff: island forest project (2026-12-07)

## What it is

A working handoff note written 2026-12-07 so a new session can restart the island forest project. It records where the code and docs live across three repos and several branches, the design decisions already made, open questions the user must answer, what was built and verified, and research facts with caveats. The note says to check git before trusting branch heads. It is a plan and status document, not a source of measured data.

## Key facts

- Island size: about 160 x 100 km, 16,000 km², "about two-thirds of Vermont" (stated in source, Decided).
- Stands: about 100,000, averaging about 15 ha (range 5 to 30 ha). Individual trees are not stored (Decided).
- Raster cell size for terrain, water, geology and soil: 100 m. Stands are vector polygons (Decided).
- Slowest clock setting: 1 simulated year per 4 seconds (Decided).
- Season length at that clock setting: 1 s per season (derived: 4 s per year divided by 4 seasons). Design wanted at least 2 to 3 s (Open question 1).
- Performance estimate: about 12.5 M operations per second at the slow setting for 100,000 stands. Estimate only, not measured (Decided).
- Hillshade light: northwest at 315°, sun height 45° (Decided).
- Silviculture NRS-132 B-line (fully stocked): about 65 ft²/ac at low density, falling to about 55 ft²/ac at 600 trees/ac. Read by eye from Figure 2, §3.1, ±50 trees/ac (Research facts).
- NRS-132 C-line (minimum residual): about 50 ft²/ac at very low density, falling to about 35 ft²/ac at 400 trees/ac. Read by eye (Research facts).
- NRS-132 size-class cut-offs conflict: Table 5 uses 4.5 to 10.5 in and above 10.5 in; the p.8 example uses 5 to 10, 11 to 17 and 18 in or more (Research facts).
- Bartlett example (p.8): 17 / 34 / 14 ft² for poletimber / small sawtimber / large sawtimber (Research facts).
- Light extinction coefficient k for deciduous leaf-on canopy: 0.53 to 0.67 (Vose et al. 1995). Generator uses 0.55 (Research facts).
- 10-acre test block from the stand generator: 64.75 ft²/ac against a 65 ft²/ac target, about 158 trees/ac (Done and verified).
- Viewer sample (pasture start): about 420 trees/ac by year 100. Not checked in a browser (Research facts).
- Forest scene growth-phase screenshot: about 55% canopy (Done and verified).
- Repo commit IDs cited: ForestSim `main` at `a0393e1`; stand generator commit `99ed5c2`; merge `23b06fc`; earlier fixes `e4cb732` and `fae435b` (Done and verified).

## Use in this project

Serves as the restart checklist for the island forest work. It fixes which design values are decided (size, stand count, cell size, clock, hillshade) and which questions still block stage 0 (language, season clock, diameter distribution rule, generator units).

## Caveats

- Several numbers are read by eye from a scanned or PDF figure (NRS-132 stocking lines) and carry about ±50 trees/ac uncertainty.
- Crown ratio units are not stated in the source. The generator assumed ft²/ac and inches; the user has not confirmed this (Open question 5).
- The performance figure is an estimate, not a measurement.
- No published light extinction coefficient exists for hemlock or spruce; the evergreen layer uses a placeholder.
- Vermont marble band width is not confirmed by any readable source. Most USGS, Vermont Geological Survey and Maine pages returned 403.
- The third engine change was cut off in a report and needs its full text from the viewer session before work starts.
- The handoff references branch states as of 2026-12-07. Check git before relying on them.

## Related

- [Ne session handoff](../sources/docs-research-ne-session-handoff-md.md)
