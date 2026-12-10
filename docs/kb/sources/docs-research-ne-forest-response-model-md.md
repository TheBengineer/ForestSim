---
title: Forest response model: site to species growth with canopy light
slug: docs-research-ne-forest-response-model-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-forest-response-model.md
group: research-md
kind: design
status: read
tags: [fvs-ne, forest-growth-model, canopy-light, shade-tolerance, leaf-phenology, site-index, northeast, northern-hardwoods]
data_refs: [docs/research/nrs132-appendix-tables.csv, tools/tuning/registry.csv]
summary: Design note for the island forest model: FVS-NE growth equations plus a canopy light layer, with light parameters, solar geometry and leaf-on dates collected from several sources.
---

# Forest response model: site to species growth with canopy light

## What it is

A design proposal (undated, session-based) for how the island forest model turns site conditions into per-species, per-stratum growth. It builds on a site-class note and feeds stage 3 of the island forest plan. It records the decisions made in the session: first FVS-NE as-is, then FVS-NE plus a canopy light layer (the later decision supersedes the earlier one), and the full FVS-NE species set. It also summarises the light, solar-angle and leaf-phenology sources that were read or searched, with the open gaps.

## Key facts

1. FVS-NE site index uses Carmean et al. (1989) curves at index age 50; default species sugar maple, site index 56. Other species converted with Hilt (1989) and Teck and Fuller (1987) relations (FVS-NE overview, sec. 3.4, Table 3.4.1).
2. FVS-NE height growth form: HT = b6 + b1·SI^b2·(1 − exp(b3·A))^(b4·SI^b5), coefficients by species in Table 4.7.2.1 (sec. 4.7.2).
3. FVS-NE diameter growth from Teck and Hilt (1991), adapted from NE-TWIGS; growth modifier GMOD from basal area of larger trees (BAL), bounded above 0.5 (sec. 4.7.1).
4. FVS-NE individual-tree crown competition factor: CCFt = 0.001803 × OCW², where OCW is open-grown crown width (sec. 4.5).
5. FVS-NE small trees: below 5.0 in DBH, height-driven, blended with large-tree estimates between 1.5 and 5.0 in (sec. 4.6).
6. FVS-NE mortality: MR = 0.84525 − 0.01074·RELHT + 0.0000002·RELHT³; MORT = MR × (1 − MWT) × 0.1, where MWT is a shade-tolerance modifier (sec. 5.0).
7. FVS-NE overview PDF is 62 pages, revised January 2025 (cited from the source's own text, sec. header of the FVS-NE section).
8. Beaudet et al. (2002) SORTIE crown geometry: MaxHeight 30 m (arbitrary); crown depth = 0.45 × height; crown radius = 0.1 × DBH (m, cm). Shared fallback parameters h = 1.45, d = 0.5, c = 0.11, openness 10 %; base openness about 20 % in the sensitivity analysis.
9. Beaudet et al. (2002) light integration: growing season 1 May to 15 September, beam fraction 0.5, clear-sky transmission 0.65, 18 altitude × 36 azimuth sky grid cells. Study species: sugar maple, yellow birch, beech (Duchesnay, Quebec).
10. Beaudet et al. (2002) validation: stand-mean light predicted well in unmapped stands with 5 m mean height and basal area 19–27 m²/ha; dense understory below 5 m tended to be overestimated.
11. Canham (1988): sapling growth in gaps of 15–75 m² up to about an order of magnitude faster than under closed canopy (qualitative, from a search snippet, not a table).
12. Solar noon elevation at 45° N (derived from 90° − latitude + declination, declination ±23.4°): about 68° at the June solstice and about 22° at the December solstice; 45° only at the equinoxes (derived; geometry marked [bg] in the source).
13. UVM sugar maple (lower site, 415 m, Mount Mansfield, Vermont), long-term mean: bud break about DOY 124; full leaf expansion about DOY 137 (1991 onward).
14. Harvard Forest HF003, pooled over species (33 years, Massachusetts): bud break (50 %) mean DOY about 126; leaf at 75 % size about DOY 149; 50 % leaf fall about DOY 290; pooled leaf-on proxy about 140 days (derived as 290 − 149).
15. Harvard Forest HF003 per-species leaf-on proxy (50 % leaf fall DOY minus 75 % leaf size DOY, medians of yearly means; derived by subtraction): beech 160 days, red oak 154, sugar maple 153, white ash 130, black gum 122 (sugar maple and beech values match the source table; 75 % and 50 % DOY values are from the same table).

## Use in this project

Answers the question of how light and canopy position should modify FVS-NE growth: which equations and parameters are reused unchanged, which shade classes and leaf-on windows the light layer needs per species, and how solar geometry should be integrated over the leaf-on season. Also sets out the FVS-NE mortality modifier that the light layer must avoid double-counting.

## Caveats

- Design proposal: parameters marked **[bg]** (light extinction constant k, shade-response curve shapes, competition parameter, mortality rate, and the MWT replacement question) are not yet sourced. Do not treat the design as validated.
- The note records two decisions. The later "canopy light layer on top of FVS-NE" decision supersedes the earlier "FVS-NE as is" decision; the 45° solar angle proposal is refined to a latitude-and-season approach.
- FVS-NE coefficients and section numbers are as recorded in the source note from the overview PDF text, read in an earlier session. Not re-verified in this pass.
- FVS-NE published evaluation (Springer s40663-016-0086-3) found biased height, diameter increment and mortality for most species; an Adirondack test also found non-equivalent height and increment. Outputs are model predictions, not measured stands.
- Beaudet et al. (2002) numbers come from paper text retrieved in an earlier session; species-specific openness values are in a table that was not extracted. Their model is spatial SORTIE, not distance-independent FVS-NE.
- Canham et al. (1994) light-blocking shares (about 24 % hemlock, 22 % beech, 19 % sugar maple) are from one unverified search snippet and are not used as data.
- Canham (1988) gap result is from a search snippet only.
- UVM values are sugar maple only, at one lower-elevation Vermont site. Its leaf-drop mean was not extracted (in a figure), so no UVM leaf-on length is given.
- HF003 values are Massachusetts, pooled or per-species medians over yearly means, not island-specific. "Leaf-on proxy" is an approximation (75 % leaf size to 50 % leaf fall), not a measured leaf-on duration. Evergreen rows in the HF003 fall files are not needle drop and are excluded.
- Red spruce and balsam fir phenology: no data in the source; needle retention for hemlock and spruce not searched.
- Source note's references to other files (site-class note, island forest plan) were not followed here, so no links to them are given.

## Related

No links written: the slugs of the site-class note and the island forest plan were not confirmed in this run. Source files referenced by the note: `docs/research/ne-site-class-design.md`, `docs/plans/ne-island-forest.md`.
