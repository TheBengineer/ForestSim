# Stand generator and tiled light test: plan

Status: plan, not started. Depends on the forest response model ([ne-forest-response-model.md](ne-forest-response-model.md)) and the light-layer parameters, which are still open.

## Sequence

1. **Stand generator (can start now).** Creates one stand's initial stems: species mix, stems per hectare, diameter and height distributions, and crown dimensions. Inputs: site class (from [ne-site-class-design.md](ne-site-class-design.md)), species set (full FVS-NE list, simplified only if needed), and the guide's stocking targets. It needs no light parameters.
2. **Single-stand model.** Runs FVS-NE growth on the generated stand, with the light layer added once its parameters exist. Output: per-species height, diameter, crown position and light received per year.
3. **Tiled test (3 × 3).** Repeat the single stand in a 3 × 3 grid and wrap the edges, so the left edge shades the right edge and vice versa. Compare the centre tile with the edge tiles: if the light layer is right, they agree, and any difference shows where the wrap has broken.
4. **Rules, then simulation.** Once the single-stand and tiled tests agree, distil the rules into simpler per-cell models for the island simulation.

## Points the tiled test exposes

- **Direction matters.** A wrap-around shade depends on which way the sun comes from. Low winter sun crosses the wrap far more than high summer sun. So the tiled test only works if the light layer uses sun altitude and azimuth (see the solar-angle note in the forest response model), not a single angle or a vertical cover count.
- **FVS-NE is distance-independent.** It has no geometry, so on its own it cannot show a shadow crossing an edge. The tiled test therefore checks the light layer, not FVS-NE. This is the reason the test is useful: it is the first place spatial shade is tested.
- **Edge tiles versus centre.** In a 3 × 3 torus every tile has neighbours on all sides, so the centre and edge tiles should match. A mismatch means the wrap or the light calculation is wrong.

## Open before step 2

- Light extinction and shade-response parameters (open, see the forest response model).
- Leaf-on dates per species: deciduous done for 13 species (Harvard Forest); evergreens need needle retention (open).
- Species set and simplification threshold (decision: full set first).

## Proposed sub-session

Start after the light parameters are sourced, or start now on step 1 (stand generator) alone, since it does not depend on light. Brief for the sub-session: build the stand generator, output one stand as a species-by-diameter table, and document it under `docs/scenes/`.

## Decision: wait for light parameters (user, this session)

The sub-session does not start yet. It waits until the light-layer parameters are sourced: light extinction, shade-response curves, and the decision on the FVS-NE shade modifier (see the forest response model).

## Visuals for the stand simulation (user request)

Build visual output for the stand, so results can be inspected later:

- **Stand plan view:** tree crowns as circles, sized by crown radius, coloured by species, over the 3 × 3 tiled plot, with the wrap-around edges visible.
- **Light map:** relative light at each crown and at ground level, for a chosen date and sun position, so the edge shading can be checked by eye.
- **Stratum profile:** height against diameter by species, showing overstory and understory.
- **Time series:** basal area, stems per hectare, and light received by species, per year.
- **Leaf-on overlay:** a band showing each deciduous species' leaf-on period (from the Harvard Forest table), so the winter light gap is visible.

Output format and tool: to be chosen when the sub-session starts (a static image per run, or a page that can be replayed).

## Generator inputs gathered (FVS-NE tables and USDA guide)

Source values are copied from the FVS-NE Northeast Variant Overview (62 pp, text extract) and the USDA guide gtr_nrs132. The crown-width values come from a text extract in which some multi-coefficient columns are misaligned; check them against the PDF before coding.

### Height-diameter (FVS-NE sec. 4.1, Table 4.1.1)

Default equation is Curtis-Arney (C) for most species, Wykoff (W) for others. Curtis-Arney form: HT = 4.5 + P2·exp(−P3·DBH^P4) for DBH ≥ 3 in; below 3 in a linear blend to bud-width height Dbw. Wykoff form: HT = 4.5 + exp(B1 + B2/(DBH + 1)).

| Species (code) | Eq | P2 | P3 | P4 | Dbw (ft) | B1 | B2 |
|---|---|---|---|---|---|---|---|
| Sugar maple (SM, BM) | C / W | 209.8555 | 2.9528 | −0.3679 | 0.2 | 4.4834 | −4.5431 |
| Red maple (RM) | W | 268.5564 | 3.1143 | −0.2941 | 0.2 | 4.3379 | −3.8214 |
| Yellow birch (YB) | W | 170.5253 | 2.6883 | −0.4008 | 0.1 | 4.4388 | −4.0872 |
| American beech (AB) | W | 526.1393 | 3.8923 | −0.2259 | 0.1 | 4.4772 | −4.7206 |
| White ash (WA) | W | 91.3528 | 6.9961 | −1.2294 | 0.2 | 4.5959 | −6.4497 |
| Yellow-poplar (YP) | C | 625.7697 | 3.8732 | −0.2335 | 0.2 | 4.6892 | −4.9605 |
| Hemlock (EH, HM, RN, JP) | C / W | 266.4562 | 3.9931 | −0.3860 | 0.1 | 4.5084 | −6.0116 |
| Spruce/fir (BF, RS, NS, BS, PI, WS) | C | 2163.9468 | 6.2688 | −0.2161 | 0.1–0.2 | 4.5084 | −6.0116 |
| Eastern white pine (WP) | C | 2108.8442 | 5.6595 | −0.1856 | 0.4 | 4.6090 | −6.1896 |

The full Table 4.1.1 is in the FVS-NE text extract (scratchpad fvs-ne.txt, from line ~539); only the species in the table above were copied into this note. Species with no own data use a surrogate (for example, RN uses hemlock; BM uses sugar maple).

### Crown ratio (FVS-NE sec. 4.3, Holdaway 1986, Table 4.3.1.1)

Equation {4.3.1.1} is CR = f(b1..b4, BA, DBH) with species grouped into 26 groups. Group coefficients are captured; the species-to-group mapping is not yet. Regeneration crown ratio (equation {4.3.3.1}): CR = 0.89722 − 0.0000461·PCCF + RAN, bounded 0.2 < CR < 0.9.

### Crown width (FVS-NE sec. 4.4, Table 4.4.1)

Each species has an equation number, coefficients a1–a5, and a bound (DBH or FCW). Selected rows:

| Species | Eq | a1 | a2 | a3 | a4 | a5 | Bound |
|---|---|---|---|---|---|---|---|
| Balsam fir (BF) | 01201 | 0.6564 | 0.8403 | — | 0.0792 | — | FCW < 34 |
| Eastern hemlock (EH, HM) | 26101 | 6.1924 | 1.4491 | −0.0178 | 0.0341 | — | DBH < 40 |
| Eastern white pine (WP) | 12901 | 0.3914 | 0.9923 | — | 0.1080 | — | FCW < 45 |
| Red maple (RM) | 31601 | 2.7563 | 1.4212 | 0.0143 | 0.0993 | 0.0276 | DBH < 50 |
| Sugar maple (SM) | 31801 | 4.9399 | 1.0727 | — | 0.1096 | 0.0493 | FCW < 54 |
| Yellow birch (YB) | 37101 | −1.1151 | 2.2888 | 0.0493 | 0.0985 | 0.0396 | DBH < 30 |
| American beech (AB) | 53101 | 3.9361 | 1.1500 | — | 0.1237 | 0.0691 | FCW < 80 |
| White ash (WA) | 54101 | 1.7625 | 1.3413 | — | 0.0957 | — | FCW < 62 |
| Yellow-poplar (YP) | 62101 | 3.3543 | 1.1627 | — | 0.0857 | — | FCW < 61 |
| Hickory (HI) | 40701 | 4.5453 | 1.3721 | — | 0.0430 | — | FCW < 54 |

Open: the equation forms for each crown-width number (01201 etc.) and the other species (oaks, black cherry, basswood, birches not listed here) are in the table; the form for each equation number is not yet extracted.

### Stocking targets (USDA guide gtr_nrs132, pp. 5 and 9)

- Current marking guide: aim for 60–80 ft²/ac residual basal area with at least 25 ft² in sawtimber (up to 50–60 ft²) as a reasonable goal (p. 9).
- On good or excellent sites such as enriched sites and calcareous tills, 50–60 ft² residual sawtimber with 80 ft² total is feasible (p. 5).
- Bartlett Experimental Forest (Table 5, Leak & Gove 2008): growth of poletimber is much greater under 60 ft² than under 80 ft² residual BA (a more responsive understory). Used as a sensitivity range, not a target.
- Older guide (Leak et al. 1987): reverse-J structure with q-factor 1.5 gives about 30 ft² poletimber, 20 ft² small sawtimber and 20 ft² of trees ≥16 in. Superseded by the BA-range approach, but usable as a diameter-class check.

### Still open for the generator

- Species-to-group map for Table 4.3.1.1 (crown ratio).
- Crown-width equation forms for numbers 01201–106xx.
- Stem density and diameter distribution targets per site class (not in the guide text read so far).

## Stocking definitions for the generator (guide numbers)

Basal area is in ft² per acre. The field method is the prism (angle-gauge) scan: each counted tree adds the prism's basal-area factor, so 10 counted trees with a 10-factor prism gives 100 ft²/ac. The limiting-distance rule still needs checking against a forestry text.

These definitions replace the earlier rule of thumb that 100 ft²/ac is "full."

| Term | Hardwood (ft²/ac) | Source |
|---|---|---|
| C-line, minimum residual | ~50 at very low density to ~35 at ~400 trees/ac | silviculture note §3.1 (read by eye, ±5–10 ft², ±50 trees/ac) |
| B-line, fully stocked | ~65 at low density to ~55 at ~600 trees/ac | same |
| A-line, upper bound | ~125 at very low density to ~90 at ~1,000 trees/ac | same |
| Residual target for marking | 60–80, with ≥25 in sawtimber (up to 50–60) | USDA gtr_nrs132, p.9 |

Mixed-wood chart runs about 50–60 ft² above the hardwood chart (silviculture note, p.23).

Use for the generator: full stocking is the B-line, about 55–65 ft²/ac for hardwood. The stem count comes from the B-line at the chosen mean diameter. The residual target 60–80 sets the starting basal area for a managed stand. Values are read from a figure by eye, so treat them as ±5–10 ft² until the chart is checked.

## Virtual prism plot for stocking checks

Purpose: measure a generated stand the same way a landowner would measure a real one, then check it against the guide's A/B/C stocking lines.

**Plot rule (10-factor prism):**
- A tree is counted if its DBH (in) ≥ 0.364 × distance (ft). Equivalently, limiting distance = 2.75 × DBH (in ft).
- Each counted tree adds BAF = 10 ft²/ac of basal area.
- Trees per acre per counted tree = 10 / BA_i (ft²), where BA_i = tree basal area in ft².
- Stand basal area at a plot point = 10 × (number of counted trees).

**Stocking check:** each plot gives a point (trees/ac, ft²/ac) plus the mean DBH of counted trees. Read it against the silviculture note's A/B/C lines at the matching mean diameter. The charts are by eye, so treat a check within ±5–10 ft² of a line as on that line.

**Sampling in the 3 × 3 tiled stand:** place plot points at fixed positions in the centre tile, and check that edge tiles give the same result. A mismatch is a wrap or light-layer problem (see the tiled test section above), not a stocking problem.

**Field use:** the same counting procedure is the landowner method. A 10-factor prism is needed; a fist or a 2° thumb is only a rough check (see the previous commit's notes).

## Open items resolved (second pass)

### 1. Crown-width equation forms (FVS-NE sec. 4.4)

The last two digits of the equation number give the source. Most key species use **source 01 (Bechtold 2003)**:

- DBH > 5 in: FCW = a1 + a2·DBH + a3·DBH² + a4·CR + a5·HI
- DBH < 5 in: FCW = [a1 + a2·5 + a3·5² + a4·CR + a5·HI] · (DBH/5)

where CR is crown ratio in percent and HI is the Hopkins index. Missing a3 means 0. Check against sugar maple: a1 4.9399, a2 1.0727, a3 0, a4 0.1096 (on CR), a5 0.0493 (on HI). The other sources are Bragg 2001 (02, a1 + a2·DBH^a3), Ek 1974 (03, open-grown), Krajicek 1961 (04) and Smith 1992 (05). All species above use source 01 in the forest-grown table (Table 4.4.1). Source 02–05 rows belong to other species or to the open-grown table (Table 4.4.2).

**Hopkins index for the island:** HI = (elevation − 887)/100 + (latitude − 39.54)·4 + (−82.52 − longitude)·1.25. Choose island elevation, latitude and longitude, or set HI to a fixed value for a first pass.

### 2. Crown-ratio species groups (Table 4.3.1.1)

Each species uses the group in the FVS-NE species table (Table 3.2.1). The table's combined rows apply to every group listed. Key species:

| Species | Group | Coefficients row |
|---|---|---|
| Balsam fir (BF) | 1 | 5.630, 0.0047, 3.523, −0.0689 |
| Tamarack (TA) | 2 | 6.000, 0.0053, 0.431, −0.0012 |
| White spruce (WS) | 3 | 7.840, 0.0057, 1.272, −0.1420 |
| Red spruce (RS), Norway spruce (NS), black spruce (BS), spruce (PI), red pine (RN) | 4, 5 | 5.540, 0.0072, 4.200, −0.0530 |
| Eastern white pine (WP) | 6 | 6.640, 0.0135, 3.200, −0.0518 |
| Eastern hemlock (EH, HM) | 10 | 5.710, 0.0077, 2.290, −0.2530 |
| Red maple (RM) | 12 | 3.400, 0.0066, 2.870, −0.4340 |
| Sugar maple (SM, BM), yellow birch (YB) | 13, 14 | 4.180, 0.0025, 1.410, −0.5120 |
| Paper and gray birch (PB, GB) | 15 | 5.000, 0.0066, 4.920, −0.0263 |
| Hickory (HI, PH, SL, SH, MH) | 16 | 4.000, 0.0024, −2.830, 0.0210 |
| American beech (AB) | 17 | 6.210, 0.0073, 9.990, −0.0100 |
| Ash (WA, BA, GA, PA), yellow-poplar (YP), black cherry (BC) | 18, 19, 21 | 3.733, 0.0040, 3.632, −0.0412 |
| Bigtooth aspen (BT) | 20 | 4.500, 0.0032, 0.795, −0.1050 |
| White oak (WO) | 22 | 4.110, 0.0054, 1.650, −0.1100 |
| Northern red oak (RO) | 25 | 5.840, 0.0082, 3.260, −0.0490 |
| Black oak (BO) | 26 | 4.200, 0.0016, 2.760, −0.0250 |
| Striped maple (ST), basswood (BW, WB), elm (EL) | 27, 28 | 4.000, 0.0024, −2.830, 0.0210 |

Group 13 vs 14 and group 16 vs 27/28 use the same row in the table; groups in the same row share one coefficient set. Species not listed use the group of their nearest listed relative.

### 3. Diameter-distribution rule (proposed default)

The guide gives no numbers for a diameter distribution. It has two sources that conflict:

- Older guide (Leak et al. 1987): reverse-J with a constant q-factor. q = 1.5 gives about 30 ft² poletimber, 20 ft² small sawtimber and 20 ft² of trees ≥16 in (USDA p.5).
- Current guide: "somewhat sigmoid, with an abundance of small sawtimber" (USDA p.8). Structure across size classes matters more than the exact shape.

**Proposed default for the generator:** a reverse-J with q = 1.5, scaled so the basal area matches the chosen target (60–80 ft²/ac with at least 25 ft² sawtimber). The current guide's sigmoid is the alternative for a second run. This is a choice, not a sourced value; confirm before coding.

**Stem count:** read trees/ac from the silviculture note's B-line at the chosen mean diameter (about 55–65 ft² at low density, falling to about 55 ft² at 600 trees/ac). Use the C-line (35–50 ft²) as the minimum and the A-line (90–125 ft²) as the maximum.

### 4. Light parameters (partial)

Source: Beaudet et al. (2002), SORTIE light model for northern hardwoods.

- Crown depth = 0.45 × tree height (m).
- Crown radius = 0.1 × DBH (cm → m).
- Crown openness: 20% (base), 10% (the value used for the validation test).
- GLI: growing season 1 May to 15 September; beam fraction 0.5; clear-sky transmission 0.65; 18 altitude × 36 azimuth grids.
- Height–DBH exponent h = 1.2 (base); crown-depth d = 0.45; crown radius c = 0.1.

**Still open (blocking step 2):** the shade-response curve for each species (how growth responds to the light received), and the light-extinction coefficient for leaf-on deciduous and evergreen crowns. Beaudet gives the crown geometry and openness, but not per-species shade response. The guide's shade-tolerance classes (Table 1) give only a rank, not a curve.

## Light values from a second search (shade response and extinction)

Search results only. Values marked **sourced** come from a published abstract or snippet; values marked **open** were not found. Check the full papers before coding.

### Extinction coefficient k (Beer–Lambert, transmittance = exp(−k·LAI))

- **Leaf-on deciduous (sourced):** k = 0.53–0.67 for four mature southern Appalachian hardwood canopies (Vose et al. 1995, Treesearch 4724). Use k = 0.55 as the leaf-on default, with a sensitivity range of 0.53–0.67.
- **Seasonal variation (sourced):** in a Japanese deciduous broadleaf forest (Saitoh et al. 2012), k ranged from about 0.45 to 1.6 across the season and sky condition. A constant k of 0.53–0.57, taken from cloudy-sky data at full leaf-out, gave adequate LAI estimates. Leaf-out and leaf-fall dates still need separate treatment.
- **Conifers (open):** no published k for eastern hemlock or red spruce was found. A search suggested needle-leaved canopies transmit more light than broadleaf canopies (NSF-hosted study 4-3), but the result is not specific to hemlock or spruce and was not verified. Western hemlock data exist (Parker et al. 2002) but are a different species. Use a placeholder k for evergreens, with a wide sensitivity range, until a source is found.
- **Crown-scale note (sourced, boreal mixed canopy thesis):** spruce crowns have dense opaque wood, so transmissivity and reflectivity had to be estimated at the crown scale, not from leaf-level values. Apply the same caution to evergreen crowns in this model.

### Shade response (growth versus light received)

- **Ranking (sourced):** yellow birch has the highest growth and the strongest response to light; sugar maple has the lowest carbon gain of the three; beech casts the deepest shade (Beaudet and Messier 1998; Lechowicz et al. 2004; Duchesnay study; Beaudet et al. 2002).
- **Gap response (sourced):** yellow birch and beech gain more photosynthetic capacity in gaps than sugar maple.
- **Loose analogy (sourced, European beech/maple/ash):** maple grows faster as light rises and cannot slow much in deep shade; beech levels off above about 35% of full sun. Different species mix and region, so use only for shape.
- **Curves (open):** no numeric growth-versus-percent-full-sun coefficients were found for these species. The SORTIE light parameters in Beaudet et al. (2002) are crown geometry and openness only, not shade response.

### What this unblocks

- **Deciduous light layer:** k = 0.55 leaf-on, transmissive leaf-off. This is enough to build step 2 for the hardwood part of the stand.
- **Evergreens:** blocked. A placeholder k and a wide sensitivity range are needed until a conifer source is found.
- **Shade response:** a qualitative ranking can set relative responsiveness (birch > maple > beech), but it cannot set growth numbers until curves are sourced. Until then, use FVS-NE's own shade modifier (MWT) and state this as a limitation.
