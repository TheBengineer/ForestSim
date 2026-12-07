# Northern hardwood silviculture: a model extracted from USDA NRS-132

**Source.** Leak, W.B., Yamasaki, M., and Holleran, R. 2014. *Silvicultural Guide for Northern Hardwoods in the Northeast.* USDA Forest Service, Northern Research Station, General Technical Report NRS-132. 46 printed pages (52 PDF pages). Retrieved from https://www.fs.usda.gov/nrs/pubs/gtr/gtr_nrs132.pdf and read in full.

**Conventions**
- `p.N` is the printed page number. The PDF page is the printed page plus 4 (the stocking chart, Figure 2, is printed p.8 = PDF p.12).
- Tables and figures are cited by number, e.g. `Table 21, p.27`.
- Anything marked **[interp]** is my construction or reading, not something the guide states. Everything else is the guide's own wording or numbers, paraphrased or copied.
- The guide omits economics (p.1), so there are no price, cost or revenue parameters here.
- Scope limits (p.1–2): the guide covers Northeast northern hardwoods (beech–birch–maple), mixed-wood and northern hardwood–oak stands. Most long-term data come from the Bartlett Experimental Forest in central New Hampshire on granitic soils (p.1).

---

## 0. Summary for the simulation

- The guide is **not a recipe**. It says so directly (p.26: "this is not intended as a 'recipe', but a silvicultural guide"). It also says that marking for vigour, quality, species and regeneration matters more than hitting stocking-chart numbers (p.23–24, p.25). A simulation that follows the guide "as closely as possible" should encode the **key on pp.26–29** as the stand-level decision, and the **marking rules in §4** as per-tree behaviour, with the residual-stocking numbers as bounds rather than targets.
- The key is a **stand-level decision** driven by three inventory figures: the share of plots with ≥50% basal area in mature/overmature/defective (MOD) trees (GROUPCUT), the MOD share of total stand basal area, and whether regeneration is desirable (p.26–29).
- **No landing, haul-road, truck, sawmill or mill guidance exists in this guide** (confirmed by full-text search). Harvest logistics are limited to access-trail layout, skid trails, machinery choice, snow-off/snow-on timing and BMPs (§6). The forest-products side has only product classes, grade classes and volume/weight tables (§6.3).

---

## 1. Species (Table 1, p.2; supplementary notes)

Table 1 gives the silvical columns. "Tolerance group" is from the footnote to Table 7 (p.10). "Dbh objective" is from Table 6 (p.9): the diameter at the peak of log-grade improvement (financial maturity), set by site.

| Species | Shade tolerance | Early height growth | Site requirement | Natural pruning | Good seed interval (yr) | Sprouting | Tolerance group (Table 7 fn) | Dbh objective, in (Table 6) | Regeneration pathway the guide links to it |
|---|---|---|---|---|---|---|---|---|---|
| Sugar maple | moderately tolerant | slow to moderate | high | poor to medium | 3–7 | moderate–small stumps | Tolerant | 18–24 (high site); 16–18 (moderate) | Dominant regeneration on rich sites under shelterwood (p.17) and single-tree selection on excellent sites (p.4); group openings favour it on calcareous/enriched soils (p.13–14). Long-lived, low sprouting, used as reserve (p.19). |
| American beech | very tolerant | slow | low | poor | 2–5 | moderate–small stumps; high root suckers | Tolerant | 16–18 (any site) | Dominates single-tree selection on mediocre sites (p.4; Table 8: 45% of saplings); also dominant on poorer sites under clearcut/shelterwood (p.17). Reduced by group/patch selection (p.12–13). Beech bark disease resistant clumps (p.32). |
| Yellow birch | intermediate | moderate | medium to high | medium | 2–3 | low | Intermediate | 18–24 (high); 16–18 (moderate) | Retained as seed source in low-density shelterwood (p.18); regenerates in patch cuts (Table 12, 5–45%); responds strongly to thinning (Table 15). |
| Paper birch | intolerant | fast | low | good | 2–3 | moderate–small stumps | Intolerant | 12–14 (any) | Early-successional; regenerates in clearcut (Table 12, 23%); removed by thinning from above (p.21); rotation 80–100 yr (p.23). |
| White ash | intermediate (more tolerant as seedling) | moderate | very high | good | 2–5 | moderate–high | Intermediate | 18–24 (high); 16–18 (moderate) | Regenerates under standard shelterwood on good/calcareous sites (p.17); low in clearcut (Table 12, 7%); responds to thinning (Table 15). |
| Red maple | intermediate | moderate | low | medium | 1 | high | Intermediate | 16–18 (any) | Sprouts heavily; competes with desired species after thinning (p.20–21); low share in clearcut/patch regeneration (Table 12). Rotation 80–100 yr (p.23). |
| Aspen | intolerant | very fast | low | good | 4–5 | high; root suckers | Intolerant | 12–14 (quaking aspen, p.9) | Reproduced by clearcut where ≥10% aspen supplies root suckers (p.17); "coppice with reserves" (p.17); rotation 40–60 yr (p.23). |
| Northern red oak | intermediate | moderate | medium | medium | 3–5 | high | (not in Table 7 groups) | 16–18 (moderate); 18–24 (high) | Dedicated oak regeneration procedure (p.20): see §5.6. If stand is >50% oak, use the oak guide (p.20). |
| Black cherry | intermediate | fast | low | good | 1–5 | high | (not in groups) | not in Table 6 | Appears only in Table 1 and in the list of "longer-lived species of appreciable value" (p.21). **No regeneration pathway given** (see §9). |
| Red spruce | tolerant | very slow | low | poor | 3–8 | none | Tolerant | 12–16 (any) | Mixed-wood component (p.3, p.25); released from advance regeneration by overstory removal (p.25). |
| Eastern hemlock | very tolerant | very slow | low | poor | 2–4 | none | Tolerant | 18–24 (any) | Mixed-wood component (p.3, p.25); increased from 3% to 15% of volume in a 50-year single-tree selection stand (Table 9). |
| Eastern white pine | intermediate | moderate | low | poor | 3–10 | none | (not in groups) | not in Table 6 | If pine is the featured species, use the white pine guide (Lancaster and Leak 1978), then switch to the hardwood guide when hardwoods exceed 50% of stocking (p.3). Stocking chart: Figure A-2 (image, not extracted). |

**Other species named in the guide (no Table 1 row):**
- **Striped maple:** 13% of saplings under single-tree selection (Table 8, p.10); 31% of regeneration in a low-density shelterwood (Table 12, p.15). The guide cites Nyland et al. 2006 on it as an interference species (p.13, p.31).
- **Pin cherry:** 46% of regeneration after clearcut (Table 12); drops out of canopy as stand ages; natural branch shedding can improve desired species (p.15).
- **Balsam fir:** economically mature at 12–14 in (p.9).
- **Basswood:** listed with sugar maple and white ash on calcareous sites (Table 2, p.3).
- **Hobblebush:** listed as an interference species (Nyland et al. 2006, p.31).

**Tolerance groups** (Table 7 footnote, p.10): Tolerants = beech, sugar maple, hemlock, red spruce. Intermediates = yellow birch, white ash, red maple. Intolerants = paper birch, aspen. Table 21 uses these three groups for regeneration outcomes.

---

## 2. Forest types, site classes and stand structure

### 2.1 Forest types (Table 2, p.3)

| Forest type | Characteristic species | Bedrock | Soils |
|---|---|---|---|
| Sugar maple–ash | sugar maple, white ash, basswood | calcareous | well- or moderately well-drained tills |
| (Sugar maple–ash, enriched) | sugar maple, white ash | granite, schist | enriched (organic accumulation at base of slopes/terraces) |
| Northern hardwood | beech, sugar maple, yellow birch | granite, schist | well- to moderately well-drained tills |
| Beech–red maple | beech, red maple | granite, schist | sandy, loose tills |
| Mixed-wood | hemlock, red spruce, white pine, yellow birch, red maple | any | shallow bedrock; moderately/poorly drained basal till or sediments; abandoned pasture/cropland |
| Oak with mixed pine–hardwood | northern red oak, white pine, red maple | any; often agricultural history | sandy tills, outwash especially |

Past disturbance can make the table's associations variable (p.3).

### 2.2 Site classes

The guide does not define a numbered site-class system. It gives two soil-class sets, each with its own response data:

- **Soil/site class, maximum tree size** (Table 19, p.24; largest tree per plot at stand age 100, granitic till, White Mountains; values in inches): *Enriched*: yellow birch 17.3, sugar maple 19.6, white ash 21.1. *Sandy till*: beech 15.2, yellow birch 14.2, sugar maple 12.5, red maple 13.4, paper birch 15.4, white ash 16.8, hemlock 13.3. *Sandy sediments*: beech 14.8, red maple 17.0, paper birch 13.6. *Silty sediment*: beech 12.0, yellow birch 12.6, red maple 16.9, hemlock 22.2. *Dry hardpan*: beech 12.5, yellow birch 12.0, sugar maple 9.6, red maple 14.6, paper birch 13.8. *Wet hardpan*: beech 9.8, yellow birch 11.2, sugar maple 9.4, red maple 16.8, paper birch 14.3, white ash 16.0, red spruce 14.8, hemlock 18.6. *Poorly drained*: red spruce 13.6.
- **Soil/site class, biomass and basal-area growth** (Table 20, p.25; mean annual growth per acre in 60–70-year-old even-aged stands, trees ≥4.5 in): *Enriched* 2,916 lb biomass, 2.67 ft² BA; *Fine till* 2,162 lb, 1.77 ft²; *Sandy till* 2,198 lb, 2.31 ft²; *Dry hardpan* 2,263 lb, 2.31 ft²; *Shallow/loose rock* 2,129 lb, 2.54 ft². The guide notes enriched is the only class with clearly higher annual biomass increase (p.24–25).
- **Drainage class** (Table 11, p.13): well-drained groups had beech 26%, yellow birch 15%, sugar maple 11%, red maple 14%, paper birch 26%, white ash 2%, hemlock 5% (basal area). Moderately drained: beech 16%, yellow birch 15%, sugar maple 31%, red maple 5%, paper birch 19%, white ash 11%, hemlock 2%.
- **Texture** (Figure A-3, p.46): textural triangle for soils; not extracted (image). Sandy tills are described as loose, low-nutrient sites (p.3).
- **Aspect:** the only aspect statement is that oak is more abundant on "south- to west-facing sites" (p.20). **No aspect-based class is given.** Calcareous vs non-calcareous bedrock is the main site distinction in the text (p.3).

**Richness ranking used in the text** [interp from p.3 and p.23]: calcareous tills (richest) > enriched granite/schist with organic accumulation > northern hardwood tills > sandy/loose tills and hardpan > shallow or very wet soils.

### 2.3 Stand structure (p.4, p.2)

- **Stand** (p.2): "an area of fairly uniform site, type, and age/size class distribution that can be reasonably treated as a silvicultural unit." Small ownerships: 5–10 acres. Large industrial properties: several hundred acres.
- **Uneven-aged** (p.4): single-tree selection and group selection. At least three age classes; relatively high canopy maintained over most of the stand; harvests at regular intervals (the cutting cycle).
- **Even-aged** (p.4): one or two primary age classes, from clearcutting, patch clearcuts (2–10 acres), or any shelterwood approach. Harvest at rotation age.
- **Two-aged / hybrid** (p.4, p.19): "alternative or hybrid systems" that result in essentially two age classes. Deferred shelterwood (p.19) is the main example.
- **Mixed-wood** (p.3, p.25): 25–65% softwood (hemlock, spruce, fir, pine) with hardwoods.
- **Rehabilitation / microstands** (p.29): heterogeneous mixtures without recognisable uniform stands, handled acre by acre (§5.8).

---

## 3. Stand types, target stocking and diameter structure

### 3.1 Stocking guides (Figure 2, p.8)

The guide's stocking guide has **four lines** on a basal-area (ft²/ac) by trees-per-acre plot, with mean stand diameter labels:
- **A-line:** upper bound. Hardwood chart runs from about 125 ft² at very low density, falling to about 90 ft² at roughly 1,000 trees/ac (4-in mean diameter).
- **B-line:** the level at which stands are considered fully stocked. Hardwood chart: about 65 ft² at low density down to about 55 ft² at about 600 trees/ac.
- **C-line:** the "best estimate of minimal residual density" (p.23). Hardwood chart: about 50 ft² at very low density to about 35 ft² at about 400 trees/ac.
- **Quality line:** dashed line at about 80 ft² (p.23, p.8): "fairly high densities should be maintained in young stands to ensure natural shedding of live branches."

Figure values above were read by eye from the rendered figure and are approximate (±5–10 ft²).

**Mixed-wood chart (Figure 2B, p.8):** about 180 ft² maximum; B-line about 85 ft² at about 900 trees/ac; C-line about 52 ft² at about 770 trees/ac; A-line about 100 ft² at 1,150 trees/ac. The text says the mixed-wood chart lies about 50–60 ft² above the hardwood chart (p.23).

**Stocking-chart rules in the text:**
- "Stands below the B-line will appear understocked and will begin to develop a dense understory" (p.23).
- "If the trees are vigorous, 10 years of growth should bring the stand to the B-line" (p.23).
- "Stands that contain acceptable growing stock below the C-line may not be worth maintaining over a full rotation" (p.23).
- Hardwood growth "may be high at levels well below the B-line"; softwood growth "may be maximized at well above the guide recommendations" (p.23).

### 3.2 Residual basal area and diameter structure by stand type

| Stand type / method | Residual basal area (ft²/ac) | Sawtimber share guidance | Diameter/structure guidance | Source |
|---|---|---|---|---|
| Single-tree selection (hardwood) | 60–80 total | ≥25 ft² in sawtimber (>10.5 in); up to 50–60 on good sites | Sigmoid distribution with abundant small sawtimber; sawtimber BA decline in largest trees is expected | p.5, p.8–9, Table 21 |
| Single-tree selection (good sites) | ~80 total | 50–60 ft² in sawtimber | — | p.5 |
| Single-tree selection, growth ceiling | ~100 total = slowing growth | — | Cut before 100 ft² | p.10 |
| Group/patch selection | 60–80 between groups/patches | — | Groups of mature/defective trees; uneven-aged | Table 21, p.27 |
| Clearcut | ~0 (reserve patches; see §5.3) | — | — | Table 21, p.15 |
| Overstory removal | 0–10 | — | — | Table 21, p.27 |
| Standard shelterwood | 50–80 (seed cut 60–80, sometimes 40–60) | mature trees in main canopy | — | p.17, Table 21 |
| Low-density shelterwood | 20–40 | mature overstory | — | p.18, Table 21 |
| Deferred shelterwood | 20–40 overstory AGS | — | Overstory held >20% of rotation | p.19, Table 21 |
| Irregular shelterwood | 20–40, irregular spacing | — | Non-uniform overstory density | Table 21, p.18 |
| Oak regeneration (light shelterwood from below) | 80–100 | oak seed trees, well spaced | — | p.20 |
| Commercial thinning | Stocking-chart values; ~70–80 ft² AGS at Fig. 9 | — | — | p.21–22 |
| Mixed-wood (any method) | Raise hardwood guideline by up to 50%: 60–80 becomes ~90–120 ft² (the guide's example: 100–120); chart maximum ~180 ft² | — | — | p.8, p.23 |

**Diameter-class structure** (p.5, p.8):
- The **older guides** used a reverse-J distribution with a constant quotient between successive dbh classes (q-factor). The example given is q = 1.5, which gives ~30 ft² poletimber, ~20 ft² small sawtimber and ~20 ft² ≥16-in trees after harvest (p.5). The 2014 guide says this is "difficult for field application" and does not use it (p.9).
- **Current guidance:** a more efficient structure is "somewhat sigmoid with an abundance of small sawtimber, producing high rates of value growth, and a decline in larger sawtimber due to harvesting of mature trees" (p.8). Structure across size classes matters more than a particular distribution (p.8).
- Bartlett example under management since 1952 (three harvests): residual BA 17 ft² poletimber (5–10 in), 34 ft² small sawtimber (11–17 in), 14 ft² large sawtimber (≥18 in), total 65 ft² (p.8).
- **Marking in poletimber sizes** should be restricted to trees with low value potential; removing quality small trees to meet a stocking goal reduces sawtimber ingrowth (p.8).

**Size classes used** (inconsistent across tables; see §9): Table 5 uses poletimber 4.5–10.5 in and sawtimber >10.5 in. The p.8 example uses 5–10 in, 11–17 in and ≥18 in. Table 8 uses saplings 2–4 in.

### 3.3 Stand growth and yield parameters

- **Single-tree selection growth** (Table 5, p.7; 25-year annual net growth, beech–red maple sandy till): at 60 ft² residual and 30% in sawtimber, total 1.81 ft²/ac/yr; at 60 ft² and 45%, 2.26; at 60 ft² and 60%, 1.98; at 80 ft² and 30%, 1.60; at 80 ft² and 45%, 1.55; at 80 ft² and 60%, 1.38; at 100 ft² and 60%, 1.20. Poletimber growth is much higher at 60 than at 80 ft² (p.7–8).
- **Net annual growth** at 60–80 ft² is 1.5–2.0 ft²/ac, i.e. ~40–50 ft³ or about half a cord. Sawtimber alone is 0.6–0.7 ft²/ac, 15–25 ft³, 100–125 bf (gross) (p.10).
- **Yield per entry** at a 15-year cycle: 7–8 cords/ac, including some 1,500–2,000 bf/ac (p.10).
- **Yields at site index 60** (Table 17, p.24; Solomon and Leak 1986 simulation): Unthinned: 1,547 ft³ at 49 yr (mean dbh 6 in); 1,924 ft³ / 3,560 bf at 67 yr (8 in); 2,311 ft³ / 6,640 bf at 87 yr (10 in); 2,700 ft³ / 9,783 bf at 114 yr (12 in); 3,102 ft³ / 13,048 bf at 157 yr (14 in). Thinned (to ~70 ft²): cumulative removals plus standing volume are tabulated by age (see Table 17 for all rows).
- **Mean annual increment** (Table 18, p.24): Unthinned: 32 ft³ at 49 yr; 29 ft³ at 67 yr; 27 ft³ at 87 yr; 24 ft³ at 114 yr; 20 ft³ at 157 yr. Thinned: 35 ft³ at 48 yr; 40 at 61 yr; 44 at 72 yr; 47 at 83 yr; 49 at 95 yr; 47 at 107 yr; 46 at 119 yr (bf MAI also tabulated).
- Unthinned MAI peaks at ages 50–70 (~30 ft³/ac). Managed MAI peaks at about 95 years (~50 ft³/ac) (p.23).
- Managed board-foot growth: about 150 bf/ac/yr at ages 107–119 (p.23).
- **Diameter growth, young sawtimber** (Table 16, p.22; 25-year period; thinned to 60 vs 100 ft²): beech 0.14 vs 0.11 in/yr; yellow birch 0.05 vs 0.04; paper birch 0.10 vs 0.06; red maple 0.12 vs 0.10; hemlock 0.20 vs 0.19.
- **Diameter growth after thinning at 75 years** (Table 15, p.22; thinned to 70 ft²): beech 0.17 vs 0.16 unthinned; yellow birch 0.13 vs 0.06; sugar maple 0.20 vs 0.17; red maple 0.19 vs 0.19; white ash 0.17 vs 0.13 (in/yr).
- **Precommercial thinning response** (Table 14, p.21; 5 years, 25-year-old stand): crop-tree basal-area growth 3.2 (heavy), 2.7 (light), 2.7 (species removal), 2.1 (control) ft²/ac/yr; crop-tree dbh growth 0.18, 0.15, 0.15 and 0.11 in/yr.
- **Maturity and rotation:** see §5.7 and §8.

---

## 4. Marking rules

### 4.1 Classes the guide uses for each tree

- **Acceptable growing stock (AGS)** (p.9): "trees that have log potential now, or in the future, and a reasonable crown." Can be expanded to include landowner objectives such as wildlife trees. Healthy, low-risk mature trees are sometimes considered AGS.
- **Unacceptable growing stock (UGS)** (p.9): trees that do not meet the AGS definition because of **defect, noncommercial species or unhealthy condition**.
- **Mature / overmature / defective (MOD)** (p.9, p.12, p.26): "mature" means the tree has reached the peak of grade improvement (including exterior and interior defect) as set by local market conditions. The guide also gives maximum mature sizes (Table 6, below).
- **Wildlife tree** (p.9): live trees with large cavities (nest/den), evidence of black bear feeding, raptor nests, or basket forks with raptor-nest potential (Table 3). Retain at least 1–2 per acre where available.

**Table 6, dbh objectives** (p.9; peak of grade improvement): sugar maple, yellow birch, red oak, white ash: 18–24 in (high site), 16–18 in (moderate). Red maple: 16–18 (any). Beech: 16–18 (any). Paper birch: 12–14 (any). Red spruce: 12–16 (any). Hemlock: 18–24 (any). The guide says long-lived hardwoods (and bigtooth aspen) and hemlock of AGS commonly reach a maximum mature size at 18–24 in. Spruce is economically mature at 12–16 in; balsam fir, quaking aspen and paper birch at 12–14 in (p.9). All these depend on site, markets, visuals and logging conditions.

### 4.2 Marking emphasis (guide text)

- Marking should be directed toward trees with **low quality potential (defect or species) or that are mature** (p.9).
- Maintain at least **1 or 2 wildlife trees per acre** where available. A 26-in tree or two 18-in trees per acre contribute less than 4 ft²/ac of residual BA; five 18-in trees per acre are less than 10 ft² (p.9).
- Stand-level BA control is a **range** (60–80 ft² total, ≥25 ft² sawtimber, up to 50–60) rather than a q-factor (p.9).
- "It is more important to leave vigorous trees with quality potential than to follow strict guidelines on basal area" (p.5).
- "Within limits, stand growth is more closely related to species and vigor than to strict basal area control" (p.8).
- In single-tree selection, keep "a component of vigorous growing stock in both the upper and lower crown classes" (p.5).
- Remove "a portion of the unacceptable growing stock on each entry" (p.5).
- Leave stocking "low enough in some portions to create effective regeneration" (p.5).
- Thinning from above removes upper-crown short-lived species and concentrates growth on crop trees; thinning from below removes suppressed and intermediate trees (p.21–22).
- Crop-tree thinning releases the best well-spaced trees on three or four sides, about 50 per acre (p.22); precommercial crop-tree release is 50–100 per acre on three or four sides (p.20–21).
- Sugar maple is long-lived and less prone to epicormic sprouting, so it is often selected as a reserve (p.19). Smaller mid-tolerant crop trees are prone to epicormic sprouting; leaving them in groups reduces the risk (p.19).

### 4.3 Stand-level decision: the GROUPCUT key (pp.26–29)

**Inventory** (p.26): sample **10–30 plots per stand** (unless very large or very small). At each plot point:
- **A.** Assess the surrounding ¼–1 acre. Is it **GROUPCUT**? GROUPCUT if **≥50% of basal area is MOD**. Classify regeneration as **none/minimal, desirable, or undesirable**. "Desirable" = 40–50% of milacres dominated by desirable species (p.26).
- **B.** Prism survey: total basal area (possibly split poletimber/sawtimber) and MOD basal area. Remaining BA is immature AGS (p.26).

**Stand summary:** percentage of points that are GROUPCUT; percentage of stand basal area in MOD (p.26).

**Scope gates** (p.26, step 2): applies to stands with commercial possibilities. If the stand is clearly saplings or noncommercial poletimber, go to precommercial thinning (§5.8). Also not for understocked or recently harvested stands.

**Key** (pp.26–29; "if the inventory numbers are close to the class limits, check the next closest prescription" [p.26]):

1. **If %GROUPCUT > 50% of plots** (high overall MOD):
   - **5A. Regeneration mostly desirable:** overstory removal in one or several entries, or a low-density irregular shelterwood, or a low-density deferred shelterwood (20–40 ft²/ac in thrifty small sawtimber or large poles) (p.28).
   - **5B. Regeneration mostly undesirable or absent:** clearcut in one or several entries with reserve patches containing seed sources and habitat features; or an irregular or deferred low-density shelterwood with sufficient ground disturbance (p.28).

2. **If %GROUPCUT is 10–50% of plots** (patchy):
   - **6A. Regeneration mostly desirable:** group/patch release, retaining regeneration. Regular returns at 10–20-year intervals; the area in groups should be no more than 10–20% of the stand, targeting the most defective/overmature patches. Consider commercial thinning or stand improvement between groups, or marking MOD trees along skid trails (p.28–29).
   - **6B. Regeneration undesirable (mostly beech saplings):** group/patch selection removing or destroying as much understory as possible. Harvest to provide sufficient ground/understory disturbance. Consider marking between groups or along skid trails (p.28–29).

3. **If %GROUPCUT is < 10% of plots** (not patchy):
   - **7A. Average MOD BA > 30% of total:** a standard shelterwood (especially on a good site) or single-tree selection (good site). Consider commercial thinning: from above if MOD is short-lived (paper birch, aspen); otherwise crop-tree plus free thinning (p.29).
   - **7B. Average MOD BA 10–30%:** light single-tree selection (good site) with a few small groups or patches, or commercial thinning. Commercial thinning from above (for short-lived species) combined with crop-tree release (p.29).
   - **7C. Average MOD BA < 10%:** defer cutting unless overstocked (roughly halfway between A and B lines). If overstocked, consider commercial thinning, especially the crop-tree approach. Locate at least 50 crop trees/ac and release on at least two sides (p.29).

**Notes from the guide:** "the guide above may lead to a nearly borderline choice. If so, check and evaluate both options" (p.28). The guide's worked examples (p.28): Example 1 (10 of 30 plots in MOD patches, undesirable regeneration) gives **6B**; Example 2 (2 of 30 plots, average MOD ~25% of BA) gives **7B**.

---

## 5. Cutting methods, residual targets and cycle lengths

### 5.1 Single-tree selection (pp.4–11; Table 21)

- **Applicable:** sawtimber stand, spatially well-distributed sizes and ages; rich sites; light visual disturbance; mature-forest wildlife; beech-mast management on moderate sites (Table 21).
- **Regeneration:** over 90% tolerant species (Table 21); 92% of regeneration tolerant (Table 7).
- **Residual:** 60–80 ft²/ac total, 25–60 ft² in sawtimber (Table 21; p.5, p.9). Good sites: 80 ft² total with 50–60 ft² sawtimber (p.5).
- **Cutting cycle:** wait until an optimum operable harvest, before a significant growth reduction from density (p.10). Stands at ~100 ft² grow slowly and suffer more mortality. At 1.5–2.0 ft²/ac/yr, 60–80 ft² reaches 100 ft² in about 10–25 years. **A 15-year planning cycle** is recommended (p.10). Lower initial or residual stocking lengthens the cycle; better sites shorten it (p.10).
- **Regeneration failure risk:** stocking must be low enough in portions to produce regeneration (p.5). Adequate regeneration is a primary concern (p.10).
- **Stand improvement** occurs as part of harvest (removal of defective, low-vigor or low-value trees) (p.4).

### 5.2 Group/patch selection (pp.12–14; Table 21)

- **Applicable:** patchy stands with mature, overmature or defective groups; any site; moderate visual disturbance acceptable (Table 21).
- **Layout:** not at uniform spacing. Locate groups where the stand has ≥50% of BA in MOD, with borders chosen to harvest most of it (p.12).
- **Size:** ¼ to about 2 acres, sometimes larger on industrial properties (Table 21; p.12). Openings of 1/10 acre close rapidly from the sides and are hard to locate over time; 1–2 acre groups with scarification are effective in beech understories (p.13). Larger groups support more intolerant regeneration (p.13).
- **Regeneration:** about 2/3 tolerants in small groups, 1/3 in patches (Table 21). Survey: 50–60-year-old groups averaging ½ acre gave 31% sugar maple and 34% yellow/paper birch (p.13).
- **Regulation (area control):** groups ¼ acre or larger. For a 100-year rotation, remove ~1% of stand area per year. For a 15-year entry, about 15% of the area is harvested with groups. Larger percentages may be cut for initial conversion (p.14). Rotation 120–140 years is more reasonable for groups (p.14).
- **Between groups:** improvement cutting, single-tree selection or commercial thinning throughout, so that new patches of mature timber develop for the next entry (p.12).
- **Group release:** release patches of desired seedling/sapling species (softwoods, sugar maple, oaks) during marking (p.12).
- **Shelterwood groups:** a group-level shelterwood can retain valuable wildlife trees or immature AGS, but overuse defeats the purpose of groups (p.12).

### 5.3 Clearcutting (pp.14–17; Table 21)

- **Applicable:** where mature or defective timber is at least **50–60%** of the stand (p.15). Table 21: "over 50% mature or UGS; any site including poor-moderate; heavy visual disturbance acceptable; maximum early-successional wildlife."
- **If the understory is acceptable (advance regeneration), treat as an overstory removal** that preserves the advance growth (p.15).
- **Stand size:** clearcut over an area recognised as a separate stand, "5 to 10 acres or larger" (p.14–15). Two- to ten-acre clearcuts are called patch clearcuts (p.16).
- **Removal:** remove all merchantable trees plus submerchantable trees to about 2 in d.b.h. (p.15). Where the understory is unacceptable, remove smaller suppressed stems down to at least 2 in (p.15). Whole-tree harvesting is useful for this and for scarification (p.13, p.15).
- **Reserves:** "often" ¼ acre for every 10 acres of clearcut (p.15): cavity trees, other wildlife trees, seed sources (e.g. yellow birch), seeps, softwood inclusions.
- **Variable retention:** retains 10–30% of the area as no-cut patches of immature growing stock, riparian buffers or special habitats (p.15).
- **Regeneration:** about 2/3 intermediates and 0–10% intolerants (Table 21). Clearcut 10–12 years after harvest: beech 4%, yellow birch 9%, sugar maple 3%, red maple 1%, paper birch 23%, white ash 7%, pin cherry 46% (Table 12, p.15). A whole-tree harvest with scarification gives a lower share of tolerants (p.16).
- **Early-successional habitat:** 5–15% of an ownership in the 0–10-year age class (p.16; Table 4).
- **Aspen-birch:** best reproduced by clearcutting where aspen is ≥10% of stems (root suckering) (p.17). Can be managed as "coppice with reserves": widely spaced overstory reserves (p.17). Rotation 40–60 years (p.23).

### 5.4 Overstory removal (p.15; Table 21, p.27)

- **Applicable:** overstory >50% mature or UGS; **desirable understory** (seedlings, saplings, poles); complete removal, or any shelterwood option; must minimise understory damage (perhaps winter operation) (Table 21).
- **Residual:** 0–10 ft²/ac (Table 21).
- **Regeneration:** intermediates and tolerants that are released (Table 21).
- **Timing:** the guide notes a tendency to delay or split overstory removal, which suppresses and damages the desired regeneration (p.17–18).
- **Undesirable understory:** snow-off cutting, scarification, whole-tree harvest or herbicide may be needed (p.18).

### 5.5 Shelterwood (pp.17–19; Table 21, p.27)

- **Standard shelterwood** (p.17): seed cut leaving **60–80 ft²/ac** in fairly mature main-canopy trees (sometimes 40–60), with a removal cut **5–15 years later**. On good, calcareous or enriched sites, sugar maple and white ash dominate regeneration; on poorer sites beech and striped maple dominate, especially with browsing (p.17). Table 21: residual 50–80 ft² in mature overstory trees; harvest from below leaving roughly C-to-B-line overstory; rich sites; sugar maple with white ash; beech a problem on poorer sites.
- **Low-density shelterwood** (p.18; Table 21): **20–40 ft²/ac** in mature overstory trees from below, for yellow birch and other intolerant or mid-tolerant seed sources. Snow-off and late-fall operations after seed crops allow more intolerant regeneration. Removal cut **5–20 years** later (p.18); **Table 21 gives 5–10 years** (inconsistency, see §9). Below 20 ft² it approaches a seed-tree harvest (p.18). Table 21: over 50% mature plus UGS; any site; often undesirable understory; good wildlife response with moderate early successionals.
- **Deferred shelterwood** (p.19; Table 21): overstory retained for more than 20% of the rotation for growth. Reduce to well below C-line (20–40 ft²/ac) while not shading out regeneration. Reserves: 20–40 ft² AGS in groups or erratically located. Removal in **20+ years**. Extreme case: overstory retained 40–60 years while understory reaches half of rotation age. Table 21: mature/UGS sawtimber; component of quality small poles/sawtimber residual (20–40 ft²) for removal in 20 years plus; some suppression of regeneration under reserves.
- **Irregular shelterwood** (p.18; Table 21): low-density or deferred overstory with irregular rather than uniform spacing, 20–40 ft², irregularly spaced.
- **Regeneration outcomes:** shelterwood with 40 ft² residual, about 48% beech in Table 12 (fine till, 10–12 years after harvest). Low-density deferred: beech 54% commercial, 42% any species; yellow birch 22%/17%; red maple 10%/4%; sugar maple 5%/4%; white ash 5%/2% after 10 years (Table 13, p.19).
- **Wildlife:** shelterwoods support the most breeding bird species (p.18) but fewer early-successional birds than clearcuts (Table 3).

### 5.6 Regenerating oak (p.20)

- Oak is more abundant on sandy tills, outwash and shallow bedrock soils, especially on south- to west-facing sites (p.20).
- If the stand is more than 50% oak, use the oak guide (p.20).
- **If oak regeneration is present (1–2 ft tall or more):** release by overstory removal, using groups or patches if regeneration is patchy (p.20).
- **If absent:** start with a light shelterwood removal from below (perhaps a shelterwood group), leaving **80–100 ft²/ac** with well-spaced oak seed trees. Make the first removal in the fall of a good mast year with enough ground disturbance to bury acorns; acorns left on the surface are almost completely lost to predation. Northern red oak acorn crops can be detected a year ahead. Proceed with overstory removal when regeneration is 1–2 ft tall. Oak is heavily browsed by deer, so early release is advisable (p.20).

### 5.7 Commercial thinning and rotation (pp.21–23; Table 17–18)

- **Definition** (p.21): commercially viable thinning for conventional products, usually in a stand with 8–10-in trees at minimum, usually **45 years or older**. Precommercial thinning is usually not warranted at this stage (p.21).
- **Types** (p.21–22): thinning from above (remove upper-crown short-lived species such as aspen, birch, ash; best in younger stands); from below (mostly suppressed and intermediate; recommended for late thinnings before a shelterwood, the "shelterwood preparatory cut"); free thinning (all crown classes, based on a wider range of factors); crop-tree thinning (release the best ~50 per acre on three or four sides) (p.21–22).
- **Residual target:** Figure 9 shows a commercial thinning to about 70–80 ft² AGS (p.21). The 75-year Bartlett thinning reduced BA to an average of 70 ft²/ac, range 50–90 (p.22). Stocking charts give a rough range (p.22).
- **Rotations** (p.23): stands with sawtimber can be managed to a minimum rotation of about **107–119 years** (150 bf/ac/yr gross MAI). Long-lived species: 120–140 years is within reason. Paper birch, red maple and beech: 80–100 years. Aspen-birch: 40–60 years.
- **Maturity ages** (p.21): intolerants mature at about 50–70 years; the middle group at 80–100; long-lived species at 100–140 years or more.
- **Thinning and yield** (p.22–23): commercial thinning is "useful and almost essential" for maximum volume where short-lived species are present. Each thinning should be "viable", and the guide warns that repeated thinning has high felling and skidding damage risk (p.22–23).
- **Note on yields:** Table 17 managed stands are thinned; the 1936 Bartlett thinning gave about 0.15 in/yr diameter growth versus 0.10 unthinned (p.23).

### 5.8 Intermediate treatments (pp.20–22; Table 21)

**Precommercial thinning** (p.20–21): on sapling/poletimber stands, questionable economics; best where AGS is marginal and needs release using the crop-tree approach. Bartlett study (Marquis 1969): 385 crop trees/ac on average. Heavy crop-tree (remove all trees touching selected crop trees), light crop-tree (remove most severe competitor around each), species removal (remove aspen, pin cherry, striped maple, some red maple sprouts), control. Operationally, 50–100 crop trees per acre released on three to four sides is normal (p.20–21). Use weedings where species such as beech, poplar or red maple are removed to favour higher-value trees (p.21). At present, large-scale precommercial thinning is hard to recommend unless overriding circumstances apply (p.21).

**Stand improvement / improvement cutting:** an initial conditioning cut before even- or uneven-age management, on stands with an excess of defective or damaged timber (p.14, Table 21). Removes poor-quality material to leave growing stock at about C-level stocking (p.14).

### 5.9 Alternative systems (pp.29–31)

- **Rehabilitation silviculture** (p.29–30): large areas of microstands too small to map. Remove mature or unacceptable growing stock, release AGS or regeneration, and create or release regeneration where AGS is absent. Each microstand is treated by its own prescription, agreed between forester and contractor. Residual is not balanced for age classes or area regulation. Crop-tree release on at least two sides, 50 crop trees/ac, for low-value stands (p.29). Markets for fibre or chips are essential unless done with herbicides or girdling (p.30).
- **Ecological forestry** (p.30): landscape approach following natural processes; emphasis on biodiversity in species and structure (Palik et al. 2002).
- **Natural disturbance silviculture** (p.30): light practices, individual-tree and group-selection-like, on long biological rotations. Softwood and mixed-wood stands may take heavier harvests. Often 100+ years (Table 21).

### 5.10 Method summary (Table 21, p.27)

| Method | Application | Regeneration | Residual ft²/ac |
|---|---|---|---|
| Single-tree and very small groups (<1/10 ac) | sawtimber; spatially distributed sizes; rich sites; light visual; wildlife | >90% tolerant | 60–80 total; 25–60 sawtimber |
| Group/patch selection (¼–2 ac) | sawtimber; patchy; any site; moderate visual | ~2/3 tolerant in small groups; 1/3 in patches | 60–80 between groups |
| Clearcutting | sawtimber; >50% mature or UGS; any site | ~2/3 intermediates; 0–10 intolerants | — |
| Overstory removal | sawtimber; >50% mature/UGS; desirable understory | intermediates/tolerants released | 0–10 |
| Standard shelterwood | sawtimber; rich site; from below; C-to-B line | mostly sugar maple with ash; beech a problem on poor sites | 50–80 |
| Low-density shelterwood | sawtimber; >50% mature + UGS; any site | half tolerants, half intermediates | 20–40 |
| Deferred shelterwood | mature/UGS sawtimber; quality small poles/sawtimber residuals for removal in 20 years | half tolerants, half intermediates; suppression under reserves | 20–40 |
| Irregular shelterwood | low-density or deferred, irregular | — | 20–40, irregular spacing |

### 5.11 Cutting-cycle and interval summary

| Method | Residual | Cycle or interval | Source |
|---|---|---|---|
| Single-tree selection | 60–80 total, 25–60 sawtimber | ~15 yr (10–25 yr range) | p.10 |
| Group/patch | 60–80 between groups; ~15% of area per 15-yr entry; ~1%/yr for 100-yr rotation | 15 yr entries; 120–140 yr rotation | p.13–14 |
| Clearcut | 0 (reserves 10–30% in variable retention) | at rotation | p.15 |
| Standard shelterwood | seed cut 60–80 (or 40–60) | removal cut 5–15 yr after seed cut | p.17 |
| Low-density shelterwood | 20–40 | removal 5–20 yr (Table 21: 5–10 yr) | p.18, Table 21 |
| Deferred shelterwood | 20–40 | removal in 20+ yr; overstory kept >20% of rotation | p.19 |
| Commercial thinning | ~70–80 ft² AGS | stand ≥45 yr with 8–10 in trees | p.21–22 |
| Precommercial thinning | crop trees 50–100/ac | one-off release | p.20–21 |
| Ephemeral wildlife openings | — | periodic cuts every 10–12 years | Table 3, p.6 |

---

## 6. Harvest, access, skid trails, landings and products

### 6.1 Access, equipment and layout (what the guide says)

- **Access trails:** "Laying out straight access trails in initial thinning is important, regardless of crop trees, as these may be used in future entries if well located (e.g., avoiding steep slopes and seeps)" (p.22–23). Marking along access trails is an option for limiting treatment (p.13).
- **Skid trails:** skid-trail activity from clearcutting requires attention to best management practices to avoid excessive erosion and compaction, and stream buffers to minimise impacts on streamwater (p.16). Repeated thinning carries high felling and skidding damage risk (p.22–23).
- **Machinery:** "careful choice of machinery and access" minimises bole and root damage to residual trees (p.4).
- **Group/patch layout:** groups may be supplied to contractors on portable GPS units on large industrial properties (p.14).
- **Timing:** snow-free or snow-off operations reduce the tolerant share of regeneration and improve ground disturbance (p.10, p.16–17, p.19). Snow cover is "an asset" for shelterwood removals (p.17). Winter harvest is recommended for overstory removal to protect understory (Table 21). Late-fall harvests after seed crops are ripe favour intolerant seedlings (p.18).
- **Whole-tree harvest:** gives better scarification and ground disturbance, and lower tolerant share (p.13, p.15–16, p.18–19).
- **Stream crossings** are "probably the greatest risk" to water quality (p.32). States have BMPs and service foresters (p.31–32). Wetlands, vernal pools, streamside buffers, steep slopes and seeps all need special treatment (p.31).
- **Cultural features** (cellar holes, old roads, stone walls, boundary markers) should be protected during access and harvest (p.32).

### 6.2 Harvest sizing and what is removed

- Clearcut: all merchantable trees and submerchantable trees to about 2 in (p.15).
- Overstory removal: all overstory trees, with understory retained (p.15, Table 21).
- Group/patch: removal of MOD trees in groups; grouping rules in §4.3 and §5.2.
- Stand improvement removes defective, low-vigor and low-value trees as part of the operation (p.4).
- Wildlife trees, snags and large down logs are retained (see §7).

### 6.3 Products and grades

- **Product classes** the guide names (p.1): veneer, sawlogs, boltwood, pulpwood, fuelwood, biomass.
- **Quality and value:** potential for larger-diameter, higher-quality sawlogs and veneer is closely related to site and species (p.3). Oak can develop very high-quality sawlogs and veneer (p.3).
- **Butt-log grades** (Table 10, p.11): grades 1 and 2; grade 3; grade 5; cull. Table 10 reports percentage of volume by grade for beech and other hardwoods over 50 years.
- **Markets:** "Markets for fiber or chips are essential unless this is done with herbicides or by girdling or felling cull trees" (p.30). Pulp or fuelwood markets make pole-size improvement cuts break-even (p.21). Small stems for biomass or specialty products expand the definition of commercial thinning (p.21). Local markets set the mature size (p.9).
- **Volume and weight tables:** Table A-2 (stems per acre by BAF and dbh), Table A-3 (board feet by dbh and log count, International ¼-inch rule, 8-in top), Table A-4 (percent of board feet by 8-ft bolt), Table A-5 (cubic feet inside bark by dbh and number of 8-ft bolts), Table A-6 (sweep deduction), Table A-7 (stump diameter by dbh), Table A-8 (weights per cord, per mbf and per ft³: see §8).

**The guide has no information on**: landings, log decks, haul distance, truck loads, sawmill or paper mill allocation, or market prices.

---

## 7. Wildlife and biodiversity retention

### 7.1 Habitat conditions by species group (Table 3, pp.6–7)

Each row lists habitat characteristics and references. Key rules for a simulation:
- **Forest-dominated landscapes**; regulated even-age management with a range of clearcut sizes; full-length rotations with <10% of area unmanaged; group/patch and some individual-tree selection; maintain softwoods as inclusions and stands (Table 3, row 1).
- **Cavity-dwelling species** (pileated woodpecker, brown creeper, northern log-eared bat, fisher, weasels): live and dead trees with cavities in a range of sizes; large branches; shelter under exfoliating bark; foraging sites (Table 3).
- **Herps:** managed and unmanaged stands; subterranean refugia; maintain a forest matrix across the landscape; vernal pools with variable buffer distances; coarse woody material in clearcut units; pool shading (Table 3).
- **Birds:** ruffed grouse and woodcock need aspen/birch/mixed hardwoods in four age/size classes within 40-acre areas (Table 3). Early-successional breeders (chestnut-sided warbler, common yellowthroat) use clearcuts >5 acres and periodic cuts every 10–12 years (Table 3). Later-successional breeders (black-throated blue warbler, scarlet tanager) need mature, overmature and uneven-aged forest (Table 3).
- **Mammals:** hard mast (beech) for gray squirrels, mice, black bear and white-tailed deer; retain resistant beech where beech does well (Table 3).

### 7.2 Landscape targets (Table 4, p.7; DeGraaf et al. 2005)

Percent of acres:
- **By size class:** regeneration 5–15%; sapling–pole 30–40%; sawtimber 40–50%; large sawtimber/old forest <10%.
- **By cover type:** deciduous short rotation 5–15%; deciduous long rotation 20–35%; hard mast–oak 1–5%; conifers 35–50%; upland openings 3–5%; wetlands 1–3%.

### 7.3 Stand-level retention rules (text)

- **Wildlife trees:** keep at least 1–2 larger-diameter wildlife trees per acre where available (p.9).
- **Snags:** retain dead trees for foraging and shelter where available (p.9).
- **Downed wood:** a large down log (hollow if possible), or two per acre, where available (p.9).
- **Softwood retention:** patches or individual softwoods add diversity (p.9, p.30).
- **Reserve patches in clearcuts:** ¼ acre per 10 acres (p.15); variable retention 10–30% (p.15).
- **Group size:** the larger the group, the better for early-successional birds (p.13). Cavity trees may be left in groups, but may compromise regeneration of intolerant and mid-tolerant species; provision for cavity users in the surrounding matrix (p.13).
- **Quality beech:** clean-barked, genetically resistant beech groves should be maintained and encouraged (p.32).
- **Rare communities** (ledges, wetlands, ridgetops) from the state Natural Heritage database should be avoided or managed (p.31).

### 7.4 Deer and moose browse (p.31)

- Clearcuts of about 15 acres or more reduce deer damage, since deer enter less until seedlings are out of reach. Heavy browse on clearcut edges can bring invasive plants and ferns (p.16).
- Failures are more common with small regeneration units under moderate or high deer/moose densities, especially where preferred browse (maples, ash, hemlock) dominates. Options: larger harvest areas, unlopped residual tops, brush barriers, or fencing (p.31; Knopp 2007).

### 7.5 Invasive plants, insects and disease, chemicals (pp.31–32)

- Invasive plants: usually on rich soils, pasture regrowth and suburban sites; spread by birds and mammals; worst in shade-based systems (high-density shelterwoods, small groups, single-tree selection). Prevention and early detection; chemical control for advanced populations (p.31).
- Insects and disease: the guide lists Asian long-horned beetle, emerald ash borer and hemlock woolly adelgid; harvest high-risk trees during operations; salvage after outbreaks (p.31).
- Herbicides: licensed applicators for most pesticides; some ownerships or certifications may exclude non-organic chemicals (p.31).

### 7.6 Carbon (p.32)

"Good forest management is good carbon management" (opinion of the authors, citing Birdsey et al. 2006). Carbon-credit markets may influence decisions (p.32).

---

## 8. Parameter list

Source sections are printed-page references. Units: ft² = square feet of basal area per acre unless stated.

### 8.1 Stand and species

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P1 | Stand size, small ownerships | 5–10 | acres | p.2 |
| P2 | Stand size, large industrial | several hundred | acres | p.2 |
| P3 | Plots per stand for prescription | 10–30 | plots | p.26 |
| P4 | Dbh objective (sugar maple, yellow birch, red oak, white ash), high site | 18–24 | in | Table 6, p.9 |
| P5 | Dbh objective, moderate site | 16–18 | in | Table 6, p.9 |
| P6 | Dbh objective, beech; red maple | 16–18 | in | Table 6, p.9 |
| P7 | Dbh objective, paper birch; aspen | 12–14 | in | Table 6, p.9 |
| P8 | Dbh objective, red spruce | 12–16 | in | Table 6, p.9 |
| P9 | Dbh objective, hemlock | 18–24 | in | Table 6, p.9 |
| P10 | Intolerant maturity age | ~50–70 | yr | p.21 |
| P11 | Middle maturity age | ~80–100 | yr | p.21 |
| P12 | Long-lived maturity age | 100–140+ | yr | p.21 |
| P13 | Sawtimber minimum rotation | ~107–119 | yr | p.23 |
| P14 | Rotation: long-lived species | 120–140 | yr | p.23 |
| P15 | Rotation: paper birch, red maple, beech | 80–100 | yr | p.23 |
| P16 | Rotation: aspen–birch | 40–60 | yr | p.23 |
| P17 | Commercial thinning: minimum tree size | 8–10 | in | p.21 |
| P18 | Commercial thinning: minimum stand age | ~45 | yr | p.21 |
| P19 | Min. dbh for sawtimber class (Table 5) | >10.5 | in | Table 5, p.7 |
| P20 | Sapling class (Table 8) | 2–4 | in | Table 8, p.10 |
| P21 | Wildlife trees retained | ≥1–2 | per acre | p.9 |
| P22 | Large down logs retained | 1–2 | per acre | p.9 |
| P23 | Oak: mast-year removal | fall of good mast year | — | p.20 |

### 8.2 Residual stocking and BA

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P24 | Single-tree residual BA, total | 60–80 | ft²/ac | Table 21; p.5, p.9 |
| P25 | Single-tree residual BA, sawtimber | ≥25 (up to 50–60 good sites) | ft²/ac | p.5, p.9 |
| P26 | Single-tree residual, good site | ~80 total; 50–60 sawtimber | ft²/ac | p.5 |
| P27 | Single-tree growth slowdown | ~100 | ft²/ac | p.10 |
| P28 | Group/patch residual between groups | 60–80 | ft²/ac | Table 21 |
| P29 | Overstory removal residual | 0–10 | ft²/ac | Table 21 |
| P30 | Standard shelterwood seed cut | 60–80 (or 40–60) | ft²/ac | p.17 |
| P31 | Standard shelterwood (Table 21) | 50–80 | ft²/ac | Table 21 |
| P32 | Low-density shelterwood / deferred | 20–40 | ft²/ac | p.18–19; Table 21 |
| P33 | Below this, shelterwood becomes seed-tree | <20 | ft²/ac | p.18 |
| P34 | Oak regeneration light shelterwood | 80–100 | ft²/ac | p.20 |
| P35 | Commercial thinning target (AGS) | ~70–80 | ft²/ac | p.21–22 |
| P36 | Mixed-wood BA, maximum (chart) | ~180 | ft²/ac | p.8 |
| P37 | Hardwood BA, maximum (chart) | ~130 | ft²/ac | p.8 |
| P38 | Mixed-wood guideline increase | up to 50% | — | p.8 |
| P39 | Mixed-wood chart above hardwood chart | ~50–60 | ft²/ac | p.23 |
| P40 | Mixed-wood softwood share, definition | 25–65 | % | p.3 |
| P41 | Use hemlock/oak/spruce-fir guide above | >50 | % of stocking | p.3 |
| P42 | Use oak guide above | >50 | % oak | p.20 |
| P43 | Use white pine guide above (pine-featured) | >50 | % pine | p.3 |
| P44 | Use hardwood guide when hardwoods exceed | 50 | % of stocking | p.3 |
| P45 | Stocking lines | A, B, C, quality line ~80 | ft²/ac | Figure 2, p.8 (approx.) |
| P46 | Stands below B-line appear understocked | — | — | p.23 |
| P47 | Vigorous stand reaches B-line after | 10 | yr | p.23 |

### 8.3 Harvest triggers and thresholds

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P48 | GROUPCUT trigger (basal area in MOD, per plot, surrounding ¼–1 ac) | ≥50 | % of BA | p.26 |
| P49 | Desirable regeneration (milacres dominated by desirable) | 40–50 | % | p.26 |
| P50 | Key 5 (GROUPCUT >50% of plots) | — | — | p.26–28 |
| P51 | Key 6 (GROUPCUT 10–50% of plots) | — | — | p.28 |
| P52 | Key 7 (GROUPCUT <10% of plots) | — | — | p.28–29 |
| P53 | Key 7A MOD BA threshold | >30 | % of total BA | p.28 |
| P54 | Key 7B MOD BA range | 10–30 | % of total BA | p.28 |
| P55 | Key 7C MOD BA threshold | <10 | % of total BA | p.28 |
| P56 | Key 7C: crop trees for release | ≥50 | trees/ac, release on ≥2 sides | p.29 |
| P57 | Group area per 10–20 yr return (Key 6A) | ≤10–20 | % of stand | p.28–29 |
| P58 | Clearcut applicability | ≥50–60 | % mature/defective | p.15 |
| P59 | Clearcut stand size | 5–10 (or larger) | acres | p.14–15 |
| P60 | Patch clearcut size | 2–10 | acres | p.4, p.16 |
| P61 | Clearcut reserve patches | ~¼ per 10 acres | acres | p.15 |
| P62 | Variable retention area | 10–30 | % | p.15 |
| P63 | Clearcut: remove submerchantable trees down to | ~2 | in dbh | p.15 |
| P64 | Early-successional share, ownership | 5–15 | % in 0–10 yr | p.16 |
| P65 | Clearcut size for deer reduction | ~15 or more | acres | p.16 |
| P66 | Group/patch size | ¼–2 | acres | Table 21; p.12 |
| P67 | Group openings: close quickly | ~1/10 | acres | p.13 |
| P68 | Group area per 15-yr entry | ~15 | % of stand | p.14 |
| P69 | Group removal rate, 100-yr rotation | ~1 | % of stand per yr | p.14 |
| P70 | Groups: crop trees and release on 3–4 sides | 50–100 | trees/ac | p.20–21 |
| P71 | Aspen for root suckering | ≥10 | % of stems | p.17 |
| P72 | Oak regeneration release height | 1–2 | ft | p.20 |

### 8.4 Growth, yield and regeneration data

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P73 | Net annual growth, single-tree, 60–80 ft² | 1.5–2.0 | ft²/ac/yr | p.10 |
| P74 | Sawtimber net growth, 60–80 ft² | 0.6–0.7 | ft²/ac/yr | p.10 |
| P75 | Single-tree cutting cycle, planning | ~15 (10–25) | yr | p.10 |
| P76 | Yield per 15-yr single-tree entry | 7–8 | cords/ac | p.10 |
| P77 | Board-foot yield per 15-yr single-tree entry | ~1,500–2,000 | bf/ac | p.10 |
| P78 | Managed MAI peak age | ~95 | yr | p.23 |
| P79 | Managed MAI peak | ~50 | ft³/ac/yr | p.23 |
| P80 | Unthinned MAI peak age | 50–70 | yr | p.23 |
| P81 | Unthinned MAI peak | ~30 | ft³/ac/yr | p.23 |
| P82 | Managed gross board-foot MAI, ages 107–119 | ~150 | bf/ac/yr | p.23 |
| P83 | Table 17 volumes (site index 60): see Table 17 for all rows | — | ft³, bf | Table 17, p.24 |
| P84 | Table 5 growth grid | see table | ft²/ac/yr | p.7 |
| P85 | Regeneration tolerant share after single-tree / group / clearcut | 92 / 62 / 43 | % (10–15 yr) | Table 7, p.10 |
| P86 | Clearcut regeneration, paper birch / pin cherry / beech | 23 / 46 / 4 | % of milacres | Table 12, p.15 |
| P87 | Thinning response, dbh growth (Table 15, 75 yr) | yellow birch 0.13 vs 0.06; white ash 0.17 vs 0.13 | in/yr | Table 15, p.22 |
| P88 | Precommercial crop-tree dbh growth (5 yr) | 0.11–0.18 | in/yr | Table 14, p.21 |
| P89 | Largest tree at age 100 by soil class | see Table 19 | in | Table 19, p.24 |
| P90 | Biomass, enriched / fine till / sandy till | 2,916 / 2,162 / 2,198 | lb/ac/yr | Table 20, p.25 |
| P91 | Basal area growth, enriched / fine till | 2.67 / 1.77 | ft²/ac/yr | Table 20, p.25 |

### 8.5 Volume, weight and log grades

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P92 | Green weight per cord, sugar maple (hard) | 5,300 | lb | Table A-8, p.43 |
| P93 | Green weight per cord, yellow birch | 5,100 | lb | Table A-8 |
| P94 | Green weight per cord, beech | 4,900 | lb | Table A-8 |
| P95 | Green weight per cord, white ash | 4,300 | lb | Table A-8 |
| P96 | Green weight per cord, red oak | 5,700 | lb | Table A-8 |
| P97 | Green weight per cord, hemlock | 4,500 | lb | Table A-8 |
| P98 | Green weight per cord, aspen | 3,900 | lb | Table A-8 |
| P99 | Green weight per cord, black cherry | 4,000 | lb | Table A-8 |
| P100 | Green weight per cord, paper birch | 4,500 | lb | Table A-8 |
| P101 | Green weight per cord, red spruce / white pine | 3,000 / 3,200 | lb | Table A-8 |
| P102 | Green weight per mbf of lumber, sugar maple (hard) | 4,600 | lb | Table A-8 |
| P103 | Green weight per mbf, yellow birch / beech / white ash | 4,800 / 4,500 / 4,000 | lb | Table A-8 |
| P104 | Green weight per mbf, red oak / hemlock | 5,200 / 4,200 | lb | Table A-8 |
| P105 | Board feet, 16-in dbh, 2 logs (International ¼-in, 8-in top) | 180 | bf | Table A-3, p.39 |
| P106 | Board feet, 20-in dbh, 2 logs / 4 logs | 295 / 500 | bf | Table A-3 |
| P107 | Log grades (butt-log) | 1&2, 3, 5, cull | class | Table 10, p.11 |
| P108 | Sweep deduction, 16-ft log, 10-in scaling dia., 3-in sweep | 10 | % of gross | Table A-6, p.41 |
| P109 | Mature-size objective for log grade | Table 6 | in | p.9 |

### 8.6 Wildlife and landscape

| # | Parameter | Value | Unit | Source |
|---|---|---|---|---|
| P110 | Landscape: regeneration class | 5–15 | % of acres | Table 4, p.7 |
| P111 | Landscape: sapling–pole | 30–40 | % | Table 4 |
| P112 | Landscape: sawtimber | 40–50 | % | Table 4 |
| P113 | Landscape: large sawtimber / old | <10 | % | Table 4 |
| P114 | Landscape: deciduous short rotation | 5–15 | % | Table 4 |
| P115 | Landscape: deciduous long rotation | 20–35 | % | Table 4 |
| P116 | Landscape: hard mast–oak | 1–5 | % | Table 4 |
| P117 | Landscape: conifers | 35–50 | % | Table 4 |
| P118 | Landscape: upland openings | 3–5 | % | Table 4 |
| P119 | Landscape: wetlands | 1–3 | % | Table 4 |
| P120 | Unmanaged fraction, full-length rotations | <10 | % of area | Table 3, p.6 |
| P121 | Clearcut size for early-successional birds | >5 | acres | Table 3, p.6 |
| P122 | Periodic cut interval for ephemeral openings | 10–12 | yr | Table 3, p.6 |
| P123 | Ruffed grouse / woodcock stands | 2–10 acres, four age/size classes within 40 acres | — | Table 3, p.6 |
| P124 | Pool buffers | variable | — | Table 3, p.6 |

---

## 9. What I could not verify, and ambiguities

**Could not verify or extract**
- **Figure 2 stocking-chart values** were read by eye from a rendered image of printed p.8 (PDF p.12). Expect ±5–10 ft² and ±50 trees/ac. The guide gives no table of chart values.
- **Figure A-1 site-index curves** (printed p.44–45) are images and were not extracted. No site-index numbers appear in the text.
- **Figure A-2** (revised white pine stocking guide, printed p.46) and **Figure A-3** (soil texture triangle) are images and were not extracted. The white pine guide is a separate document (Lancaster and Leak 1978, cited p.3); not consulted.
- **Figures 1, 3–9** are photographs. Not examined for numeric content.
- **Literature cited** (pp.33–36): not consulted. Parameters are as stated in this guide.
- **Table 17** (simulated yields): all rows are tabulated; only illustrative values are copied here. Simulation values should be read from the table directly.
- **Economic data:** the guide omits economic returns (p.1); the only financial numbers are the real rates of return in the Marquis precommercial study (p.20: 3.5% and 2.3%).

**Inconsistencies inside the guide**
- **Low-density shelterwood removal timing:** 5–20 years (p.18) vs 5–10 years (Table 21, p.27).
- **Diameter-class definitions:** Table 5 uses poletimber 4.5–10.5 in and sawtimber >10.5 in. The p.8 example uses 5–10 in poletimber, 11–17 in small sawtimber and ≥18 in large sawtimber. Table 7 and Table 8 use 2–4 in saplings. Table 14 and the thinning tables use ≥0.5 in for residual BA.
- **Stand-level BA for shelterwood:** the p.17 text gives 60–80 ft² (sometimes 40–60) for a standard seed cut; Table 21 gives 50–80 ft².
- **C-line value:** p.19 says to reduce stocking "well below the C-level (20 to 40 ft²/acre)", while Table 21 says a standard shelterwood leaves overstory "roughly C to B-line", and the Figure 2 C-line reads about 35–50 ft². The guide gives no single numeric C-line value; the 20–40 figure appears to refer to the deferred-shelterwood target rather than the line itself.
- **Acceptable understory:** p.15 says that where the understory is acceptable, the harvest should be treated as an overstory removal, and that where it is unacceptable, the harvest removes suppressed stems down to about 2 in. The guide gives no threshold defining "acceptable" understory.

**Not covered by the guide** (needed for the forest-products model)
- **Landings:** location, count, spacing, size, operations (no guidance).
- **Haul roads and truck transport:** no distances, load limits, road standards or cost data.
- **Sawmill, paper mill and other industry allocation:** not discussed. The guide names product classes only (p.1). Product prices and mill specifications are omitted (p.1).
- **Per-tree marking procedure:** the guide gives marking rules in prose and a stand-level key, but no explicit tree-by-tree algorithm. The procedure in §4 is my construction from the guide's rules.
- **Black cherry and eastern white pine regeneration:** Table 1 gives silvics, but no regeneration pathway, residual or cycle is given beyond the white pine reference (p.3).
- **Striped maple and pin cherry:** appear in tables but have no silvics row in Table 1.
- **Aspect:** only one statement (oak, south- to west-facing, p.20). No aspect-based site class.
- **Slope:** no slope class. Steep slopes are mentioned only as an access and seep constraint (p.22–23, p.31).
- **Elevation:** no elevation class. The oak study is from the White Mountains (p.20), but no elevation effect is quantified.
- **Quantitative skid-trail spacing, equipment or width:** none given. Skid trail width or spacing is not specified.
- **Harvest season and snow depth thresholds:** "snow-free" and "snow-off" are used without depth numbers.

**Interpretations I made (not in the guide)**
- [interp] The site richness ranking in §2.2.
- [interp] Converting the GROUPCUT key into a stand-level decision tree; the guide's own key is written as prose.
- [interp] The per-tree marking procedure (below, §4 and §10).
- [interp] Figure-based stocking values in §3.1 (approximate).
- [interp] Use of "15-year planning cycle" as default for single-tree selection (the guide says "a good estimate for planning purposes is about 15 years", p.10, which I took as the default).

---

## 10. Per-tree marking procedure (my construction)

The guide does not give a tree-by-tree decision list. The procedure below assembles its rules into an executable order. Each step cites the guide rule it comes from. **[interp]** = my ordering and thresholds where the guide gives a range.

**Inputs:** tree species, dbh, crown class, vigour, defect, wildlife feature, plot membership (in/out of a group), stand-level method from the key (§4.3), site class (§2.2), and current residual stocking by class.

**Step 1: Stand method.** Run the GROUPCUT key (§4.3) to choose a method (single-tree, group/patch, clearcut, overstory removal, shelterwood variant, thinning, or defer). If the key falls between two options, the guide says to check both (p.28).

**Step 2: Classify each tree** (p.9):
1. If the tree is a **wildlife tree** (live with large cavity, nest, den, bear feeding, raptor nest or basket fork) and fewer than 1–2 per acre have been retained so far, **retain it** (p.9).
2. Else if the tree is **UGS** (defect, noncommercial species, or unhealthy) → candidate for removal (p.9, p.5).
3. Else if the tree is **MOD** (dbh at or above the Table 6 objective for its species and site, or past peak grade improvement) → candidate for removal (p.9, p.12).
4. Else the tree is **AGS** → **retain** unless the residual target would be exceeded (p.9).
5. Poletimber-sized trees (below the sawtimber threshold) may be removed **only if** they have low value potential (p.8). Quality small trees are retained.

**Step 3: Method-specific order.**
- **Single-tree selection** (p.4–5, p.9–10, Table 21): remove UGS first, then MOD trees, until residual is 60–80 ft² total with ≥25 ft² in sawtimber (up to 50–60 on good sites). Keep vigorous trees in upper and lower crown classes (p.5). Leave some portions at low enough density for regeneration (p.5). Cut no further once residual is within range, except to remove UGS (p.5, p.9).
- **Group/patch** (p.12–14, Table 21): place groups only in areas where ≥50% of BA is MOD (p.12). Group size ¼–2 acres (Table 21). Border chosen to take most MOD. Do not space groups uniformly (p.12). Between groups: residual 60–80 ft² (Table 21).
- **Clearcut** (p.15): if ≥50–60% of BA is MOD or UGS and the understory is unacceptable: remove all merchantable and submerchantable trees to ~2 in. Retain ~¼ acre of reserves per 10 acres (p.15). If the understory is acceptable: overstory removal (p.15).
- **Standard shelterwood** (p.17): remove from below leaving 60–80 ft² of fairly mature main-canopy trees (sometimes 40–60), with high-quality, seed, and wildlife trees preferred. Removal cut 5–15 years later (p.17).
- **Low-density shelterwood** (p.18): leave 20–40 ft², including yellow birch seed trees. Removal 5–20 years later (p.18).
- **Deferred shelterwood** (p.19): leave 20–40 ft² of AGS in groups or irregular spacing for >20 years. Reserves chosen for quality, wildlife or seed (p.19).
- **Commercial thinning** (p.21–22): on stands with 8–10-in trees, usually ≥45 years. Thin from above (remove aspen, birch, ash in upper canopy; release crop trees) for young stands; from below for late stands before shelterwood. Target ~70–80 ft² AGS (Figure 9). Crop trees: release ~50/ac on 3–4 sides (p.22).
- **Precommercial** (p.20–21): release 50–100 crop trees/ac on three or four sides only if AGS is marginal and economics allow (p.20–21).

**Step 4: Post-marking checks** (p.5, p.9, p.23–24):
- Residual total BA is within the stand-type range.
- Sawtimber BA is ≥25 ft² (or the stand's range).
- ≥1–2 wildlife trees per acre are retained where available.
- Softwood inclusions are retained (mixed-wood guideline, p.8).
- Regeneration of desired species is not destroyed (p.5, p.18).

**Caveats (from the guide):** marking is more important than strict BA control (p.9, p.24). Species, vigour and quality matter more than stocking targets (p.8, p.24). The key is not a recipe (p.26).
