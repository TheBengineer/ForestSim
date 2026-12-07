# Plan: northeastern island forest simulation (revision 2, after Opus review)

Status: draft. Not started. Revision 2 incorporates the Opus review of revision 1. Open questions
are at the end and need the user's decisions before stage 2.

## Goal

A fictitious island off the northeastern US coast. Its terrain is laid out as belts following a
west-to-east cross-section of real northeastern geology (New York craton, Green Mountains with a
marble band, Connecticut valley, New Hampshire granite, Maine coast). It is covered by northern
hardwood forest that grows and is marked and harvested per USDA NRS-132. Logs move by road from
landings to mills. Later stages add accelerated time and four seasons, with winter freezing wet
ground so it can be logged.

## Sources

- Geology: `docs/research/ne-geology-cross-section.md` (session ne-geology-research, pending).
- Silviculture: `docs/research/ne-northern-hardwood-silviculture.md` (session ne-silviculture-research,
  pending), from USDA NRS-132.

## Existing code, corrected

- Both scenes use value-noise fBm (`vnoise`, `fbm`), not Perlin noise.
- `scene_forest.c` has its own greedy downhill rivers, which can end in lakes. The grid scene's
  version (priority flood, flow accumulation, percentile sea level, hard sea border) is the one to
  port. It assumes a continent of lobes, ridges and fjords, so the belt profile has to replace that.
- `scene_forest.c` holds one tree per cell as `uint8 age`. Stands are 24 Voronoi regions. Neither
  carries over to species or diameter growth.
- The best starting point for roads is `plan_road` in `scene_forest.c`: relaxation from the road
  and mill network to a goal. The grid surveyors are town-to-town teams with road grades, and they
  are a second option. Extend `plan_road` with wetness and slope costs.
- Mills exist only as river sawmills (`MAXMILLS 4`). There are no product classes, no trucks, and
  logs go into one `logs_pending` pool.
- Each scene is one self-contained file with its own RNG and noise. Reuse means extracting shared
  code into a module (RNG, noise, Dijkstra, town placement), or copying it. Decide which, before
  stage 1.

## Key decision: the data model (before any stage)

The current model (one tree per cell, age only) cannot mark trees by crown class or diameter.
Proposed: each cell is a cohort (a patch of about a stand's scale, not a tree). A cell holds:
species mix (6-7 species, each with shade tolerance, growth rate, site preference), basal area,
a diameter-class histogram, and site class. Marking then works on the diameter classes against
the residual stocking target (the guide's BDq curve). This needs confirming before code.

## Stage order (revised)

0. **Clock and timeline.** Years per simulated second, phase durations, and a readable pace for
   visible steps. The current `YEARS_PER_SEC 4` is the starting point. This comes first, because
   growth rates and cutting cycles depend on it.
1. **Geology terrain and wetness.** Belt layout (with warped boundaries and along-strike variation),
   per-band hardness, calcareousness, fertility, and a wetness field (drainage, swamps). Wetness
   feeds road costs in stage 4, so it belongs here. Rivers and sea by the grid's routing.
2. **Site classes.** Four classes: rich calcareous, mesic till, dry acidic, wet. Assigned from stage 1.
3. **Growth and regeneration.** The cohort model: diameter growth per species per site, competition,
   and shade-tolerance rules for regeneration. Split from site classes; this is the hard part.
4. **Small town and mill placement.** About 4-8 towns on the valley lowland and coast, each with a
   mill demand. This is before trucking, because it sets where logs go.
5. **Stands, marking and harvest.** Tracts as Voronoi regions on the cohort grid, with an optional
   zoom on the active tract. Marking is a marking crew that works through a tract over sim time
   and visibly paints cells; the sim clock gates the visible steps. Cutting methods per tract from
   the guide, with residual targets and cycle lengths.
6. **Roads, landings and trucks.** Extend `plan_road` with wetness and slope costs. Landings are
   cleared cells where logs stack. Trucks run landing to mill, with product classes per mill
   (sawmill, pulp, other).
7. **Seasons.** Four seasons per year. Winter freezes wet ground (the wetness field from stage 1),
   so it can be logged. Accelerated time is a speed control on the stage-0 clock.
8. **Population growth.** Towns grow and generate demand, using the stage 4 towns. Last, because it
   is the least constraining.

## Screen budget

The scene is fixed at 360 s now. The eight stages will not all fit in that. Options: one scene per
stage, or a longer scene with segments. Decide before stage 5.

## Success criteria (per stage)

- Stage 0: a year advances in the time the visible steps need, and a harvest cycle fits in the
  scene length.
- Stage 1: the cross-section reads as belts in the order of the geology table; the marble band is
  visibly distinct.
- Stage 3: stand basal area and diameter structure stay within the guide's ranges over a simulated
  cycle (numbers to be taken from NRS-132).
- Stage 5: a marking pass changes a tract's stocking toward the residual target.
- Stage 7: a winter freeze makes at least one wet cell loggable that is not in other seasons.

## Done means (per stage)

Each stage builds with no warnings, runs with `--scene forest` (or a new scene name), has a
screenshot checked by eye, and adds its design note under `docs/scenes/`.

## Open questions (need the user)

1. Confirm the cohort-cell data model above, or name another.
2. Screen budget: one scene per stage, or a longer scene with segments?
3. Species: six or seven with three attributes each, as proposed, or the full guide set?
4. Shared module: extract RNG, noise and Dijkstra into one module now, or copy per scene?
