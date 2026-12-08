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

## FVS-NE, read (62-page overview, correct URL)

Correct link (the earlier URL returned 404): https://www.fs.usda.gov/sites/default/files/forest-management/fvs-ne-overview.pdf (Northeast Variant Overview, 62 pages; downloaded to the session scratchpad and text-extracted).

- **Site index (sec. 3.4):** Carmean et al. (1989) site-index curves, total age at index age 50. Default: sugar maple, site index 56, if none is given. Other species' site indices are converted from the site species with Hilt (1989) and Teck and Fuller (1987) relations (Table 3.4.1).
- **Height growth (sec. 4.7.2):** Carmean curves, HT = b6 + b1·SI^b2·(1 − exp(b3·A))^(b4·SI^b5) (coefficients by species, Table 4.7.2.1). Potential height growth is then modified by competition through RELHT (tree height over the mean height of the 40 largest trees) and a second factor.
- **Diameter growth (sec. 4.7.1):** Teck and Hilt (1991), adapted from NE-TWIGS. Potential basal-area growth is modified by BAL (basal area of trees two 1-inch classes larger) through a growth modifier GMOD, bounded above 0.5.
- **Competition (sec. 4.5):** crown competition factor (CCF), distance-independent. Individual CCFt = 0.001803 × OCW² (open-grown crown width). Used in some growth and crown-ratio relations, not as explicit light.
- **Small trees (sec. 4.6):** below 5.0 in DBH, height-driven, blended with large-tree estimates between 1.5 and 5.0 in.
- **Mortality (sec. 5.0):** MR = 0.84525 − 0.01074·RELHT + 0.0000002·RELHT³; MORT = MR × (1 − MWT) × 0.1, where MWT is a species shade-tolerance modifier. Density-related mortality follows stand SDI against a maximum SDI.
- **Crown ratio and width (sec. 4.3, 4.4):** crown ratio dubbed from a Holdaway-type equation; crown width by species equations (Table 4.4.1 etc.).

## What this means for the light model

- FVS-NE has **no explicit light-transmission or canopy-layer model**. Shade is handled indirectly: competition through BAL (diameter growth) and RELHT (height growth and mortality), plus a shade-tolerance mortality modifier. The model is individual-tree and distance-independent.
- So the hemlock-under-beech effect is represented only through BAL, RELHT and MWT, not through light at the crown. A canopy-layer light model (as proposed above) would add something FVS-NE does not have. Whether that is worth the cost is still open (open question 1).
- Reusable as-is: site index conventions, the height and diameter growth forms, the mortality form and shade-tolerance modifier, and the species crown-width equations. The coefficients are in the PDF's tables.

## Decision: use FVS-NE as is (user, this session)

The island model uses FVS-NE's growth, competition and mortality equations unchanged for the first version. No canopy-light layer is added. Consequences:

- Shade-driven species interactions (for example hemlock in the understory under beech) come only from BAL, relative height and the shade-tolerance mortality modifier. Expect the hemlock-under-beech growth contrast to be weaker than in the field until a light layer is added later.
- Calibration gaps from the published FVS-NE evaluation (bias for height, diameter growth and mortality for most species) carry over. Treat outputs as FVS-NE's predictions, not measured New England stands.
- The light-layer proposal in this note is kept as a later option, not dropped.
- Open for later: licence terms for FVS and FIA data (not checked), and the species list (plan's 6–7 versus FVS-NE's full code set).

## Revised decision: canopy light layer on top of FVS-NE (user, this session)

The earlier decision (FVS-NE as is) is superseded. The island model keeps FVS-NE's growth equations and adds a canopy light layer that scales them. The layer is not a new growth model.

**How it sits on FVS-NE**

1. **Light at each crown.** For each tree, relative light at its crown = the fraction of open sun left after the crowns above it. Compute it from FVS-NE's own outputs: crown ratio and crown width (sec. 4.3, 4.4), and percent canopy cover by height stratum (PCC, from crown widths). Light transmission through a stratum is exp(−k × cover above), with k a stand constant **[bg]**.
2. **Shade response per species.** A light multiplier on potential growth, by shade class (Table 1 of NRS-132): very tolerant (beech, hemlock) keep growing at low relative light; tolerant (sugar maple, red spruce); intermediate (yellow birch, white ash, red maple, red oak, black cherry, white pine); intolerant (paper birch, aspen) need high light. The curve shapes are **[bg]**; they need a source.
3. **Apply it.** Realised growth = FVS-NE growth × light multiplier. The multiplier applies to diameter and height growth only, so FVS-NE's own BAL and RELHT competition still applies.

**Avoid double counting.** FVS-NE already has a shade-tolerance mortality modifier (MWT, sec. 5.0). The light layer should either replace MWT or be checked so light is not counted twice. Decide before coding.

**Sources and gaps**

- Shade classes and site requirement: NRS-132 Table 1 (sourced).
- Crown width and ratio, cover: FVS-NE sec. 4.3, 4.4 (sourced).
- Light extinction constant k, shade-response curves, and the MWT replacement question: not yet sourced; **[bg]**. Candidate sources: the shade-tolerance literature, or FIA light data. Not searched yet.

**Open questions**

1. Replace FVS-NE's MWT shade modifier with the light multiplier, or keep both and rescale?
2. Source for light extinction and shade-response curves?

## Species decision: full FVS-NE set, simplify if needed (user, this session)

- Start from the full FVS-NE species set, not the plan's 6–7. Each species keeps FVS-NE's own growth equations and coefficients, and the light layer's shade class from NRS-132 Table 1.
- Simplify only where cost or screen budget requires it. Candidates to merge if needed: species with the same growth form and shade class (for example, the spruce and fir group, or the oaks), which FVS-NE already groups in places (for example, several species share one Carmean curve in Table 4.7.2.1).
- Any species without an NRS-132 shade class needs one before it joins the light layer; mark it **[bg]** until sourced.
- Open: which species go into the first version, and at what point simplification is triggered (performance on the target device, from the island design plan).

## Light sources: search result (this session)

Search (WebSearch, extended) gave qualitative results and leads; no per-species extinction coefficient or response curve values were retrieved.

- **Canham (1988), Ecology:** sapling growth in small gaps (15–75 m²) is up to an order of magnitude faster than under closed canopy; further light gives little response. Maple responds through leaf area and display; beech does not add leaf area in small gaps. Source: https://esajournals.onlinelibrary.wiley.com/doi/abs/10.2307/1941027
- **Canham et al. (1994), shade tolerance and light extinction:** light extinction tracks shade tolerance and successional status across nine New England species. Beech and hemlock cast deeper shade than red maple, sugar maple and yellow birch. Snippet only; numeric values unconfirmed (one search snippet quotes overstory light-blocking shares of about 24 % hemlock, 22 % beech, 19 % sugar maple, basis not verified).
- **Beaudet, Messier and Canham (2002), Forest Ecology and Management:** named as the primary source for numeric light parameters. Not retrieved.
- **SORTIE light model (Lieffers 1999 review; Predictions of understorey light in northern hardwoods):** uses gap light index (percentage of PAR transmitted to a point over the growing season), calibrated against leaf area index. A calibrated k is the route to a light multiplier. Links: https://sortie-nd.org/research/pubs/Tripler_et_al_2005_Ecoscience_12-494-505.pdf (competitive hierarchies; 2005 Ecoscience, not retrieved: the server's certificate failed in curl, exit 60) ; https://archipel.uqam.ca/1611/1/1999_028_Lieffers.pdf.

**Gap:** no numeric light extinction coefficient or shade-response curve for the species in the full FVS-NE set. Next step: read Beaudet et al. (2002) and the SORTIE-ND parameter tables (Tripler et al. 2005) through a route that works (Chrome for PDFs has no text layer; the curl certificate fault needs another route).

## Solar angle for the light layer (user proposal, refined)

The user proposed modelling light as arriving at 45° rather than straight down, since New England sits near 45° N. The latitude point is right, but a fixed 45° is not the right model:

- At 45° N, the sun's noon elevation is about 45° only at the equinoxes. It is about 68° at the June solstice and about 22° at the December solstice. (Geometry: noon elevation = 90° − latitude + solar declination; declination ranges ±23.4°.) Source for the geometry: standard solar geometry, **[bg]** (not checked against a published text).
- The light entering the canopy therefore varies by day and by season. Growing-season light is higher than the annual mean, because the leaf-on months (roughly May to September) have high sun.
- The path length through a crown or stratum scales as 1/sin(elevation). Low winter sun crosses more canopy per unit height; high summer sun crosses less. That is why the angle matters for transmission.

**Recommended model:** compute sun elevation from latitude and day of year (and hour, if daily light is integrated), then integrate transmission over the leaf-on period. A fixed 45° can be a first approximation for an annual mean, but label it as such, and do not present it as the sun's angle.

**Also:** the sun is not only a height effect. Its azimuth moves through the day, so which side of a crown is shaded changes too. FVS-NE is distance-independent and has no azimuth, so direction of shade is outside what it models. The light layer would be the first place it enters, if at all.

**Open:** whether to integrate over the season (more accurate, more cost) or use the 45° mean for the first version (cheap, approximate). The user's decision.

## Light parameters, read from Beaudet, Messier and Canham (2002) (this session)

Source: Beaudet, M., Messier, C., Canham, C.D. (2002), "Predictions of understorey light conditions in northern hardwood forests following parameterization, sensitivity analysis, and tests of the SORTIE light model", Forest Ecology and Management 165, 235–248. PDF: https://archipel.uqam.ca/1586/1/2002_050_Beaudet_b.pdf (read via curl; text extracted).

- **Species:** sugar maple, yellow birch and beech, Duchesnay, Quebec (northern hardwoods). Other species were given one shared set of parameters, not measured.
- **Crown geometry (SORTIE):** height = MaxHeight·[1 − exp(−h·DBH/MaxHeight)], with MaxHeight arbitrarily 30 m; crown depth = d × height, with d = 0.45; crown radius = c × DBH (radius in m, DBH in cm), with c = 0.1.
- **Crown openness:** about 20 % base value in the sensitivity analysis; shared fallback 10 % (h = 1.45, d = 0.5, c = 0.11, openness 10 %). Species-specific openness is in the paper's table (not extracted).
- **Light integration (the angle question):** GLI is integrated over a growing season from 1 May to 15 September, with a beam fraction of 0.5, clear-sky transmission of 0.65, and 18 altitude × 36 azimuth sky grids. So the paper integrates the sun over altitude and azimuth across the season. It does **not** use a fixed 45° angle. This supports the latitude-and-season approach in this note.
- **Sensitivity:** SORTIE's predictions were most sensitive to crown radius and crown depth parameters, less to openness.
- **Validation:** SORTIE predicted stand-mean light well in unmapped stands (5 m height, basal area 19–27 m²/ha) and tended to overestimate light in dense understorey below 5 m. Spatial precision was weaker in mapped stands.

**What this gives the light layer:** a method (GLI, season integration, sky grid), crown geometry for three northern hardwood species, and a validation caveat. It does not give a per-species extinction coefficient for the full FVS-NE set, and the paper's own light model is spatial (SORTIE), not the distance-independent FVS-NE.

**Still open:** Tripler et al. (2005) competitive hierarchies (certificate error in curl); Canham et al. (1994, 1999), which the paper cites for the openness method; species-specific openness for the full set.

## Leaf phenology: the light layer depends on leaves being on (user point, this session)

The light integration must follow leaf display, not the whole calendar year. The earlier wording ("growing season") is too loose for this.

- **Deciduous species** (sugar maple, beech, yellow birch, white ash, red maple, red oak, black cherry, paper birch, aspen, basswood): cast shade only while leaves are on, roughly from leaf-out in late April or May to leaf-fall in October. In December there are no leaves, so these crowns transmit all light. The light layer should set their transmission to near 1 in the leaf-off months.
- **Evergreen species** (eastern hemlock, red spruce, balsam fir, eastern white pine): keep their needles year-round. They cast shade in every month, including December. The low winter sun (about 22° at 45° N at the December solstice) matters for them: low sun crosses more crown per unit height, so their winter shade is deeper per unit of canopy.
- **Understory consequence:** under a deciduous canopy, the understory receives most of its light in the leaf-off months (early spring before leaf-out, and late autumn). Hemlock under beech therefore sees strong light for a few months and deep shade in summer. This is a real mechanism and should be in the model.
- **Sun path:** the season integration in Beaudet et al. (2002) uses 1 May to 15 September. For a full-year model, the integration must cover each stratum's leaf-on months separately, by species class.

**Implementation note:** the light multiplier needs a per-species leaf-on fraction (or leaf-on dates) and an evergreen flag, in addition to the shade class. FVS-NE's own model has no leaf phenology (it is an annual growth model), so this is an addition to it, not a replacement.

**Open:** leaf-on dates for New England, to be taken from a source; not yet looked up. Marked **[bg]** until sourced.

## Leaf-on dates (fetched, this session)

Source: UVM Forest Ecosystem Monitoring Cooperative, Forest Phenology, 2015 update (sugar maple, Mount Mansfield, Vermont): https://www.uvm.edu/femc/products/long_term_update/2015/phenology

- **Leaf-out (sugar maple, lower site, 415 m):** full leaf expansion at about day of year 137 (mid-May) as the long-term mean, from 1991 onward. The 2015 value (DOY 132) was 5 days earlier than that mean, which fixes the mean at about 137.
- **Bud break:** long-term mean about DOY 124.
- **Leaf drop (lower site):** the long-term trend is a 6.9-day cumulative delay over 1991–2015. The absolute mean DOY for full leaf drop is in Figure 9 and was not extracted from the text. Not yet a number.
- **Upper site (670 m):** no trend in fall phenology reported.
- **Caveat (UVM text):** the date of leaf drop can follow weather events, not only senescence.

**Leaf-on period, sugar maple, lower Mansfield:** about DOY 137 to the full leaf-drop mean. With a late-October drop, that is roughly 150–160 days, but the drop date is **[bg]** until read from Figure 9 or a numeric table.

**Other species:** the UVM data are sugar maple only. Leaf-on dates for beech, yellow birch, white ash and the other deciduous species are not yet sourced. Harvard Forest dataset HF003 (bud break and leaf-fall for sugar maple, red maple, yellow birch) is the next source.

**Tripler et al. (2005):** citation confirmed as Tripler, C. E., Canham, C. D., Inouye, R. S. and Schnurr, J. L. (2005), "Competitive hierarchies of temperate tree species: interactions between resource availability and white-tailed deer", Ecoscience 12: 494–505. Full text not retrieved; the Cary Institute reprint link (bibcite reference 2700) was not opened.

## Leaf-on dates from Harvard Forest HF003 (fetched, this session)

Source: Harvard Forest Data Archive HF003, Phenology of Woody Species at Harvard Forest since 1990 (Prospect Hill, Massachusetts, 42.5° N, 335–365 m). https://harvardforest1.fas.harvard.edu/exist/apps/datasets/showData.html?id=hf003 . Previews fetched (pooled over species, not per species): hf003-06 (spring): https://harvardforest1.fas.harvard.edu/data/plots/hf003-06.pdf ; hf003-08 (fall): https://harvardforest1.fas.harvard.edu/data/plots/hf003-08.pdf

- **Bud break (50 % of buds open), pooled:** mean day of year about 126 (median 126; range 94–164).
- **Leaf development to 75 % of final size, pooled:** mean about 149 (median 148; range 127–219).
- **Leaf fall, 50 % of leaves fallen, pooled:** mean about 290 (median 289; range 252–317).
- **Leaf colour change, 50 %, pooled:** mean about 280.

**Leaf-on period, pooled, Harvard Forest:** from about DOY 149 (leaves at 75 % size) to about DOY 290 (half fallen), roughly 140 days. This is about 2–3 weeks shorter at the leaf-out end than the UVM sugar maple figure (DOY 137 for full leaf-out), because the HF measure is 75 % size, not full leaf. Compare like with like before using either number.

**Limits:**
- These are pooled means over species. The per-species CSVs (the full hf003-06 and hf003-08 data files, not the previews) give species-level dates and were not downloaded. Those are the next step for a per-species leaf-on table.
- The site is Massachusetts, not Vermont or New Hampshire, and at lower elevation than much of the island. Expect a few days' difference for northern sites.
- Harvard Forest's species include beech, yellow birch, white ash, red maple, red oak and white oak, which overlap the island's northern hardwood species.

## Per-species leaf-on dates, Harvard Forest HF003 (full data, this session)

Files: hf003-06-spring-mean-spp.csv (spring, 1990–2023) and hf003-08-fall-mean-spp.csv (fall, 1991–2023), from https://harvardforest.fas.harvard.edu/data/p00/hf003/ . Medians of yearly species means (33 years per species). Day of year (DOY).

| Species (code) | Bud break DOY | 75 % leaf size DOY | 50 % colour DOY | 50 % leaf fall DOY | Leaf-on proxy (days, fall − 75 %) |
|---|---|---|---|---|---|
| Sugar maple (ACSA) | 122 | 140 | 281 | 293 | 153 |
| Red maple (ACRU) | 128 | 148 | 272 | 282 | 134 |
| Striped maple (ACPE) | 127 | 148 | 280 | 290 | 142 |
| Yellow birch (BEAL) | 128 | 145 | 274 | 283 | 138 |
| Black birch (BELE) | 131 | 145 | 279 | 289 | 144 |
| Paper birch (BEPA) | 125 | 141 | 277 | 288 | 147 |
| Beech (FAGR) | 128 | 143 | 292 | 303 | 160 |
| White ash (FRAM) | 132 | 153 | 273 | 283 | 130 |
| Red oak (QURU) | 128 | 150 | 290 | 304 | 154 |
| White oak (QUAL) | 134 | 154 | 282 | 294 | 140 |
| Black oak (QUVE) | 130 | 154 | 284 | 293 | 140 |
| Black cherry (PRSE) | 112 | 143 | 284 | 291 | 148 |
| Black gum (NYSY) | 137 | 161 | 273 | 283 | 122 |

Notes:
- The "leaf-on proxy" is the days from 75 % leaf size to 50 % leaf fall. It is a proxy for the period when the crown shades the understory, not an exact leaf-on duration. Full leaf-out is earlier, and leaf fall is spread over several weeks after the 50 % point.
- Beech and red oak hold leaves longest (about 155–160 days); white ash and black gum shortest (about 122–130 days). This ordering matters for the light layer: beech under-storey is shaded longest.
- Evergreens (hemlock, TSCA; red spruce; white pine) are not in this table. The file lists TSCA (hemlock) and PIST (white pine) but they are not deciduous, so their leaves are on all year.
- Site and sample: Harvard Forest, Massachusetts, 42.5° N, 335–365 m; 33 years. Not island-specific. The UVM sugar maple figure (full leaf-out DOY 137) is a different measure from the 75 % DOY 140 here; they agree within a few days.
- Shadbush (AMLA) and some other species are not in the spring file.

## Evergreens in HF003 (checked, this session)

Evergreens do not have a leaf-on period. They shade the understory in every month. What the HF003 files can give is the timing of new-shoot and bud development, which matters for when light reaches the understory beneath them.

- **Eastern hemlock (TSCA), 12 years of spring data:** bud break median DOY 144; 75 % shoot development DOY 162. Its fall rows (colour and "leaf fall", DOY 273 and 284) are not needle drop and should not be read as a leaf-on end.
- **White pine (PIST), 9–12 years:** bud break median DOY 158; 75 % shoot development DOY 181. Fall rows (DOY 276 and 285) again do not describe needle drop.
- **Red spruce and balsam fir:** not in HF003. Red spruce's code in the file is not present, and CRSP is hawthorn (Crataegus), not spruce. No phenology data here for those species.

**Consequence for the light layer:** evergreens need a year-round shade term, not a leaf-on window. Their shoot flush in late May to late June is a seasonal change in crown density that could be modelled, but the data for it is thin (few years, many missing values). The HF003 fall rows for evergreens should be excluded from any leaf-on calculation.

**Gaps:** red spruce and balsam fir phenology and crown density by season, from another source; needle retention (years of needles held) for hemlock and spruce, which controls year-round crown density. Not yet searched.
