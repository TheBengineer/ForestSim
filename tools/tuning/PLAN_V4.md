# Plan: light-first stand simulator, built to be fitted by an optimiser (revision 4)

Revision 4 consolidates revisions 2 and 3, the Opus review of revision 3, the three external reviews (gpt, gemini, Grok), and the decisions made since. Earlier files are kept: `PLAN_V3.md` (rev 2), `PLAN_V3_R3.md` (rev 3). Markers: **(decided)** = user decision; **[R4]** = changed in this revision; **[open]** = not yet decided.

## 1. Scope and goal
- **Domain v1:** upland northern hardwood and transition hardwood stands in southern and central New England, on **loam** (decided). Water is not limiting on these sites.
- **Living-tree stand-growth model.** Does not track deadwood, snags, decay or disturbance history. Not called an old-growth model.
- **Climate v1:** fixed climate normal, stated as stationary. Not a forecast. [open: fixed normal vs weather sequence; leaning fixed]
- **Starting stand:** [open: pasture vs advance regeneration]. Must be decided before phase 3.
- **Function:** a pure function of (parameters, site, seed, numerical configuration) returning annual stand history.

## 2. Principles
- **Light is the competing resource.** Water is at steady state (frequent rain, equilibrium soil moisture) (decided). Soil classes carry a drainage parameter that sets species-specific performance multipliers (decided). **[R4]** Drainage multipliers are **out of v1**: the values are not yet sourced (`DRAINAGE_DRAFT.md`), and v1 is loam only.
- **Roots** are a carbon sink with a stated return: nutrient uptake that scales with root mass (see §6).
- **Six configuration categories**, each with its own rule: (1) physical constants, fixed and sourced; (2) empirical traits, sourced with uncertainty kept visible; (3) site observations, from maps; (4) fitted unknowns, with prior and calibration status; (5) numerical configuration, tested for convergence, not cited; (6) execution configuration, recorded in the run manifest.
- **Fitted unknowns: at most ten.** Per-species differences use a hierarchy (§5). Anything beyond ten, including hidden ones, is counted and reported.
- **No magic constants.** A value without a source is an unknown or is removed.
- **Mechanisms are verified independently** and their uncertainty stays visible through calibration. Fitting does not hide defects.
- **Single code path:** single-tree, synthetic-canopy, patch and full-stand runs use the same biological code.

## 3. Data roles
Each observation has exactly one role:
- **Parameter source:** constrains a fixed parameter. Never a target.
- **Development benchmark:** used while debugging a mechanism. Never a pass criterion for the final model.
- **Calibration target:** used by the optimiser.
- **Locked validation:** evaluated once, against a frozen model, never used to tune.

**Calibration data (now):**
- Professor's seedling description: expert, weak.
- Holleran statements: expert, weak.
- NE-RP-578 (SIMTIM output): **model comparison**, not observation.
- **GTR-NRS-132** (Leak, Yamasaki & Holleran 2014, Northeast northern-hardwood guide): site index and tables. Citation confirmed by web search. Whether Table 17 is measured or SIMTIM output is **unverified**; if it is SIMTIM-derived, it moves to model comparison. (RB-NRS-132, the Indiana forest summary, is a different series and is not used.)
- FIA state medians: cross-sectional; one-sided only where harvests lower values. Treated as distribution constraints, not trajectories.

**Locked validation (to be sourced):** plot-level remeasured growth and mortality (Hubbard Brook, Bartlett, Harvard Forest, FIA remeasurement plots), split by plot and site, not by publication. Until these exist, no fit is declared validated.

**Canham et al. 1994** is a parameter source for crown transmission and for foliage-distribution comparison. It cannot also be the test of the crown model.

## 4. Validation levels
- **Level 1, numerical:** analytic light cases; energy conservation; ray and sun-sample convergence; dimensional consistency; carbon closure; continuity across the seedling-to-tree handover.
- **Level 2, process:** canopy transmission, photosynthetic and growth response, mortality, each against independent measured process data.
- **Level 3, system:** stand patterns and trajectories against locked data.
Passing one level does not establish the next.

## 5. Unknowns and sourced values

**Fitted unknowns (ten maximum; now eleven, see note):** (note [R7]: the diffuse share below is added as an eleventh tuned variable at the user's request, range 0.1–0.5 [ph]. This exceeds the cap of ten and is reported as such.)

| Unknown | Range | Source of range |
|---|---|---|
| Site fertility multiplier on photosynthetic capacity | 0.5–1.2 | Site classes (GTR-NRS-132) |
| Stem allocation fraction | 0.2–0.45 | Litton et al. 2007 |
| Fine-root:leaf mass ratio | 0.5–1.5 | Litton et al. 2007 |
| Fine-root turnover | 0.5–1.5 /yr | Gill & Jackson 2000 |
| Reserve before death | 1–5 years of maintenance | Richardson et al. 2013 |
| Shade height:diameter plasticity | 0–1 | Purves et al. 2007 |
| Crown lateral plasticity | 0–1 | Purves et al. 2007 |
| Effective seed input (seed rain × seedling survival, combined) | 10³–10⁵ /ac/yr, log scale | Ribbens et al. 1994 |
| Background mortality | 0.3–1.5 %/yr | Runkle 1982; Lorimer & Frelich 1989 |
| Extinction or clumping multiplier on crown transmission | 0.7–1.3 | Structural; report if it moves |

**Counted but not fitted [R4]:** the per-species deviations δ_s (bounded by sourced ranges); the seed-kernel scale and mast frequency (sourced where possible, otherwise fitted and counted toward the ten); the self-pruning rule (no separate parameter, see §6); the height:diameter structural ratio (sourced).

**Per-species hierarchy:** θ_s = θ_shared + δ_s. θ_shared is fitted (a few values). δ_s is bounded by sourced ranges (TRY, GLOPNET, silvics). v1 species: sugar maple, American beech, yellow birch, red maple, white ash, red oak, eastern hemlock, white pine. Collapse to functional types where data are thin; collapse rules written before fitting. [R4] Red-team reviewers estimate 12–25 unknowns if every species is free; this design holds the free count at ten and reports δ_s uncertainty.

**Sourced (fixed, uncertainty visible):** Amax and dark respiration (Ellsworth & Reich 1993; Walters & Reich); quantum yield 0.04–0.06; leaf mass per area and leaf lifespan (TRY, GLOPNET); construction cost 1.2–1.5 g glucose per g (Poorter); sapwood respiration with Q10 = 2 (Ryan 1991); wood density (Miles & Smith 2009); single-crown transmission (Canham et al. 1994); crown allometry (SORTIE; Bechtold 2004); leaf-on and leaf-off dates (Hubbard Brook phenology); diffuse fraction (NSRDB); latitude 44° N.

**Dropped from `params.rs`:** vigor, disease and foliage terms; light death and light requirement; self-thinning and SDI onset; age-tolerance; crown-width light terms and crown-ratio loss; seedling release and slow-growth terms; germination light terms; establishment light threshold and seedling survival; height, growth and diameter-factor multipliers. SDI_MAX is a check only.

**Provenance:** each sourced value records table or page, population and method. A citation does not show the value was applied correctly.

## 6. Architecture

### 6.1 Light (Rust)
- **Crowns [R4]:** conifers as cones (hemlock: apex up; test geometry base 6 m, apex 20 m, base radius 3.5 m) (decided). Deciduous crowns as ellipsoids with a shell foliage profile set by shade tolerance (per-species output, not leaf habit). Crown shape, foliage density profile, clumping and trunk interception are specified before phase 1 (phase-0 blocker).
- **Ray attribution:** entry and exit per crown along each ray; Beer–Lambert per chord: T_in × (1 − e^(−K·chord)). Analytic intersection for ellipsoids and cones in the engine. (The clump experiments use numerical ray marching at 0.2 m steps; the engine must use analytic intersection.)
- **Light interface frozen in phase 0 [R4]:** input = crown envelopes plus leaf area per layer; output = absorbed PAR per tree per layer, per pass. The foliage profile is an input, so phase 1 can be tested across several profiles without waiting for phase 2.

**Sun passes**
- **Spring leaf-off pass (decided):** one sun position, solar noon (12:00 local solar time) on a representative leaf-off date. Default mid-April [open: confirm date]. Deciduous crowns transparent, conifers opaque. Overhead is rejected: it is not physically reachable at 44° N, and it misplaces shadows.
- **[R5] Spring germination pass uses the two-pass SE + SW approximation at solar-noon altitude** (user). Acceptable because deciduous crowns are absent and small placement errors are corrected by the summer pass. Must be tested on hemlock stems, where conifer crowns stay opaque in spring. [LOCKED by user: two-pass SE+SW at solar-noon altitude is the spring method. Accepted risks: closed-canopy floor-light bias and no hemlock-stem test. If testing later shows this matters, add a third pass at solar noon.]
- **Leaf-on passes, production approximation (decided):** two passes from SE and SW (±45° from south), each at solar-noon altitude, each carrying half the day's weight. Single solar-noon pass is the fallback. Pushing the altitude up or down from noon is worse (tested on a five-tree clump, equinox and solstice).
- **[R5] Summer pass is the full jittered sweep, not the approximation** (user). Jitter in both time of day and month (e.g. 2:17 pm in March, 2:47 pm in August). Strata = month × hour block; one sample per stratum per year; [R6] Direction count is set by convergence, not fixed: light through small canopy holes needs direction spacing finer than the hole's acceptance angle (estimate 3–5°, so about 100–300 directions a year, to be tested). Rotation across years remains. The two-pass approximation is for spring germination only. [R6] The 24–48 figure is withdrawn; it is too few to resolve holes. Weight by sin(altitude) × dt.
- **Diffuse light [open]:** overcast sky with 16–46 directions, with a convergence test. First estimate the total diffuse volume to decide whether a per-cell calculation is worth it.
- **Seedling floor-light map:** the same underlying radiation field, sampled at seedling positions, not a separate physical model. Continuity test at the handover (§6.1 Level 1).

**Cost [R4]:** production runs 3 sun directions per year (2 leaf-on, 1 spring) plus diffuse directions. The earlier estimate of 300–400 directions per year applied to the full sweep and no longer applies to production. Phase 1 re-benchmarks.

### 6.2 Carbon (Rust)
Closed budget in named units:
- Incident PAR in mol photons per m² per year; absorbed PAR in mol per m² leaf; photosynthetic carbon in g C per year; biomass in g dry matter; leaf area in m²; stored carbon in g C. Carbon-to-dry-mass conversions are explicit.
- **Photosynthesis:** saturating response applied per layer before summing, never to crown-averaged light. Per-species light response; functional form fixed in phase 2.
- **Respiration:** maintenance on living tissue only (temperature-dependent); construction on new growth; roots separate. No respiration on heartwood or dead wood.
- **Turnover:** leaves and fine roots, with the rates in §5.
- **Reserve:** stored carbon with a maximum that scales with size; a rule for mobilisation before leaf-out; cannot go negative without a defined consequence.
- **Root return [R4]:** fine-root uptake is a function of root mass, saturating (a root mass with no uptake is removed from the budget). Fertility multiplier sets the maximum; root mass sets how much of it is reached. [open: the exact saturating form]
- **Leaf economics:** a leaf layer is kept only if its light times lifespan pays back construction plus support cost (branches and fine roots included, dark respiration included).
- **Crown base [R4]:** lower layers that fail to pay back are removed by the leaf-economics rule. There is no separate self-pruning parameter (the rule is the same mechanism; a second rule would double-count).
- **Substeps:** each year has a few physiological substeps (spring, leaf-on, autumn), so leaves cannot finance their own construction before they exist. Tested: does a coarser step change results.

### 6.3 Allocation (Rust)
- Stem allocation fraction (unknown). Height:diameter bounded by a sourced structural ratio per species and by shade plasticity (unknown).
- Crown lateral growth into freed space: crown plasticity (unknown). **[R4]** Rule form: [open] (phase-0 spec item; Purves et al. 2007 give plasticity values).
- **Site index [R4]:** not a direct input. Fertility multiplier (fitted) sets photosynthetic capacity. Site index is an output, checked against SI 50, 60, 70 curves in phase 6, or in phase 3 only as a small fertility fit. The Carmean height curve is replaced, but its height constraints stay as structural checks.

### 6.4 Mortality (Rust)
- **Hazard, not threshold:** P(death in year t) = 1 − exp(−λ_t).
- **[R4] One role per source.** Kobe et al. 1995 supplies the hazard's shape: growth-history dependence and shade tolerance. It is not also a shape check. Shape checks use Pacala et al. 1994, 1996 and Kobe 1995 in the validation tests (Level 2), not as hazard inputs.
- **Reserve status [R4]:** it enters λ_t once, through the starvation term. Not duplicated in other terms.
- **Background mortality** is one fitted unknown.
- Starvation, background and size terms are kept separate and checked for double counting.

### 6.5 Stand dynamics (Rust)
- **Germination:** not light-limited; all ground can germinate.
- **Survival (decided, spring pass reinstated):** depends on the spring leaf-off light and the summer light each seedling receives.
- **Seed supply [R4]:** a dispersal kernel from seed trees, including seed trees outside the plot (boundary rule [open]), with mast-year variation. Not unlimited availability.
- **Seedling competition:** explicit self-shading and later-germinant competition at high density.
- **Cohorts:** group seedlings only where light and competitive conditions are similar. Individuals are kept once growth diverges.
- **Deer browse:** not modelled in v1 (decided). Stated as a limitation. The seed-input unknown must not absorb it. The E1 target (10,000 trees per acre at 10 years, which assumes unbrowsed regeneration) is **dropped or widened** [R4, default: widen to a range the model can meet without browse; confirm].
- **Disturbance:** undisturbed or minimally disturbed succession. Gap formation and stand-level disturbance are excluded and stated.

### 6.6 Output
Annual tree records (carbon budget, reserve, leaf area, crown dimensions, light received and absorbed per pass, allocation, mortality cause, recruitment), annual stand summaries, and light maps for debugging. Not only CSV at target ages.

### 6.7 Interface, manifest, streams and verification [R4 — moved to phase 1]
- **CLI:** `sim run --params P --site S --years N --seed K --out DIR`, plus `sim validate`, `sim verify`, `sim inspect-run`, `sim benchmark`, `sim compare`, `sim export-manifest`.
- **`sim verify` invariants:** carbon closure; non-negative biomass and leaf area; valid crown dimensions; no impossible growth; valid tree IDs; consistent coordinates; no orphaned cohort state; energy conservation; height:diameter within bounds.
- **Registry (one file):** each parameter has name, unit, category, valid domain, prior or fixed value, species applicability, provenance, conversion, dependencies, calibration status, uncertainty. Dependency checks: leaf area and leaf mass per area imply plausible biomass; reserve capacity fits within tissue mass; crown geometry gives non-negative dimensions.
- **Run manifest:** a hash of a canonical manifest covering the parameter file and registry version, model source and build, site and initial stand data, species configuration, duration and time step, spatial resolution and tiling, sun and sky sampling configuration, seed, and numerical configuration. Results keep the manifest.
- **Random streams:** independent deterministic streams per process (mortality, seed arrival, sun jitter). Adding a tree does not change another tree's draws. Common random numbers across parameter sets in a batch.

## 7. Specification before code [R4]
Phase 0 writes the mathematical specification: state variables, units, every equation, substep and annual timing, carbon pools and transfers, crown and foliage geometry, allometry, the mortality hazard, the recruitment rule, and the frozen light interface. Each equation is dimensionally checked.

## 8. Evaluation

**Mechanistic gates (Level 1 and 2):**
- Energy conservation: absorbed plus floor equals incoming, within 1%.
- Stable under grid halving and 3×3 tiling, within 2%.
- Dense-plantation light cap: basal area levels off.
- Single-crown transmission checked against Canham et al. 1994 **as a source**. [R4] Not a pass criterion (it is also a parameter source).
- Two overlapping crowns partition light without creating energy.
- Sun approximation: two-pass SE+SW at noon altitude matches the reference sweep better than the single pass and the overhead pass, on real stem maps and across seasons (tests of §6.1).
- Hemlock floor darker than deciduous under matched foliage, compared separately in summer and winter.
- **Compensation light, sugar maple seedlings (about 1–2%) and floor light under closed sugar maple (1–5%) are development benchmarks** [R4]. They guide debugging and are not pass criteria.
- Height:diameter rises in shade.

**Red-team scenarios (before any calibrated run):** one large sugar maple in an empty plot; one seedling under an opaque canopy; seedling released from shade; two identical overlapping crowns; dense stand in leaf-off; dense stand followed by a large gap; 200 years without recruitment; one mast year then poor seed years; high density then self-thinning; several species with very different shade tolerance; identical inputs on CPU and GPU. Plus: the immortal tree (unbounded light); the starvation tree (20 years under dense canopy); the perfect replacement forest (clear-cut then regeneration); the zero-carbon test (assimilation set to zero, no hidden growth); radiation conservation under increasing foliage density. [R4] The water-contrast scenario (dry south vs moist north at equal light) is removed; water is steady state.

**Stand gates (Level 3, after dynamics run):** leaf area index 4–7 as an output; Reineke slope checked only on fully stocked, even-aged, single-species control stands; stand GPP about 1200–1500 g C/m²/yr (Harvard Forest eddy flux); NPP about 10–13 t/ha/yr (Whittaker 1974); no unbounded reserve, negative structural biomass, perpetual leaf-area expansion, recruitment without seed, or spontaneous species.

**Calibration grouping:** targets grouped as structure (BA, QMD), height and site index, density, recruitment. Group-level scores are reported, so correlated targets do not count one discrepancy several times. Dominant height and site index are one group.

**Plausibility:** I = |model − data| / √(σ²_obs + σ²_process + σ²_numerical + σ²_parameter). σ_process from seed replicates; σ_numerical from convergence tests; structural error not inflated into σ. Expert and relayed statements get wide σ. Report the full distribution, maximum, signed residuals, residual patterns by species, age and site, and the count near failure. A set is plausible if its second-largest implausibility is ≤ 3 and no group is far off.

## 9. Optimiser harness
- Python, drives the Rust binary. Parallel workers. Cache keyed by manifest hash. Full logs.
- **Replicates [R4]:** the four stands in a run are seed replicates. Each design point therefore needs 4–5 seeds in total, not 3–5 extra per stand.
- **Stage A:** Morris screening, about 20 trajectories. Screen from several starts. Use μ* and σ, not only the average effect.
- **Stage B:** maximin Latin hypercube of 150–300 design points, Gaussian-process emulator on summary outputs (not full histories), history matching in waves. Emulator accuracy checked against held-out full runs in each regime. No region is ruled out until the emulator's accuracy there is shown.
- **Stage C:** an ensemble, not a single best set. Report what the non-implausible ensemble leaves uncertain. Check across seeds and site classes.
- **Structural fault rule:** a parameter at a bound is diagnostic. Report its sensitivity, correlations and fit under widened or alternative priors before deciding. Do not widen automatically; do not declare a structural fault automatically.
- **Budget [R4, corrected]:** a wave of 300 design points × 4–5 seeds is 1,200–1,500 four-stand runs, which is 4,800–7,500 stand-runs of 230 years, or about 1.1–1.7 million stand-years per wave. Including Morris, three waves and stage C, the total is about 3–5 million stand-years. **Targets are stated with a core count and a wall-clock limit** [open: e.g. 16 cores, 3 days]. At 0.5 s per stand-year, that is about 1.5–3 days on 16 cores. At 2 s it is 6–12 days, which triggers re-scoping. **Time year 10 (dense young stand, the costliest year), not year 150.** Phase 1 measures the real cost.

## 10. Phases and gates [R4]
Phases are revisited, not locked. Integrated tests run early. Manifest, random streams and `sim verify` are in phase 1, so every earlier gate can be re-run as a regression suite.

0. **Specification and clean-up.** Mathematical specification (§7). Frozen light interface and carbon interface. Registry populated with provenance. BRIEF.md cleaned (stale text at its lines 7, 16, 37, 58–61). Cheap tests on the current engine: seed variance across 10 seeds; target correlation across the 261 existing runs; timing of the existing ray tracer on 10,000 crowns. Gate: specification reviewed; interfaces frozen; test results recorded.
1. **Light, integration, interfaces.** Analytic cone and ellipsoid intersection; spring pass; two-pass leaf-on approximation; reference sweep (stratified, jittered, rotated strata); diffuse estimate; floor map. Manifest, random streams and `sim verify`. Gate: Level 1 light checks pass (energy, convergence, handover continuity); approximation tests pass on real stem maps; cost measured against budget.
2. **Single-tree end-to-end.** Loop: tree state → crown geometry → light → photosynthesis → allocation → growth → updated geometry. One tree in full sun, shade, and a seasonal cycle. Gate on shape and sign: positive balance in full sun; compensation light in the literature range; height:diameter rising in shade; reserve behaviour over several poor years; release response; root return tested with and without. No fit to the professor's numbers.
3. **Stand dynamics.** Seedling cohorts, seed kernel, self-shading, mortality hazard, background mortality. Gate: stand gates pass; red-team scenarios pass. Starting stand decided.
4. **Synthetic-truth harness** (can start now against the current engine). Gate: recovers known unknowns from synthetic data.
5. **Site and drainage.** Fertility and site-index checks; drainage multipliers if sourced; soil classes beyond loam. Gate: site index output checked against SI 50, 60, 70.
6. **Fit and validate.** Fit on calibration targets; evaluate once on locked validation data. Gate: held-out scores within calibration bounds; every unknown's value, bound status and ensemble reported.
7. **Acceleration.** CPU is the reference. GPU and browser after phase 6 (decided: deferred). Gate: stands equivalent in distribution across seeds, not identical.

## 11. Risks and cheapest tests
1. **Runtime.** Time the existing ray tracer on 10,000 crowns; re-benchmark the production approximation. Phase 0 and 1.
2. **Energy or growth cap fails.** Dense plantation with Canham k. Phase 1.
3. **Ten unknowns not identifiable, or seed noise swamps the targets.** Seed variance; target correlation across 261 runs. Phase 0.
4. **Compensating errors.** Optimiser hits aggregate targets through wrong mechanisms. Level 2 process checks and red-team scenarios before stand fitting.
5. **Roots and leaf economics undefined.** Single-tree test with and without root return. Phase 2.
6. **Handover discontinuity** between floor map and ray trace. Continuity sweep. Phase 1.
7. **Sun approximation fails on real stems or across seasons.** Test on real stem maps and a full leaf-on season. Phase 1.

## 12. Decisions made
- Water at steady state; loam first. (decided)
- Drainage multipliers out of v1. [R4] (default, from the Opus review)
- Full sun sweep is the reference; production uses the two-pass approximation. (decided design; production choice [open: confirm])
- Overhead sun rejected; pushed-up and pushed-down altitudes rejected; solar noon is the best single pass. (decided by tests)
- Two leaf-on passes from SE and SW at ±45°, noon altitude, half weight each. (decided)
- Spring leaf-off pass: one solar-noon sun, mid-April default. (decided)
- Hemlock crowns are cones. (decided)
- Two light passes a year: spring leaf-off and leaf-on. (decided, reversing the earlier skip)
- Stratified, jittered reference sweep, seeded from run seed and year. (decided)
- CPU is the reference; GPU and browser deferred until after validation. (decided)
- Browse, drought and frost heave excluded in v1. (decided)

## 13. Open items
1. Crown geometry and foliage density per species beyond hemlock (phase-0 blocker).
2. Crown lateral growth rule form.
3. Diffuse volume estimate and sky-direction count (convergence test).
4. Saturating form of root uptake.
5. Seed-source kernel and mast-year model: data source.
6. Starting stand: pasture or advance regeneration.
7. Climate: fixed normal vs weather sequence.
8. E1 target: drop or widen.
9. Drainage multiplier sources: read the full Silvics chapters (`DRAINAGE_DRAFT.md`).
10. Verify whether NRS-132 Table 17 is measured or SIMTIM output.
11. Locked validation datasets to request first.
12. Core count and wall-clock limit for the optimiser budget.
13. Spring pass date (default mid-April).
14. Confirm two-pass production approximation versus the full sweep in production.
15. Stem-map test data (real stands) for the approximation test.
