# Northeastern US geology cross-section (west to east), for a fictitious island terrain generator

Status: research notes. **Partly verified (second pass).** Most primary sources could not be read: USGS Geolex, USGS mrdata, USGS open-file reports, the Vermont Geological Survey 1994 Port Henry report, and the Maine Geological Survey history page all returned HTTP 403; the Brace 1953 and Dennis 1964 Vermont bulletins exceeded the fetch size cap. What is verified is limited to search-result snippets and one Wikipedia article (both noted below). Anything marked **[bg]** comes from general geology knowledge and was not checked against a source. Treat **[bg]** items as hypotheses to confirm before a generator depends on them.

Third pass, read in Chrome from USGS and Maine pages (page text, not snippets):

- **USGS SIM 3184 unit database (mrdata.usgs.gov, Ratcliffe and others 2011):** Monkton Quartzite is Middle Cambrian; Winooski Dolostone is Middle Cambrian; Dunham Dolostone is Lower Cambrian; Cheshire Quartzite is Lower Cambrian; Shelburne Marble is **Lower Ordovician** (this resolves the conflict in the table; the Shelburne is Ordovician, not Cambrian). Monkton lithology per SIM 3184: reddish-brown pebbly sandstone, buff-weathering dolostone, dolomitic quartzite, so **Monkton is a quartzite-dolostone unit, not a marble**. All of these lie in the "Vermont Valley sequence and Middlebury synclinorium (above the Orwell and Champlain thrusts)".
- **Geolex, Monkton (Keith 1923):** named for Monkton, Addison County; "almost wholly quartzite"; upper part grades to dolomite below the Winooski; **Keith 1923 says Lower Cambrian fossils**, while SIM 3184 says Middle Cambrian. Unresolved age conflict, both recorded.
- **Geolex, Monkton (Thompson 1990, Glens Falls CUSMAP):** Middlebury synclinorium sequence, ascending: Dalton and Pinnacle (Late Proterozoic), Cheshire (Lower Cambrian), Rutland, Dunham and Winooski dolomites with minor Monkton quartzite (Lower and Middle Cambrian), Danby (Upper Cambrian). The shelf sequence is parautochthonous.
- **Geolex, Portland Arkose (Krynine 1950):** upper Newark Group in central Connecticut; red fluvial arkose, conglomerate, siltstone and shale; Late Triassic. Cornet 1977 (palynology) gives Late Triassic to Early Jurassic (Sinemurian to Toarcian) for the lower Portland, so the upper Portland may be Early Jurassic. Age is not settled.
- **Geolex, New Hampshire plutonic suite:** Devonian; type area Littleton and Moosilauke quadrangles, northwestern NH; subunits include the Concord and Bickford granites and the Kinsman and Bethlehem granodiorites.
- **Maine Geological Survey, Marvinney, Bedrock Geologic History of Maine (read in Chrome):** the last ice sheet depressed the crust up to 425 ft along coastal Maine, followed by marine transgression; Acadian orogeny in the Middle and Late Devonian (360–417 Ma), collision of the Avalon microcontinent with North America; most Maine rocks deformed; plutons mostly Late Silurian to Devonian (430–360 Ma). Ellsworth and coastal Ordovician-Silurian detail is in the page's coastal section, not yet read.

Verification summary for the Vermont marble band (second pass):

- **Location: partly verified.** A search snippet of Brace (1953) says the Rutland-area marble quarries (West Rutland) extend east over the main arch of the Green Mountains toward Sherburne and Plymouth. A 1933–34 Vermont state geologist report (snippet) says the marble belt continues south with an irregular course to near Wallingford, crosses to the east side of the valley, and cannot be recognized east of Danby. A rockhounding guide says the Danby quarries tap the same marble belt as Proctor.
- **Width: NOT verified.** No source read gave a width in km or miles. The Middlebury synclinorium's area (about 500 square miles) is from a 1994 Vermont Geological Survey report snippet; it is an area, not a belt width. The "few kilometres" figure in the layout section is **[bg]**.
- **Monkton Quartzite age:** Middle Cambrian per the USGS mapping snippet and per Wikipedia ("middle of the Cambrian period" fossils). A 1950 Fowler study (snippet) places it in the Lower Cambrian; the age assignment has changed. Lithology per Wikipedia: red ferruginous quartzite with buff and white quartzite, plus thick dolomite sections; type-area exposure at Redstone Quarry, South Burlington; between the Dunham Dolostone below and the Winooski Dolostone above.
- **Danby Formation age:** Upper Cambrian per USGS snippet. Lithology per USGS snippet: thin, light-grey vitreous quartzite beds and crossbedded sandy dolostone. Brace (1953) snippet describes it as thin-bedded grey dolomite, with about 200 ft of limy dolomite between Danby and the overlying calcite marbles. The 1950 Fowler study (snippet) says it crops out in a narrow belt.
- **Clarendon Springs:** Upper Cambrian per USGS snippet; it contains calcite marble within dolostone, beneath the Shelburne Marble. A hobbyist guide gives Lower Ordovician to Upper Cambrian for the Rutland belt units; this conflicts with the USGS snippet and is not resolved.

## Sources

Read as search-result snippets only (no full page text):

- USGS, Green Mountain / Rochester and Chittenden quadrangle reports (pubs.usgs.gov/of/1996/0032, pubs.usgs.gov/imap/2552) and Brace 1953, Rutland-area bulletin (anrweb.vt.gov/PubDocs/DEC/GEO/Bulletins/Brace_1953.pdf)
- USGS Glens Falls and Cavendish quadrangle descriptions; Fowler 1950, Castleton (anrweb.vt.gov/PubDocs/DEC/GEO/Bulletins/Fowler_1950.pdf)
- USGS Geolex Portland entry (ngmdb.usgs.gov/Geolex/UnitRefs/PortlandRefs_3380.html); CT DEEP Hartford South quadrangle report (portal.ct.gov/-/media/deep/geology/qr40pdf.pdf)
- NH Geological Survey Hillsboro quadrangle report (des.nh.gov, geo-045-062500-bbbm-hillsboro.pdf); USGS 2024 Woodstock quadrangle map (usgs.gov/maps/bedrock-geologic-map-woodstock-quadrangle-grafton-county-new-hampshire); Lyons et al. 1997 USGS bedrock map of New Hampshire
- Maine Geological Survey, Geologic History page (maine.gov/DACF/mgs/explore/bedrock/facts/geol-hist.htm); Penobscot Bay thesis (vtechworks.lib.vt.edu, "Polyphase deformation and metamorphism in the Penobscot Bay Area")

Second pass, read as page text: Wikipedia, Monkton Quartzite (https://en.wikipedia.org/wiki/Monkton_Quartzite). Tertiary source, used only for the Monkton's age and lithology.

Second pass, search snippets added: Brace 1953 and 1933–34 state geologist report (Rutland marble belt location); Fowler 1950; USGS Vermont unit descriptions for Monkton, Danby and Clarendon Springs; 1994 VGS Middlebury synclinorium report (area only); Maine Geological Survey history snippets (Ellsworth Schist and Castine Volcanics dated Middle Cambrian by a 2008 GSA Bulletin paper, which places the Ellsworth terrane within Ganderia).

Not read (403 or size cap): ngmdb.usgs.gov Geolex unit pages for Cheshire Quartzite, Monkton Formation, Portland Formation, Concord Granite / New Hampshire Plutonic Series; mrdata.usgs.gov unit pages (VTCAm;0 and Chittenden County); pubs.usgs.gov/of/1996/0032 and imap/2552 report PDFs; dec.vermont.gov Goldberg 1994 OFR; maine.gov geologic history page; Brace 1953 and Dennis 1964 bulletins (10 MB cap); Wikipedia Vermont marble and Danby Formation (404).

Not yet consulted: Vermont Geological Survey current bedrock map and marble-belt bulletins (Osberg 1952, Dennis 1964, Welby 1961, Stone 1926 Milton); Maine Geological Survey surficial geology pages; Connecticut Hartford basin guidebook (CT DEEP Guidebook 9, 2012).

## West-to-east table

Columns: unit; rock; age; weathering and erosion; typical relief and slope; soil parent material and drainage; soil pH and calcium tendency; forest relevance. Only the **Facts** column comes from the sources listed above. Everything else is **[bg]** unless marked.

| # | Unit (location) | Rock type | Age | Weathering / erosion | Relief and slope | Soil parent material, drainage | Soil pH, Ca tendency | Forest relevance |
|---|---|---|---|---|---|---|---|---|
| 1 | Adirondack core and craton edge (NY, west of the Hudson) | Grenville-age gneiss, anorthosite, granulite | ~1.0–1.1 Ga, Grenville [bg] | Hard, resistant crystalline rock; slow chemical weathering | High relief, steep ridges and lake basins [bg] | Thin till over bedrock; poorly drained basins, stony [bg] | Acidic; low calcium [bg] | Acidic, nutrient-poor; hemlock, spruce, northern hardwoods on thin soils [bg] |
| 2 | Paleozoic platform edge and Taconic allochthon (Hudson Valley to Taconic Range) | Ordovician carbonates (Trenton/Black River limestone) under Taconic slates, phyllites, greywackes thrust from the east | Ordovician, ~470–450 Ma [bg] | Carbonates dissolve readily; slates and phyllites split and weather to shaly soils | Moderate to high; ridges of Taconic rocks, valley floors of carbonate [bg] | Till over carbonate, fairly fertile; slate soils thin and droughty [bg] | Carbonate-derived soils near neutral to alkaline; slate-derived soils moderately acidic [bg] | Calcareous valley soils support sugar maple, basswood, ash; Taconic slopes mixed hardwoods [bg] |
| 3 | Green Mountain massif core (Vermont) | Middle Proterozoic gneiss (Mount Holly Complex and related basement) | Middle Proterozoic, ~1.0 Ga [search snippet, USGS Rochester quadrangle] | Hard gneiss; forms the high core | High relief, steep flanks; highest ridges of the Greens [bg] | Thin till, rocky; drainage variable [bg] | Acidic; low calcium [bg] | Spruce-fir and northern hardwood on high ground [bg] |
| 4 | Green Mountain basement cover: quartzite, schist, dolomite marble, calc-silicate (east flank of massif) | Interlayered quartzite, schist, dolomite marble and calc-silicate rocks overlying gneiss | Late Proterozoic to Cambrian [search snippet, USGS Chittenden quadrangle and Rochester quadrangle] | Quartzite very resistant (ridge-former); marble dissolves and forms valleys and notches [bg] | Quartzite ridges high; marble valleys low [bg] | Schist soils moderately fertile; marble soils deep and fertile [bg] | Quartzite soils acidic; marble and calc-silicate soils calcareous, pH near neutral to alkaline [bg] | Quartzite ridges carry oak, hemlock and birch; marble belt carries sugar maple, basswood, ash [bg] |
| 5 | Cheshire Quartzite (western Green Mountains, Vermont) | Lower Cambrian quartzite (lower argillaceous or feldspathic unit; upper massive orthoquartzite) | Lower Cambrian [search snippet, USGS Glens Falls quadrangle and Vermont study] | Very resistant; kaolinitized quartzite at top [search snippet] | Ridges [bg] | Thin, sandy, rocky soils; well drained [bg] | Acidic, low calcium [bg] | Oak, pine, hemlock on sandy soils [bg] |
| 6 | Cambrian marble and dolomite belt (Vermont marble belt, West Rutland to Danby and Wallingford; location partly verified, width NOT verified) | Dolomite and calcite marble (Danby dolomite and Clarendon Springs marble within dolostone, beneath Shelburne Marble) | Upper Cambrian for Danby and Clarendon Springs [USGS snippets]; Monkton Quartzite Middle Cambrian [Wikipedia, USGS snippet] | Dissolves readily; karst-like features and valleys; deep residual soils [bg] | Low to moderate; valley floors and lower slopes [bg] | Residual soils from marble, with glacial till mixing; well drained to moderately well drained [bg] | Calcareous to neutral; high calcium, high magnesium in dolomite [bg] | Nutrient-rich; sugar maple, basswood, white ash, bur oak, understory of herbs such as trillium and bloodroot and shrubs such as hobblebush [bg] |
| 7 | Ordovician calcitic marble and limestone (Shelburne Marble, Orwell, Whipple, Champlain valley) | Calcitic marble and limestone, with Hortonville slate interbedded | Ordovician [search snippet, Fowler 1950 and USGS Champlain valley] | Dissolves readily | Valleys; low relief [bg] | Calcareous loam; drainage varies with till [bg] | Calcareous; high calcium [bg] | Sugar maple, basswood, ash, rich understory [bg] |
| 8 | Taconic and Ordovician slate, phyllite (eastern Vermont, Middlebury synclinorium east limb) | Slate, phyllite, schist | Ordovician [bg] | Splits along cleavage; weathers to shaly soils | Moderate; ridges and valleys [bg] | Shallow to moderate stony till [bg] | Mildly acidic to near neutral [bg] | Mixed hardwoods, hemlock [bg] |
| 9 | Connecticut Valley lowland, Triassic-Jurassic Newark rift (Hartford and Deerfield basins) | Red sandstone, arkose, conglomerate, siltstone, shale (Portland Formation, East Berlin and Shuttle Meadow units) and basalt flows (Holyoke and Hampden basalts) | Late Triassic to Early Jurassic [search snippets, USGS Geolex and CT DEEP] | Sandstone erodes to sandy soils; basalt forms ridges (traprock ridges) that resist erosion | Low valley floor; traprock ridges up to a few hundred metres [bg] | Lake clays from Glacial Lake Hitchcock over sandstone; sandy outwash; poorly drained clay flats [bg] | Sandstone soils acidic; basalt-derived soils more calcium- and magnesium-rich [bg] | Valley floor farmland and oak-pine; basalt ridge oak and sugar maple [bg] |
| 10 | New Hampshire metasedimentary belt: Littleton Formation, Rangeley and Perry Mountain Formations | Schist, metagreywacke, quartzite, calc-silicate in Central Maine trough | Silurian to Devonian [search snippet, USGS Woodstock quadrangle; Littleton type area Late Devonian [search snippet]] | Schists split and weather to thin soils | Moderate to steep [bg] | Thin, stony glacial till over schist; well drained on slopes [bg] | Acidic; low calcium [bg] | Northern hardwoods, spruce-fir on high ground; hemlock on slopes [bg] |
| 11 | Acadian plutons (New Hampshire Plutonic Series, Concord Granite, Kinsman granodiorite) | Granite, granodiorite | Devonian (~407 Ma for some plutons; Concord Granite possibly Late Devonian or Mississippian, age contested) [search snippets] | Granite resists weathering; forms bald ridges and domes; rounded boulders | Steep domes and hills (for example Mount Moosilauke area) [bg] | Thin, rocky, sandy till over granite; well drained [bg] | Strongly acidic; very low calcium [bg] | Oak, pine, spruce on thin soils; poor site [bg] |
| 12 | Central Maine and coastal metamorphic belt (Ellsworth Schist, Penobscot Bay inlier, Liberty-Orrington anticline) | Mica schist, metasedimentary rock, granite plutons (Stricklen Ridge granite ~412 Ma) | Ordovician to Devonian; Acadian metamorphism and plutonism ~410–400 Ma [search snippets] | Schist splits; granite resists; islands of bare rock | Low to moderate; coastal islands, drumlin-like ridges [bg] | Thin till, ledge-rich; marine clay (Presumpscot-type) in coastal lowlands [bg] | Acidic to near neutral; calcium low except where calc-silicate bands occur [bg] | Spruce, fir, white pine, birch and red spruce on thin soils; coastal heath [bg] |
| 13 | Coastal lowland and islands (Penobscot Bay coast, glacial and marine surface) | Surface cover over belt 12 | Quaternary | Glacial scour removed soil; marine clays deposited after deglaciation | Flat to gently rolling coastal plain; islands | Marine clay and sand; thin till on ledges; poorly drained flats | Variable; can be mildly calcareous where shells or marine carbonates occur [bg] | Spruce-fir and white pine; little continuous soil |

## Glacial and post-glacial history (for the surface layer)

- Laurentide ice sheet covered the whole area and scoured ledges and removed soil in many places (Maine Geological Survey text, not read in full). Ice flow was generally southeast [bg]. Most of the area has till, not sorted sediment, as the main surface material [bg].
- Glacial Lake Hitchcock and related lakes filled the Connecticut valley; their clays and silts overlie Triassic-Jurassic sandstone [bg]. The Champlain Sea covered the Champlain valley lowlands after deglaciation; marine clays are present there [bg].
- The last ice sheet depressed the crust up to about 425 feet along coastal Maine, and marine transgression followed recession (Maine Geological Survey timeline, search snippet). Post-glacial rebound and marine clays (Presumpscot-type) sit on the coastal lowlands [bg].
- Outwash and kame deposits occur in valleys of Vermont and New Hampshire; they are sandy and well drained [bg].

## Plate-tectonic-style layout: belts, roughly north-south

The generator should lay out the belts as stacked north-south strips, with the island's west edge as the craton and the east edge as the Maine coast. This is a schematic, not a geographically exact map, because the real belts trend northeast in Vermont and New Hampshire and bend in Maine.

1. **Craton / platform (west edge).** Crystalline gneiss basement with a carbonate platform margin. Hard, acidic on the high ground; calcareous in the valleys.
2. **Taconic allochthon.** A thrust-stacked slate and phyllite belt, thin, lying over carbonates. Narrow in the layout.
3. **Green Mountain belt.** A gneiss core (ridge), flanked by quartzite ridges and a central calcareous marble valley. The marble band is the most important fertility stripe on the island. Keep it a few kilometres wide and continuous along the strike, with marble valleys between quartzite ridges.
4. **Connecticut Valley rift.** A low lowland with red sandstone and basalt traprock ridges. Lower relief, sandy and clayey soils.
5. **New Hampshire metasedimentary and pluton belt.** Schist and metagreywacke, with granite plutons that stand as domes. The granite domes are the highest relief in this belt; acidic soils everywhere.
6. **Maine coastal metamorphic belt.** Mica schist and granite with ledge-dominated surfaces, marine clays in the lowlands, and islands at the east edge.

## Parameters a procedural generator needs

- **Rock hardness (0–1).** Quartzite and granite high; gneiss high; schist and slate medium-low; carbonates low; sandstone medium-low; basalt high.
- **Calcareousness (0–1, drives pH and calcium).** Marble and carbonate high; calc-silicate medium; basalt medium; schist and granite low; quartzite very low.
- **Fertility (0–1).** Marble and carbonate-derived soils high; basalt medium-high; lake clay medium; till over schist medium-low; quartzite and granite low.
- **Slope and relief.** Peak relief from hardness; valley floor from solubility (marble, carbonate) and rift subsidence (Connecticut valley).
- **Drainage class.** Derived from surface material: outwash well drained; lake clay and marine clay poorly drained; till moderately drained; ledge exposed.
- **Surface cover depth.** Thick on marble valleys and lake plains; thin or absent on granite domes and coastal ledges.

These are for a generator; the forest silviculture session should map them to species through the USDA guide.

## Crossing the layers: site classes, not single bands

Each band differs in more than rock. Bedrock, soil parent material, drainage, slope and tree growth all change from one band to the next, and they change in combination. A marble valley on till with good drainage is not the same site as a marble valley on lake clay with poor drainage, even though both sit on the same bedrock. The generator should therefore assign each cell a **site class** built from several inputs, not a single band label:

- **Bedrock** (hardness, calcareousness): sets the base pH, calcium, and weathering rate.
- **Surficial material** (till, outwash, lake clay, marine clay, thin ledge): sets texture, water-holding and depth.
- **Drainage class** (well, moderately well, somewhat poorly, poorly drained): decided by the surficial material and the slope position; it modifies the effect of the bedrock. Poorly drained soils on marble can be as acid and as nutrient-poor as well-drained soils on granite, because waterlogging and organic accumulation override the rock.
- **Slope and aspect**: move water and soil, and set the local temperature and moisture.
- **Tree growth class**: a result of the four inputs above, not an input. The silviculture session should supply the growth response for each class from the USDA guide (gtr_nrs132).

A practical rule for the generator: compute the site class from the four inputs first, then look up species composition and growth in that class. The band names are labels for where the inputs usually fall together; they are not the inputs.

**Status:** this is a design proposal from the notes. The checks below now give sourced support for parts of it; the rest stays **[bg]**.

**Checks against sources (third pass):**

- **Calcareous till, well drained (NRCS Stockbridge series, soilseries.sc.egov.usda.gov/OSD_Docs/S/STOCKBRIDGE.html):** very deep, well drained, formed in loamy calcareous till with weathered limestone fragments. Surface moderately acid, subsoil neutral, lower C moderately alkaline. Mapped in NY and VT as well as CT and MA. This is the rich-site class the rule above predicts: calcareous parent material plus good drainage.
- **Shallow calcareous soil over limestone (NRCS Benson series, soilseries.sc.egov.usda.gov/OSD_Docs/B/BENSON.html; VT, ME, NY, PA):** shallow, 10–20 in to limestone or calcareous shale, somewhat excessively to excessively drained, rock fragments 35–70 %. Calcareous lower horizon, but drought-prone. This shows that a marble or limestone band does not guarantee a rich forest: drainage and depth can cancel the calcium.
- **Drainage and forest outcome (USDA gtr_nrs132, as summarised in docs/research/ne-northern-hardwood-silviculture.md in the shared worktree, from the silviculture session):** the guide's richness order is calcareous tills > enriched granite or schist with organic accumulation > northern hardwood tills > sandy or hardpan tills > shallow or wet soils. Sugar maple and white ash dominate regeneration on calcareous or enriched sites (p.17). Maximum tree size by soil class (Table 19) and basal area by drainage class (Table 11) are in that summary. **Limit:** those tables are from granitic-till plots in the White Mountains (NH), not Vermont marble, so they support the ordering but not the numbers for the marble band.
- **Still [bg]:** the marble-plus-poor-drainage case (an acid, nutrient-poor outcome) and any drainage-class numbers for Vermont marble valleys. No Vermont marble-valley soil series was checked.

## What I could not verify

- Any full USGS Geolex unit entry (Cheshire, Monkton, Portland, Concord Granite, New Hampshire). All returned 403.
- The Maine Geological Survey geologic history page. Returned 403.
- **Vermont marble belt width (user's figure, not source-checked):** about 800 ft (about 240 m) across, per the project owner's own knowledge. The band is compressed and folded: it is absent in some places and wider in others, so treat 800 ft as a typical value, not a fixed width. A generator should model it as a discontinuous, folded layer with pinch-outs and thickened hinges.
- **Source status of the width:** not confirmed from any source read. The USGS SIM 3184 map (Ratcliffe and others, 2011, 1:100,000; `SIM3184_3_front_print.pdf`, downloaded this session) can settle it. The map sheet is readable at 100 dpi; its correlation chart places the Cambrian carbonate units (`€w`, `€d`, `€sp`) in the Vermont valley and Middlebury synclinorium column. The scale-bar measurement is not yet done.
- Earlier note, now superseded for width only: no readable source gave a width. The Brace 1953 and Dennis 1964 bulletins exceeded the fetch size cap; the USGS reports and the Vermont 1994 Port Henry report returned 403. The "few kilometres" figure in the layout section is **[bg]**.
- **Shelburne Marble age: NOT resolved.** The table says Ordovician; the search snippet and hobbyist guide disagree on Lower Ordovician versus Upper Cambrian for the marble-bearing units.
- **Monkton and Danby ages: partly verified** (see the verification summary above). Monkton rests on Wikipedia plus a USGS snippet; Danby on USGS and Brace snippets. Neither age is confirmed from a page read in full.
- **Shelburne Marble lithology and thickness:** not verified.
- The Concord Granite age: sources disagree (Late Devonian? Mississippian? Rb-Sr 359 or 330 Ma? U/Pb monazite ~375 Ma). Unresolved.
- Whether the Portland Arch exists as a named feature. Search returned nothing on it; do not use it without a source.
- Species-to-soil associations in the forest column. Marked **[bg]**; these belong to the silviculture session and should be checked against the USDA guide gtr_nrs132.
- Glacial scour detail along the Penobscot Bay coast. Not found in sources read.
- Connecticut Valley lake clay extents, Champlain Sea extent, and drainage classes. Marked **[bg]**.
