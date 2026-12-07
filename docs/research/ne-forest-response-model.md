# Forest response model: from site to per-species growth, with canopy layers

Status: design proposal. Builds on the site-class note ([ne-site-class-design.md](ne-site-class-design.md)) and feeds stage 3 of [../plans/ne-island-forest.md](../plans/ne-island-forest.md). Data sources are cited where they exist; parameters marked **[bg]** are not yet sourced.

## Why light needs its own layer

A species' growth depends on how much light reaches its crown, and that depends on what grows above it. The same species on the same site can grow very differently depending on canopy position. Example from the guide's species traits (Table 1, p.2): hemlock and beech are both very shade tolerant, but beech grows slowly and hemlock very slowly; on a beech-dominated site, hemlock in the understory grows slower still until an overstory gap releases it. The model must therefore track which trees are on top, not only how many there are.

## Model structure

Each cell is a cohort (as in the plan's data-model decision) with three layers:

1. **Site.** From the site-class inputs: calcium and pH (bedrock), material and depth (surficial), drainage, slope and aspect. Sets a site index per species.
2. **Canopy.** Stacked strata: overstory, midstory, understory, ground. Each stratum holds species, basal area, diameter-class counts and height.
3. **Light.** Light reaching each stratum is a function of the canopy above it (for example, relative light = exp(-k × leaf area above)). k is a stand-level constant **[bg]**; the species' tolerance sets how much light each one needs.

## Per-species growth

For each species in each stratum:

- **Potential growth** = site index curve for that species on that site class (time-based, from site index **[bg]**; source to find: USDA Forest Service Forest Inventory and Analysis data, or the guide's site-index tables if present).
- **Light response** = a shade-tolerance curve. Very tolerant species keep growing at low relative light; intolerant species stop. Shade classes come from Table 1 (p.2): very tolerant (beech, hemlock), tolerant (sugar maple, red spruce), intermediate (yellow birch, white ash, red maple, red oak, black cherry, white pine), intolerant (paper birch, aspen). The mapping from class to curve shape is **[bg]**.
- **Competition** = reduction from neighbours in the same and higher strata (basal area or crown competition). Parameter **[bg]**.
- **Realised growth** = potential × light response × (1 − competition). A stratum's growth is then recorded per species as diameter and height per year.

## Outputs

For each cell and each species: height and diameter by stratum, basal area, and a plot of growth over time. The plot is the forest response: what the stand looks like, and which species is in the canopy at each age.

## Regeneration and mortality

- Regeneration follows the guide's rules by site and cutting method (Table 2 forest types; Table 21 tolerance groups, p.10). Regenerating species on a cell depend on the seed source, the site, and the overstory's light.
- Mortality: suppressed stems in the understory die at a rate that depends on light. Rate **[bg]**.

## Inputs by source

| Input | Source | Status |
|---|---|---|
| Shade tolerance, site requirement, growth rate | USDA NRS-132 Table 1 (p.2) | Sourced |
| Forest type by bedrock and soil | USDA NRS-132 Table 2 (p.3) | Sourced |
| Site class order | USDA NRS-132 p.3; NRCS Stockbridge and Benson series | Sourced; numbers from NH granite |
| Site index by species and class | Forest Inventory and Analysis (USFS), or a state forest service | Not yet found |
| Light response curves | Literature or FIA; not yet found | **[bg]** |
| Competition parameter | Not yet found | **[bg]** |
| Mortality rates | Not yet found | **[bg]** |

## Species list

The plan proposes six or seven species. The guide's Table 1 has 12 species relevant to northern hardwoods. The first pass could use the guide's 12, grouped by shade class, and drop to six or seven later if the cost is too high. Decision for the user (open question 3 in the plan).

## Open questions

1. Is light (canopy stratum) worth the extra state per cell, or is a single-layer competition enough for the first version?
2. Which site-index source should drive the growth curves: FIA data, or a simpler table from the guide?
3. Species set: 6–7 (plan) or the full 12 from Table 1?

## Existing models (checked, partly)

- **Forest Vegetation Simulator, Northeast variant (FVS-NE):** a US Forest Service individual-tree growth and yield model for New England and the Northeast. Overview PDF: https://www.fs.usda.gov/sites/default/files/fvs-ne-overview.pdf (revised January 2025). It is distance-independent and uses a 5.0 in breakpoint DBH. It already covers species growth, site index and competition, so it is the first thing to reuse rather than invent. Not yet read: its site-index and crown-competition sections (the search snippet did not include them).
- **Evaluation:** a published test (Springer, s40663-016-0086-3) found FVS-NE biased for total and bole height, diameter and height increment, and mortality for most species it examined. An Adirondack test also found height and increment predictions not equivalent for many species. So FVS-NE is a starting point, not a validated truth.
- **Companion:** Dixon (2002), Essential FVS user's guide, referenced by the overview. Species crosswalks for the eastern variants are distributed with FVS.
- **Not yet checked:** USFS Forest Inventory and Analysis (FIA) plot data for New England, the source FVS-NE was calibrated on; licence terms for FVS and FIA (the USFS software and data are generally public, not checked here).
