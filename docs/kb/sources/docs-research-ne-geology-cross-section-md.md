---
title: Northeastern US geology cross-section (west to east) for terrain generator
slug: docs-research-ne-geology-cross-section-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-geology-cross-section.md
group: research-md
kind: notes
status: read
tags: [bedrock-geology, northeast-us, vermont-marble, soils, calcareousness, terrain-generator, cambrian, acadian]
data_refs: []
summary: Research notes on a west-to-east bedrock and surficial cross-section of New England and New York, with ages, soil traits and generator parameters; mostly unverified.
---

# Northeastern US geology cross-section (west to east) for terrain generator

## What it is

Internal research notes, undated, written in several passes, that build a west-to-east geology cross-section of the northeastern US (Adirondacks, Taconic, Vermont marble belt, Connecticut Valley rift, New Hampshire plutons, Maine coast). The notes give a 13-row unit table with rock, age, weathering, relief, soil parent material, pH/calcium tendency and forest relevance, plus glacial history and a schematic north-south layout for a fictitious island terrain generator. Most primary USGS, state and Geolex pages returned HTTP 403 or exceeded the fetch cap, so most entries are search-snippet level or marked **[bg]** (general background, unchecked).

## Key facts

- USGS SIM 3184 (Ratcliffe and others 2011, read as page text): Monkton Quartzite, Winooski Dolostone are Middle Cambrian; Dunham Dolostone and Cheshire Quartzite are Lower Cambrian; Shelburne Marble is Lower Ordovician (source: "Third pass" section).
- Monkton Quartzite age conflict: Keith 1923 (Geolex) gives Lower Cambrian fossils; SIM 3184 gives Middle Cambrian. Both recorded, unresolved.
- Danby Formation is Upper Cambrian (USGS search snippet; "Verification summary"). Clarendon Springs is Upper Cambrian per USGS snippet; a hobbyist guide gives Lower Ordovician to Upper Cambrian for Rutland-belt units, unresolved.
- Monkton lithology per SIM 3184: reddish-brown pebbly sandstone, buff-weathering dolostone, dolomitic quartzite (a quartzite-dolostone unit, not marble). Per Wikipedia: red ferruginous and buff/white quartzite with thick dolomite sections.
- Portland Formation (Krynine 1950, Geolex): Late Triassic, upper Newark Group, central Connecticut. Cornet 1977 palynology gives Late Triassic to Early Jurassic (Sinemurian to Toarcian) for the lower Portland (age of upper Portland not settled).
- Middlebury synclinorium area is about 500 square miles (1994 Vermont Geological Survey report snippet). This is an area, not a belt width.
- Vermont marble belt width: about 800 ft, about 240 m (derived by converting 800 ft at 0.3048 m/ft, about 244 m). Source is the project owner's own knowledge, not source-checked; the notes say to treat it as a typical value only.
- Vermont marble belt location (1933–34 state geologist report snippet, Brace 1953 snippet): continues south from West Rutland toward Wallingford, cannot be recognized east of Danby; Danby quarries tap the same belt as Proctor.
- Danby Formation: about 200 ft (61 m) of limy dolomite between Danby and overlying calcite marbles (Brace 1953 snippet; the 200 ft figure is the snippet value, converted by us to metres).
- Cheshire Quartzite: Lower Cambrian (USGS Glens Falls snippet); top is kaolinitized quartzite (search snippet).
- Precambrian gneiss core of Green Mountains: Middle Proterozoic, about 1.0 Ga (USGS Rochester quadrangle snippet). Adirondack Grenville age ~1.0–1.1 Ga is **[bg]**.
- New Hampshire plutonic suite: Devonian; type area Littleton and Moosilauke quadrangles, NW New Hampshire (Geolex).
- Acadian orogeny: Middle and Late Devonian, about 360–417 Ma; most Maine plutons Late Silurian to Devonian, about 430–360 Ma (Marvinney, Maine Geological Survey, read in Chrome).
- Stricklen Ridge granite: about 412 Ma; Acadian metamorphism and plutonism about 410–400 Ma (search snippets, Penobscot Bay area).
- Concord Granite age unresolved: sources give Late Devonian or Mississippian, Rb-Sr 359 or 330 Ma, U/Pb monazite about 375 Ma.
- Last ice sheet depressed the coastal Maine crust up to 425 ft (about 130 m, derived by conversion), followed by marine transgression (Maine Geological Survey timeline snippet).
- Ellsworth Schist and Castine Volcanics dated Middle Cambrian by a 2008 GSA Bulletin paper, which places the Ellsworth terrane within Ganderia (Maine Geological Survey history snippet).
- Soil reference (NRCS Stockbridge series): very deep, well drained, calcareous loamy till; surface moderately acid, subsoil neutral, lower C moderately alkaline.
- Soil reference (NRCS Benson series): shallow, 10–20 in (about 25–51 cm, derived) to limestone or calcareous shale; excessively drained; rock fragments 35–70 %.

## Use in this project

Provides the bedrock, age and soil-parent-material layer for the fictitious island terrain generator: which belt sits where west to east, how hard and calcareous each rock is, and how bedrock, surficial material, drainage and slope combine into a site class. It is the basis for the calcareousness, hardness and fertility parameters the generator needs.

## Caveats

- Status: the notes were read in full. The content is mostly **[bg]** or search-snippet level. Full pages for USGS Geolex, mrdata, USGS open-file reports, the 1994 Vermont report, and the Maine history page returned 403; the Brace 1953 and Dennis 1964 bulletins exceeded the size cap and were not read.
- Marble belt width (800 ft / 240 m) is not source-verified. The "few kilometres" layout width is **[bg]**.
- Age conflicts unresolved: Monkton (Lower vs Middle Cambrian), Clarendon Springs and Shelburne Marble (Ordovician vs Upper Cambrian), Concord Granite (several ages).
- Ages are formation-level, not measured per sample; Ga and Ma values from snippets are not checked against the primary reports.
- Unit table columns for weathering, relief, soil drainage, pH, and forest species are **[bg]** except where the notes mark a source.
- Surface and soil claims (till, outwash, Presumpscot-type marine clay, Connecticut Valley lake clays, Champlain Sea extent) are **[bg]**; drainage classes for Vermont marble valleys are unchecked.
- The Portland Arch is noted as unsourced and should not be used.
- Schematic layout is not geographically exact (real belts trend northeast in VT and NH and bend in Maine).
- Forest species associations defer to the silviculture session and USDA gtr_nrs132; the cited Table 11 and Table 19 values come from White Mountain granitic-till plots, not Vermont marble.
- Related-note slugs were not confirmed, so no links are given.

## Related

- No related notes linked. Slugs for the silviculture summary (docs/research/ne-northern-hardwood-silviculture.md, cited by the source) and the USDA gtr_nrs132 note were not confirmed.
