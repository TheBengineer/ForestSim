---
title: Plan for northeastern island forest simulation (revision 2)
slug: docs-plans-ne-island-forest-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-island-forest.md
group: plans
kind: plan
status: read
tags: [northern-hardwood, simulation, plan, geology, silviculture, NRS-132, roads, seasons]
data_refs: []
summary: Staged plan (revision 2, draft, not started) for a fictitious northeastern US island forest with geology belts, cohort-based northern hardwood growth, marking, harvest, roads and seasons.
---

# Plan for northeastern island forest simulation (revision 2)

## What it is

A design plan, undated, for a fictitious island off the northeastern US coast. It is revision 2 of the plan and incorporates an Opus review of revision 1. Status is draft and not started. The plan lays out goals, existing code to reuse or correct, a proposed cohort-cell data model, eight build stages with success criteria, and four open questions for the user. It contains no measured data of its own.

## Key facts

- Terrain follows a west-to-east belt cross-section: New York craton, Green Mountains with a marble band, Connecticut valley, New Hampshire granite, Maine coast (lines 8-10).
- Silviculture is to follow USDA NRS-132 (lines 18-19). The plan does not quote any NRS-132 numbers.
- Proposed cell is a cohort patch about a stand's scale, holding 6-7 species, basal area, a diameter-class histogram and site class (lines 40-42).
- Stands are proposed as Voronoi tracts on the cohort grid (line 59). The current code uses 24 Voronoi regions (line 27).
- Proposed towns: about 4-8 on the valley lowland and coast (line 57).
- Proposed site classes: four (rich calcareous, mesic till, dry acidic, wet) (line 54).
- Current scene is fixed at 360 s (line 73). Current clock is `YEARS_PER_SEC 4` (line 49).
- Existing mills are river sawmills, capped at `MAXMILLS 4`, with one `logs_pending` pool and no product classes or trucks (lines 32-33).
- Proposed seasons: four per year (line 66).
- Success criterion for stage 3: basal area and diameter structure within NRS-132 ranges over a simulated cycle. The numeric ranges are "to be taken from NRS-132" (lines 82-83), so they are not yet set.
- Success criterion for stage 7: a winter freeze makes at least one wet cell loggable that is not loggable in other seasons (line 85).
- Existing code uses value-noise fBm (`vnoise`, `fbm`), not Perlin noise (line 23).
- Plan's `plan_road` in `scene_forest.c` is the proposed base for roads, extended with wetness and slope costs (lines 29-31).
- Open question 2 asks whether the screen budget is one scene per stage or a longer scene with segments (lines 74, 95).
- Open question 3 asks for six or seven species with three attributes each, or the full guide set (line 96).

## Use in this project

Sets the build order and the data model for the ForestSim northeastern island scene, and lists what each stage must demonstrate. Useful as the reference for which stand, growth and marking questions each stage must answer, and for which open decisions block stage 2 onward.

## Caveats

- Numbers in this note are design targets or existing-code constants, not field measurements. No value here is derived.
- Both cited source documents (`docs/research/ne-geology-cross-section.md` and `docs/research/ne-northern-hardwood-silviculture.md`) are marked as pending in the plan. I did not check whether they exist in the repo, so their content is unverified.
- The plan itself says the stage 3 numeric targets are not yet taken from NRS-132.
- Code claims (`plan_road`, `MAXMILLS 4`, `YEARS_PER_SEC 4`, 24 Voronoi regions, `vnoise`/`fbm`) are the plan's own statements about the codebase. I did not re-verify them against the source files.

## Related

No related notes are linked, because no other source note slugs were confirmed.
