# New England stand data vs simulator output

Status: **partial.** Two documents were opened and yielded usable values: NRS-132 (Leak et al. 2014) and Solomon & Leak 1986 (NE-578). Both are model outputs except one measured Bartlett stand. Measured FIA data for New Hampshire is now in the CSV. The CSV has 50 data rows from 10 sources (NRS-132, NE-578, and eight FIA state files). This meets the 30-row target and the 5-source target, with the caveat that the eight FIA state files all come from one database (USDA FIA DataMart).

## Best sources (ranked, what each actually gave)

1. **Leak, Yamasaki & Holleran 2014, *Silvicultural Guide for Northern Hardwoods in the Northeast*, USFS GTR NRS-132** (local copy `/home/ben/Documents/gtr_nrs132.pdf`). Table 17 (simulated yields, model) and p.8 (Bartlett 1993 measured residual stocking). The only source with usable values.
2. **Solomon & Leak 1986, *Simulated yields for managed northern hardwood stands*, USFS Res. Pap. NE-578.** Model source behind NRS-132 Table 17. Not opened; cited only via (1).
3. Leak & Gove 2008, *Growth of northern hardwoods in New England: a 25-year update*, Northern J. Appl. For. 25(2):103–105. Cited in NRS-132 Table 5 (growth by residual BA). Not opened; the article itself was not reachable.
4. Leak 1996, *Forest Science* (Bartlett, ten unmanaged stands, 35 years). Search snippet only: residual BA 25–96 ft²/ac; uncut "Bowl" old-growth 123 ft²/ac. **Not opened; numbers not used.**
5. Hubbard Brook 1974 watershed study (search snippet only): stem BA 26.3 / 23.7 / 22.0 m²/ha at weighted mean ages 124 / 95 / 83 yr. **Not opened; numbers not used.** Pre-dates current inventories.

Not yet usable: FIA DataMart / EVALIDator, Harvard Forest HF037/HF127 (found by search, not downloaded), Hubbard Brook Watershed 6 inventory 1965–2017 (found by search, not downloaded), NE-RP-241 and NE-RP-683 (scanned, no text layer), Good Forestry in the Granite State 2010 (no stand tables in text).

## Sources searched

Every place tried in this session, including those that gave nothing.

**Opened and read**
- `/home/ben/Documents/gtr_nrs132.pdf`: read fully via `pdftotext`. Note: this is Leak, Yamasaki & Holleran 2014, the silvicultural guide, **not** Solomon et al.'s stand density and yield report. The brief's label for it was wrong. The engine's sawtimber threshold (10.5 in, constants.rs) already cites Table 5 of this document.
- `docs/research/ne-source-access.md`: prior notes on what fetch routes work for which hosts.

**Fetched via web-fetch agent (no usable values)**
- `extension.unh.edu/goodforestry/assets/docs/app-growth.pdf` (Good Forestry in the Granite State, 2010): fetch succeeded, but the PDF was compressed and the agent's text extraction was unreadable. Not pdftotext-extracted; an OCR/text re-try would be needed.
- `fs.usda.gov/ne/newtown_square/.../ne_rp241.pdf`: scanned, no text layer. Not read.
- `fs.usda.gov/ne/newtown_square/.../ne_rp683.pdf`: scanned, no text layer. Not read.

**WebSearch (results only, nothing downloaded)**
- Northern hardwood yield table by age (Leak): gave NE-RP-241, NE-RP-683, Treesearch 40927 (not opened), UNH Resource006819. Nothing read.
- Solomon & Leak 1986 / NE-GTR-212: no hit for "NE-GTR-212 (1988)". Confirmed NE-578 (1986) exists.
- Harvard Forest Data Archive hardwood plots: HF037, HF127, HF032, HF041, HF016, HF029-01 listed. None downloaded.
- Leak & Gove 2008 Bartlett: Treesearch 53560, 18717 listed (not opened). Bartlett 70-year remeasurement (NRS-13, 404 plots) listed, not opened.
- Hubbard Brook biomass and BA by stand age: UVM Watershed 6 inventory 1965–2017 and valley-wide plots (1995–98) listed; not downloaded.

**Searched but not reached in this session**
- USDA FIA DataMart and EVALIDator (ME, NH, VT, MA, CT, RI, NY, PA): not queried. No API or download was attempted. This is the most important gap: FIA plot data would give measured TPA, BA and QMD for every state in the region.
- Silvics of North America (Burns & Honkala, Ag Handbook 654): not searched.
- NRS-132 Solomon et al. stand density (as named in the brief): not found. The brief's label did not match the document.
- Dryad, Zenodo, Web of Science, Google Scholar queries (northern hardwood stand table age, chronosequence northern hardwoods, old-growth northern hardwood): not run.
- LTER / USFS Research Data Archive, Maine, New Hampshire, Vermont Monitoring Cooperative, Pennsylvania and New York state inventories, Upper Great Lakes, Adirondacks, Appalachian hardwoods, Lake States: not searched.

## Sources used and extracted values

### Source A: NRS-132 Table 17 (model, SI 60)

Simulated unthinned northern hardwood yields (Solomon & Leak 1986). **Model output, not measured.** Used only as a model reference.

| Age (yr) | Mean DBH (in) | Standing ft³ volume |
|---|---|---|
| 49 | 6.0 | 1547 |
| 67 | 8.0 | 1924 |
| 87 | 10.0 | 2311 |
| 114 | 12.0 | 2700 |
| 157 | 14.0 | 3102 |

Table 17, p.24. No TPA, BA, or height is given in the table.

### Source B: NRS-132 p.8 (Bartlett, measured stand record)

1993 residual stocking on Bartlett Experimental Forest after three harvests (1952, 1975, 1992): poletimber (5–10 in) 17 ft²/ac, small sawtimber (11–17 in) 34 ft²/ac, large sawtimber (≥18 in) 14 ft²/ac, total 65 ft²/ac. Source: "Leak, unpublished data, on file in Durham, NH." Age and TPA are not reported.

### Guide values (not measured; not in CSV)

NRS-132 p.8 and Fig. 2: maximum residual BA is about 130 ft²/ac for hardwoods and about 180 ft²/ac for mixed wood. These are management guidance, not measured stand values.

NRS-132 Table 5: annual net growth (25 years) of a beech-red maple stand by residual BA (40–100 ft²/ac). This is growth by stocking, not stand state by age. Not comparable to the charts directly.

## Simulator output used for comparison

From `ne-engine 120` (default stand, mortality OFF, light OFF, site index 60 ft placeholder). Year 0 is the start of the run, which is a stand already at 53 ft²/ac and 157 TPA, not age 0.

| Year | TPA | BA (ft²/ac) | Sawtimber BA (ft²/ac) | QMD (in) | Mean HT (ft) |
|---|---|---|---|---|---|
| 0 | 157 | 53.4 | 23.2 | 7.9 | 49.3 |
| 10 | 157 | 75.8 | 40.1 | 9.4 | 55.9 |
| 20 | 157 | 101.7 | 67.6 | 10.9 | 61.9 |
| 30 | 157 | 130.6 | 106.4 | 12.4 | 67.4 |
| 40 | 157 | 161.9 | 137.7 | 13.8 | 72.3 |
| 50 | 157 | 195.3 | 195.3 | 15.1 | 76.6 |
| 60 | 157 | 230.4 | 230.4 | 16.4 | 80.5 |
| 80 | 157 | 305.0 | 305.0 | 18.9 | 86.9 |
| 120 | 157 | 467.3 | 467.3 | 23.4 | 96.0 |

Note: the simulator's SDI at year 120 is about 568 (157 × (23.4/10)^1.515), above its own SDI_MAX of 305.9. Mortality is off in this run. The growth is therefore unbounded and not a credible stand trajectory past roughly year 40.

## Comparison table

"Age" uses the simulator's year as stand age, which is an assumption: the run starts at 53 ft²/ac, not a new stand. Comparisons that depend on this are marked.

| Quantity | Simulated | Measured / reference | Position | By how much |
|---|---|---|---|---|
| **Basal area, ft²/ac**, age ~50 | 195 (year 50) | Bartlett 1993 managed stand: 65 (age not given). Guide maximum hardwood: 130 (not measured). | **Above** | +130 vs guide max (+50%); +130 vs Bartlett |
| **Basal area**, age ~30 | 131 | Not available by age | No measured reference | – |
| **Trees per acre** | 157 (constant; mortality off) | No measured TPA by age in any opened source | No reference | – |
| **QMD, in** — equal age 49 | 15.0 | Table 17 model: 6.0 at 49 yr (model, not measured) | Above the model | +9.0 in (about 2.5×) |
| **QMD** — matched QMD 12 in | ~12.4 at year 30 | Table 17 model reaches 12.0 in at 114 yr | Above the model's timing | sim reaches 12 in about 84 years sooner under the equal-age assumption |
| **Sawtimber BA (≥10.5 in), ft²/ac**, age ~50 | 195 | Bartlett 1993: 48 (trees ≥11 in) | **Above** | +147 |
| **Stand height, ft** | 76.6 at year 50 | No measured height in any opened source | No reference | – |
| **Mean stand age** | Not an engine output | Not in any opened source as a stand statistic | No reference | – |

**Headline differences**

- Basal area: simulated stands are above the NRS-132 hardwood guide maximum (130 ft²/ac) by year 40 and reach 195 ft²/ac at year 50. The only measured managed value found (Bartlett 1993, 65 ft²/ac) is much lower, but its age is unknown. So this comparison is weak.
- Diameter growth: the simulator's QMD is far above the model Table 17 at equal age (15 vs 6 in at 49 years). Table 17 is itself a model, so this is a model-to-model disagreement, not a measured one.
- No measured TPA, height, or age-by-plot data were available, so those quantities have no comparison.

## Gaps and what would settle them

- FIA DataMart / EVALIDator state summaries (ME, NH, VT, MA, CT, RI, NY, PA) for TPA, BA, QMD, and height by forest type. This is the main missing source. A query-based approach is needed.
- Harvard Forest HF037 / HF127 and Hubbard Brook Watershed 6 (1965–2017) plot data, which would give measured stand states with age proxies.
- Leak & Gove 2008 and Leak 1996 full text (Bartlett stand tables). Snippets alone were not used.
- OCR of NE-RP-241 and NE-RP-683 (scanned) if they contain stand tables.
- The engine's default run has mortality OFF, so its age-50 numbers do not reflect the density-dependent mortality the engine is meant to include. A comparison with `densdep` or `vigor` on may change the result.

## CSV

`docs/research/published-stand-data.csv`: 6 rows (5 model rows from NRS-132 Table 17, 1 measured row from NRS-132 p.8). Two of its sources are cited via NRS-132 only. Model rows are labelled `model (simulation)` in `data_kind`; the measured row is labelled `measured (stand record)`.

No values were taken from search snippets. Blank cells are values the source does not report.

## Update: Solomon & Leak 1986, NE-578 (1986 simulation)

The 1986 report is *Simulated yields for managed northern hardwood stands*, USFS Res. Pap. NE-578 (Treesearch 21718, https://research.fs.usda.gov/treesearch/21718, PDF https://research.fs.usda.gov/download/treesearch/21718.pdf; text extracted with pdftotext, 28 pp.). It is the SIMTIM model output that NRS-132 Table 17 cites. **Model output, not measured.**

**Table 7 (no thinning, site index 60): residual basal area by age**

| Age (yr) | Residual BA (ft²/ac) |
|---|---|
| 30 | 91 |
| 49 | 102 |
| 67 | 107 |
| 87 | 110 |
| 114 | 113 |
| 157 | 116 |
| 196 | 118 |
| 230 | 119 |

Rows are in the CSV (data_kind `model (simulation)`). The mean-DBH column of Table 7 did not extract legibly; NRS-132 Table 17 gives mean DBH for the same stands (see above).

**Comparison with the simulator (default stand, mortality off).** Simulator BA is linearly interpolated between the 10-year outputs; the age is taken as the simulator year, which is an assumption (the run starts at 53 ft²/ac).

| Age (yr) | Simulated BA (ft²/ac) | NE-578 Table 7 (model) | Position | Difference |
|---|---|---|---|---|
| 30 | 131 | 91 | Above | +40 (+44%) |
| 49 | 192 | 102 | Above | +90 (+88%) |
| 67 | 256 | 107 | Above | +149 (+139%) |
| 87 | 332 | 110 | Above | +222 (+202%) |
| 114 | 442 | 113 | Above | +329 (+291%) |

The simulator is above the 1986 SIMTIM model at every age, and the gap widens with age. The 1986 model levels off near 110–120 ft²/ac by age 100 and stays there. The simulator keeps adding basal area, which fits the mortality-off run (SDI well above its own maximum). These are model-to-model differences, not measured ones.

**Extra note on the 1968 vs 1986 question.** The user noted the simulation was from 1986, not 1968. Searches found no 1968 report on this model. Its lineage is Solomon (1977, GTR NE-36, Treesearch 4020 — scanned PDF, no text layer, not readable here), then SIMTIM in Solomon & Leak 1986 (NE-578), then SIMSAP/SIMTIM user's guide Solomon & Hosmer 1987 (NE-606, Treesearch 21788, not yet opened).

## Gaps (updated)

- NE-36 (Solomon 1977) is a scanned image PDF with no text layer. Not read; any measured-plot validation in it is unverified.
- FIA state CSVs (NH, ME, VT, MA, CT, RI, NY, PA) are downloading to the session scratch folder. Not yet processed, so no FIA values are in the CSV yet.

## Update: FIA measured stands, New Hampshire (first measured comparison)

Source: USDA Forest Service FIA DataMart, NH state files `NH_COND.csv`, `NH_PLOT.csv`, `NH_TREE.csv` (https://apps.fs.usda.gov/fia/datamart/CSV/). **Measured plot data.** Processed with `analyze.py` (stdlib Python) in the session scratch folder. Method: latest cycle per plot; forest conditions with field-recorded stand age (COND_STATUS_CD=1, STDAGE>0). Stand metrics use live trees 5.0 in and up. TPA = sum of TPA_UNADJ; BA = 0.005454·DIA²·TPA_UNADJ summed; QMD from BA and TPA; saw BA = trees ≥10.5 in. Values are medians of conditions within age classes. CONDPROP is not weighted, and the figures are all forest types together. These rows are in the CSV with n conditions.

| Age class (yr) | Conditions (n) | TPA | BA (ft²/ac) | QMD (in) | Mean tree HT (ft) | Saw BA (ft²/ac) |
|---|---|---|---|---|---|---|
| 31–50 | 100 | 162 | 52 | 7.5 | 46 | 11 |
| 51–70 | 377 | 169 | 86 | 9.3 | 53 | 41 |
| 71–100 | 779 | 180 | 108 | 10.3 | 56 | 62 |
| 101–150 | 154 | 196 | 124 | 10.9 | 58 | 86 |

**Comparison with the simulator** (default stand, mortality off; simulator values read at the class midpoint, 60 and 90 yr, from the 10-year outputs; the age-as-year assumption applies):

| Quantity | Simulator at 60 yr | FIA 51–70 | Simulator at 90 yr | FIA 71–100 | Position |
|---|---|---|---|---|---|
| TPA | 157 | 169 | 157 | 180 | Simulator slightly below (−7% to −13%) |
| BA (ft²/ac) | 230 | 86 | 344 | 108 | Simulator above (+167%, +219%) |
| QMD (in) | 16.4 | 9.3 | 20.0 | 10.3 | Simulator above (+76%, +94%) |
| Mean HT (ft) | 80.5 | 53 | 89.6 | 56 | Simulator above (+52%, +60%); see caveat |
| Saw BA (ft²/ac) | 230 | 41 | 344 | 62 | Simulator above (+461%, +455%) |

Caveats: the simulator's mean HT is over all trees; the FIA mean is over trees 5 in and up (smaller trees pull the mean down). The FIA rows are a mix of all forest types in NH, while the simulator is a single northern hardwood mix at SI 60. The FIA stand age is a field estimate.

**Reading.** The measured NH stands have about the same TPA as the simulator (the simulator's constant 157 is close), but their BA and QMD are much lower. This is the key result of the first measured comparison: the simulator is not carrying the basal area or diameter that NH stands actually show at these ages. The gap is largest in saw BA and QMD. The simulator's unlimited basal area growth (no mortality) likely accounts for much of it. The model's SI-60 assumption could also be high for NH, but this needs checking with the site data.

## Gaps (updated, again)

- FIA for ME, VT, MA, CT, RI, NY, PA: downloading to the session scratch folder (ME_TREE was still in progress when this was written). The same script (`analyze.py <STATE>`) will process each one.
- NE-36 (Solomon 1977) has no text layer. Not read.
- NE-606 (Solomon & Hosmer 1987, Treesearch 21788) not yet opened.

## Update: FIA measured stands, all eight states

Same method as the NH section (see above), applied to ME, VT, MA, CT, RI, NY, PA and NH. Each state's medians are in the CSV, with the number of conditions. Medians are of conditions in the age class, all forest types together. Figures are rounded.

| State | 51–70 yr: TPA / BA / QMD / HT / saw BA | 71–100 yr: TPA / BA / QMD / HT / saw BA |
|---|---|---|
| ME | 174 / 70 / 8.3 / 47 / 22 | 180 / 85 / 9.1 / 50 / 38 |
| NH | 169 / 86 / 9.3 / 53 / 41 | 180 / 108 / 10.3 / 56 / 62 |
| VT | 174 / 84 / 9.3 / 54 / 39 | 156 / 102 / 10.8 / 58 / 68 |
| MA | 132 / 78 / 10.0 / 54 / 43 | 138 / 99 / 11.4 / 61 / 70 |
| CT | 120 / 68 / 10.5 / 59 / 42 | 116 / 86 / 11.5 / 64 / 61 |
| RI | 138 / 66 / 9.4 / 57 / 30 | 117 / 80 / 10.9 / 60 / 50 |
| NY | 150 / 82 / 9.8 / 57 / 45 | 150 / 98 / 10.8 / 60 / 64 |
| PA | 145 / 82 / 10.0 / 57 / 45 | 135 / 93 / 11.1 / 63 / 63 |

**Range across the eight states**
- 51–70 yr: TPA 120–174; BA 66–86; QMD 8.3–10.5 in; HT 47–59 ft; saw BA 22–45 ft²/ac.
- 71–100 yr: TPA 116–180; BA 80–108; QMD 9.1–11.5 in; HT 50–64 ft; saw BA 38–70 ft²/ac.

**Comparison with the simulator** (default stand, mortality off; simulator values at 60 and 90 yr, the age-as-year assumption applies)

| Quantity | Simulator at 60 yr | FIA 51–70 range | Simulator at 90 yr | FIA 71–100 range | Position |
|---|---|---|---|---|---|
| TPA | 157 | 120–174 | 157 | 116–180 | Inside both ranges |
| BA (ft²/ac) | 230 | 66–86 | 344 | 80–108 | Above both ranges, by 144–164 at 60 yr and 236–264 at 90 yr |
| QMD (in) | 16.4 | 8.3–10.5 | 20.0 | 9.1–11.5 | Above by about 6 in at 60 yr and 8.5 in at 90 yr |
| Mean HT (ft) | 80.5 | 47–59 | 89.6 | 50–64 | Above both ranges, by 21–34 ft at 60 yr and 26–40 ft at 90 yr (caveat in NH section) |
| Saw BA (ft²/ac) | 230 | 22–45 | 344 | 38–70 | Above both ranges, by 185–208 at 60 yr and 274–306 at 90 yr |

**Reading.** Trees per acre fall inside the measured range in every state. Basal area, QMD, height and sawtimber basal area are above every state's measured value at these ages. The simulator's gap is large in basal area and sawtimber, and its QMD is roughly 1.5–2 times the measured value. The mortality-off run probably accounts for much of this, since the simulator's SDI passes its own maximum well before year 120.

## Gaps (final)

- The eight FIA states are now in the CSV. Stand age is the field-recorded STDAGE, and stand values use trees 5 in and up. Conditions are not weighted by CONDPROP, and all forest types are pooled. Forest-type breakdowns are not done.
- NE-36 (Solomon 1977) has no text layer. Not read.
- NE-606 (Solomon & Hosmer 1987) is available (Treesearch 21788) but not read.
- The 1986 SIMTIM program is not publicly available. NE-578 says it is available on request.

## Update: site index curves digitized (NRS-132 Figure A-1)

Source: Leak, Yamasaki & Holleran 2014, NRS-132, Figure A-1 (PDF pages 48–49, printed pp. 44–45), which reproduces U.S. Forest Service 2008 site index curves. Data: `docs/research/ne-site-index-curves.csv` (82 rows).

Method: each panel was rendered at 150 dpi (`pdftoppm`) and calibrated from the axis tick positions. Dark curve pixels were read at fixed ages, matched top-down to the site index labels, and checked at age 50, where each curve should equal its label. Raw readings at age 50 agreed with the labels to within about 1 ft for beech, red maple, yellow birch, white ash, red spruce and black cherry.

- **Covered at age 50 and 90:** American beech (SI 30–110), red maple (SI 40–100), white ash (SI 30–110), red spruce (SI 30–70). Age 90 readings are within about ±2 ft.
- **Covered at age 50 only:** yellow birch and black cherry (the top curves end before age 90).
- **White pine (SI 40–80):** raw readings at age 50 were 4–10 ft above the labels, so a linear correction (slope 0.87) was fitted. Treat these values as uncertain. No age-90 values were extracted.
- **Sugar maple (SI 40–80, breast-height age):** age-50 check only. Readings matched the labels within 1.2 ft. Age-70 readings were near a gridline and are not used.

Relevance to the simulator: the engine uses one placeholder site index of 60 ft for every species (`SITE_INDEX_BASE`). The curves give height by species and site index, but the engine has no height-growth model that uses them.

## Update: Holleran's rules of thumb (expert statement, not measured)

Relayed by the user. Source: Robbo Holleran, co-author of NRS-132, personal communication, undated (as relayed by the user; simplified explanation). These are expert statements, not measured stand data. They are in `published-stand-data.csv` with `data_kind = expert statement`.

**Stated values**
- Age 10: about 10,000 trees per acre. Most trees 0.5 in DBH and 7 ft tall; some 3 in DBH and 15 ft tall.
- Age 20: typical DBH 4 in, with a few trees at 6 in.
- Diameter growth, good trees: about 0.2 in per year (a 0.1 in ring), up to double under ideal conditions or with fast-growing species.
- Height growth at steady state: "about 6 inches per year," faster when young.

No bell curve has been built. The statement gives a typical value and a few outliers, not a distribution, and a full curve would need a shape we don't have a source for. If you want a curve, it would be labelled as an assumption.

**Comparison with the simulator** (default stand, mortality off; the simulator's year is treated as age, as before)

| Quantity | Holleran (as relayed) | Simulator at year 10 |
|---|---|---|
| Trees per acre | ~10,000 | 157 |
| DBH (typical) | 0.5 in (most trees) | QMD 9.4 in |
| Height (typical) | 7 ft (most trees) | mean 56 ft |
| Diameter growth | 0.2 in/yr (good trees) | QMD 1.5 in per decade (about 0.15 in/yr) |
| Height growth | ~6 in/yr at steady state | 8 in/yr (49 to 56 ft over 10 years) |

**Reading.**
- Holleran describes a regeneration stand (10,000 trees per acre). The simulator starts from a closed-canopy stand at 53 ft²/ac with 157 trees per acre, so these values are not comparable. The engine's pasture mode (`pasture` with `establish`) would be the place to test a young stand, which is outside this brief.
- For diameter, the engine's rate (about 0.15 in/yr for QMD) is below Holleran's 0.2 in/yr. Both are the same order.
- For height, the engine's rate (about 8 in/yr at years 0–10) is above Holleran's 6 in/yr at steady state. Holleran said faster growth when young, so the gap is at least partly expected. The units are confirmed as inches per year.

## Update: NRS-132 appendix (reference tables)

The appendix (printed pp. 37–45) is mostly reference material for field work. Of these, only Table A-2 bears on the comparison. The others are for volume or weights, which the charts don't show.

- **Table A-2, basal area per tree by DBH (p.38):** 0.022 ft² at 2 in, 0.545 ft² at 10 in, 4.910 ft² at 30 in. These match 0.005454 × DBH² (for example 0.545 at 10 in), the constant the engine uses for basal area. The check confirms the simulator's basal area convention. It is not stand data and is not in the CSV.
- **Table A-1 (plot radius factors) and Table A-2 (stems per acre by basal area factor):** survey arithmetic only.
- **Tables A-3, A-4, A-5, A-6, A-7, A-8 (board-foot and cubic volume, bolts, sweep, stump, weights):** volume and product tables. The charts show no volume, so they are not used.
- **Figure A-1 (site index curves):** digitized; see the section above and `ne-site-index-curves.csv`.
- **Figure A-2 (revised white pine stocking guide for managed stands, Leak and Lamson 1999):** a management guide, not measured stand data. It is not digitized here.
- **Figure A-3 (soil texture):** not relevant to the comparison.

**Height rate (corrected).** The engine's mean height rises from 49.3 to 55.9 ft over years 0–10, which is 6.6 ft or about 79 in in 10 years, so about 8 in per year (7.9 in/yr). The user's view is that growth in years 0–10 should be higher than 8 in per year, since young trees grow faster than the steady-state figure. Holleran gave no number for the young phase, so this is the user's judgement, not a sourced value. The engine's starting stand is already 49 ft tall, so its years 0–10 are not the seedling phase Holleran described. The comparison with Holleran's rate is therefore not like-for-like, and the earlier "consistent with Holleran" note is withdrawn.

**Young-phase height growth (corrected again).** The user recalls Holleran giving young-phase growth in feet, about 1–2 or 2–3 ft per year (not confirmed; recorded in the CSV as a user recollection). That is far faster than the engine's 0.66 ft/yr (7.9 in/yr) over years 0–10. But Holleran's 7 ft at 10 years for most trees implies an average of only 0.7 ft/yr. A tree growing 2–3 ft/yr for 10 years would reach 20–30 ft, so the 1–3 ft/yr rate can't apply to the typical tree over the whole decade. It may describe the early years of faster trees, or the 15 ft trees. This needs checking with Holleran.

**Reconciled.** Holleran's statement that some trees are 15 ft tall at 10 years means those trees average 1.5 ft per year, inside the recalled 1–2 ft/yr range. The typical tree (7 ft at 10 years) averages 0.7 ft/yr. So the faster rate describes the faster trees, not the whole stand, and Holleran's figures are internally consistent. The engine's stand-mean rate (0.66 ft/yr over years 0–10) is closer to the typical tree than to the faster trees, but it starts from a stand already 49 ft tall, so it is still not the same phase.

## Update: successional role of sugar maple (qualitative; Holleran is a co-author of the source, so the source text is what counts)

Holleran's point, as relayed: fast early-growing species fill the early crown and then decline, so shade-tolerant species catch up. Sugar maple, because it is shade tolerant and germinates in shade, ends up dominating later stages much as hemlock does. That is why many New England sugar bushes are nearly pure sugar maple, not scattered maples among other species. Holleran's simplified version is recorded in the CSV as `expert statement`. It gives no values and is not used beyond what NRS-132 itself says.

**What NRS-132 says (the basis for this section):**
- Table 1 (NRS-132, "Silvical characteristics"): sugar maple is "moderately tolerant", slow to moderate early height growth, and has moderate-to-small sprouting. Hemlock and beech are "very tolerant", with very slow (hemlock) or slow (beech) early height growth. Paper birch and aspen are intolerant with fast early growth.
- Table 7 (NRS-132, species composition by tolerance group): after 10–15 years, the share of milacres stocked by tolerants (beech, sugar maple, hemlock, red spruce) is 43% after clearcutting, 62% after group/patch cutting and 92% after individual-tree selection. Intolerants (paper birch, aspen) fall from 38% to 1% across the same harvest types. Support for the succession pattern, not for sugar bush dominance.
- The text says regeneration "primarily tolerant species: beech (with some sugar maple)" in some stands. It does not describe sugar bushes.

**Where this differs from the engine.** The engine has sugar maple in shade class 1 ("tolerant") and hemlock in class 0 ("very tolerant"). That matches Table 1. Holleran's view puts sugar maple close to hemlock. Taking that view would mean moving sugar maple to class 0, which is an engine change, not a research one, and it departs from Table 1.

**What is not supported.** Nothing in the sources opened here addresses sugar bush composition, syrup production or the claim that sugar bushes are nearly pure sugar maple. The claim stays Holleran's, unverified.

## Update: NRS-132 Figure 2A, northern hardwood stocking guide (management guide, not measured)

Source: Leak, Yamasaki & Holleran 2014, NRS-132, Figure 2A (p.8 of the printed report; PDF page 12). A stocking guide for even-aged hardwood stands, drawn as basal area (ft²/ac) against trees per acre, with mean stand diameter lines. It is guidance, not a measured table. The vertices below are read by eye from the rendered figure and are approximate (about ±20 trees per acre and ±3 ft²/ac).

| Point | Trees per acre (approx.) | Basal area, ft²/ac (approx.) | Meaning |
|---|---|---|---|
| A (upper limit) | 1,050 | 92 | Upper stocking line meets the QMD 4 in line |
| B | ~625 | ~53 | B-line (minimum acceptable growing stock) |
| C | ~400 | ~35 | C-line (minimal residual density) |
| Top line, left end | ~100 | ~125 | Upper stocking line at QMD 16 in |

The figure also has a quality line at about 82 ft²/ac, running from ~400 to ~930 trees per acre, and mean stand diameter lines (4–16 in) crossing the chart.

**Comparison with the simulator.** The guide's upper line is about 123–125 ft²/ac at 100–160 trees per acre. The simulator at 157 trees per acre passes that line at about year 30 (131 ft²/ac, QMD 12.4 in). By year 50 it is at 195 ft²/ac, 65 ft²/ac above the guide's upper line at that density. The text of NRS-132 gives 130 ft²/ac as the maximum for hardwood stands, so the simulator is above the guide from about year 30. This is consistent with the BA comparisons above.

The mixed-wood guide (Figure 2B) is not digitized, since the simulator has no softwood-mixture mode.

## Update: NRS-132 appendix tables (captured to CSV)

Captured to `nrs132-appendix-tables.csv` (long format, 758 rows). Source: NRS-132 appendix, printed pp. 37–44 (PDF pages 42–52). Values are from the U.S. Forest Service 2008 tables that NRS-132 reproduces. Spot checks against the printed text matched (A-3 at 20 in: 92 to 500 board feet; A-8 beech: 4900, 4500, 55, 44).

| Table | Content | Rows | Status |
|---|---|---|---|
| A-1 | Plot radius factors by basal area factor | 5 | Complete |
| A-2 | Basal area per tree and stems/acre by DBH for BAF 5–80 | 150 (basal area + 5 BAFs × 30 DBH) | Complete |
| A-3 | Board feet by DBH and 16-ft log count | 190 | Complete |
| A-4 | Percent of board feet in 8-ft bolts by tree log height | 38 | Transcribed from the layout; check against the printed table |
| A-5 | Cubic feet inside bark by DBH and 8-ft bolt count | 93 | Complete (blank cells dropped) |
| A-6 | Sweep scale deduction (16-ft and 8-ft logs) | 210 | Complete; C = cull not stored as a value |
| A-7 | Stump d.i.b. vs DBH by species | 0 | Not captured. The text extract's blank cells are ambiguous; needs a visual read of the page |
| A-8 | Weights by species (green per cord, per MBF, per ft³; air-dry per ft³) | 72 | Complete |
| Fig. A-1 | Site index curves | see `ne-site-index-curves.csv` | Digitized earlier |
| Fig. A-2 | White pine stocking guide | 0 | Not digitized |

Relevance: Table A-2 supports the engine's basal-area constant (0.005454 × DBH²). Tables A-3, A-5 and A-6 are volume and product tables; the charts don't show volume, so they are for reference only. A-8 gives wood weights, which would be needed if the simulator ever reports biomass or weight.

## Update: species mix, live stems and recent removals (FIA, measured)

Source: USDA Forest Service FIA DataMart, eight northeastern state files, latest cycle per plot, trees 5 in and up. Output in `fia-species-dbh-northeast.csv` (72 rows: 18 species × 4 DBH classes, live TPA and cut TPA). Codes read as float (e.g. "318.0") and normalized.

Live stems (trees 5 in and up, eight states pooled, 3.65 million TPA summed across plots):

| Species | Share of live TPA | Share of cut TPA | Cut TPA as % of live TPA |
|---|---|---|---|
| Red maple | 17.4% | 14.6% | 1.6% |
| Sugar maple | 8.7% | 10.7% | 2.3% |
| Balsam fir | 7.8% | 1.7% | 0.4% |
| Eastern hemlock | 6.9% | 4.3% | 1.2% |
| American beech | 5.9% | 6.2% | 2.0% |
| Red spruce | 5.7% | 3.6% | 1.2% |
| Eastern white pine | 5.1% | 3.4% | 1.3% |
| Yellow birch | 4.2% | 2.3% | 1.0% |
| Northern red oak | 4.0% | 7.4% | 3.5% |
| Black cherry | 3.3% | 7.3% | 4.2% |
| Paper birch | 3.0% | 0.9% | 0.6% |
| White ash | 3.0% | 4.8% | 3.0% |
| White oak | 1.5% | 4.3% | 5.5% |
| Bigtooth aspen | 1.0% | 2.5% | 4.8% |
| Yellow-poplar | 0.4% | 1.1% | 4.9% |

Caveats:
- "Cut" is STATUSCD 3 (trees cut since the previous measurement, in the latest cycle). It is a removal share over one remeasurement interval, not an annual rate, and it is not a product-class split (sawlog, pulpwood or firewood). It also does not reflect whether a tree was sold.
- The cut-to-live ratio is a removal rate per stock, not a stand-level harvest rate, and it is not weighted by condition proportion.
- The species shares of cut trees are the closest measured evidence here to what gets harvested. They show black cherry, white oak and northern red oak removed well above their share of the standing stock, and balsam fir and paper birch removed well below it.

## Leads with no values captured (web search only)

- Timber Products Output Interactive Reporting Tool (Forest Service): residential fuelwood and removals by state, possibly by species. Not opened.
- New Hampshire Resource Update FS-615 (2020) and New York FS-778: product output and use. Not opened.
- Maine Legislature harvest and stumpage reports (lldc.mainelegislature.org, hd9757 series, 2008–2024): product and species mix from landowner reports. Not opened.
- A 1996 USDA Forest Service national assessment: Northeast product output fell from 2.2 to 1.8 billion cubic feet, mostly from fuelwood. Regional, old.

No firewood or product-class percentages by species were found in the sources opened, so none are used.

## Update: product classes and firewood (Maine and New Hampshire)

**Maine (Legislature harvest and stumpage reports, lldc.mainelegislature.org, hd9757 series):** the 2024 PDF (`hd9757_m2m348_2024.pdf`, 4.3 MB) is a scanned image with no text layer. It was not read. Nothing is used from it. OCR would be needed.

**New Hampshire (USDA Forest Service Resource Update FS-615, 2020, Sept 2025; https://research.fs.usda.gov/download/treesearch/69922.pdf):** read as text and page images, values in `nh-fs615-2020-product-output.csv`.
- Total roundwood production 76,161 MCF (p.1 text). About 40 primary wood-processing mills.
- Top 10 species total 73,673 MCF (p.2). White pine is the largest single species by a wide margin; its bar is about 45,000 MCF, read by eye (no label). Other top species (select red oaks, spruce, soft maple, hard maple, hemlock, true firs, yellow birch, other birch, beech) are smaller, read by eye only.
- Ownership of production: USDA Forest Service 12.8%, private 76.6%, other public 10.6% (p.2 labels).
- Mill residues 2020: bark 11,190 MCF, coarse 17,973 MCF, fines 7,586 MCF. Residue use: fiber 24%, fuel 26%, misc 51% (p.2 labels).

**Firewood is not separated.** The FS-615 charts code every roundwood product as "Miscellaneous", so this report gives no firewood or sawlog/pulpwood split for roundwood. The "fuel" share (26%) is of mill residue, not of roundwood, and it should not be read as firewood.

**Use for the simulator.** The only measured species evidence from this report is the top-10 species ranking by production (white pine first, then select red oaks and spruce), which matches the FIA removal pattern only loosely. No product-class percentages are available from the sources opened, so none are used in the comparison.

## Update: Maine 2024 stumpage (OCR, then read from page image)

Source: Maine Forest Service, *Stumpage Prices Paid to Maine Forest Landowners in 2024* (published 23 Dec 2025), summary page (PDF p.6). The PDF is scanned; OCR gave jumbled columns, so the values were read from the page image. Values in `maine-stumpage-2024.csv` (37 rows).

What it is: landowner stumpage prices by product and species (sawlogs per MBF, pulpwood per ton, firewood per cord, palletwood, veneer, studwood, boltwood, biomass), with the number of landowner reports behind each average. It is a price report, not a volume report.

Headline 2024 averages: firewood $27 per cord (664 reports; range $5–68); pulpwood mixed hardwood $7 per ton (1,077 reports); sawlogs red oak $293, sugar maple $251 and white pine $208 per MBF (559, 378 and 949 reports).

Limits for this comparison:
- The report gives prices and sample counts, not product shares or harvest volumes, so it cannot show what fraction of harvested wood goes to firewood or pulpwood.
- The number of reports is a sample count and does not weight species by volume.
- The earlier snippet about "percentage of pulpwood and sawlogs" describes a form field, not a table of shares, and is not used.
