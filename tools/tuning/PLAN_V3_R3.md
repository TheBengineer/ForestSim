# Plan: light-first stand simulator, built to be fitted by an optimiser (revision 3)

Revision 3 folds in the Opus review of revision 2 and the three external reviews (gpt, gemini, Grok).
Revision 2 is kept as `PLAN_V3.md`. Changes are marked **[R3]**. Decisions by the user are marked **(decided)**.

## Scope and goal [R3]
- Domain v1: upland northern hardwood and transition hardwood stands in southern and central New England, on loam (**decided**). Water is not limiting on these sites.
- A living-tree stand-growth model. It does not track deadwood, snags, decay or disturbance history, so it is not called an old-growth model.
- Climate: a fixed climate normal in v1, stated as stationary. Not a forecast.
- One simulator grows stands from seedling to old growth, driven by absolute light, with a small set of fitted unknowns. It is a pure function of (parameters, site, seed, numerical configuration) returning annual stand history.

## Principles
- Light is the competing resource. Water is at steady state: frequent rain, equilibrium soil moisture (**decided**). Soil classes carry a drainage parameter that sets species-specific performance multipliers (**decided**), sourced from silvics drainage tolerance, not fitted.
- Roots are a carbon sink with a stated return (see Carbon). They are not a competition.
- Every configurable quantity is in one of six categories, each with a rule [R3]:
  1. Physical constants: fixed and sourced.
  2. Empirical traits: sourced, with uncertainty kept visible.
  3. Site observations: from maps or measurements.
  4. Fitted unknowns: explicit prior and calibration status.
  5. Numerical configuration (ray count, sky directions, grid, time step): tested for convergence, not cited.
  6. Execution configuration (seed, threads, paths): recorded in the run manifest.
- Fitted unknowns are capped at about ten. Per-species differences use a hierarchy (below). If more are needed, that is reported as a scope problem, not absorbed silently.
- No magic constants. A value without a source is an unknown or is removed.
- Mechanisms are verified independently, and their uncertainty stays visible through calibration. Fitting does not hide defects. [R3]

## Data roles [R3]
Each observation has exactly one role:
- **Parameter source:** constrains a fixed parameter. Not used as a target.
- **Development benchmark:** used while debugging a mechanism. Not a pass criterion for the final model.
- **Calibration target:** used by the optimiser.
- **Locked validation:** evaluated once against a frozen model. Never used to tune.

Canham et al. 1994 cannot be both the source for crown transmission and the test of it. Calibration data now: professor's seedling description (expert, weak); Holleran statements (expert, weak); NE-RP-578 SIMTIM output (model comparison, not observation); NRS-132 site index and tables (Leak, Yamasaki & Holleran 2014, a Northeast northern-hardwood guide; checked by web search); FIA state medians (cross-sectional, one-sided where harvests lower values).
Locked validation (to be sourced): plot-level remeasured growth and mortality (Hubbard Brook, Bartlett, Harvard Forest, FIA remeasurement plots), split by plot and site, not by publication.

## Validation levels [R3]
- **Level 1, numerical verification:** analytic light cases, energy conservation, ray convergence, dimensional consistency, carbon closure.
- **Level 2, process validation:** canopy transmission, photosynthetic and growth responses, mortality, each against independent measured process data.
- **Level 3, system validation:** stand-level patterns and trajectories against locked data.
Passing one level does not establish the next.

## Unknowns (fitted, ten maximum)
| Unknown | Range | Source of range |
|---|---|---|
| Site fertility multiplier on photosynthetic capacity | 0.5–1.2 | Site classes (NRS-132) |
| Stem allocation fraction | 0.2–0.45 | Litton et al. 2007 |
| Fine-root:leaf mass ratio | 0.5–1.5 | Litton et al. 2007 |
| Fine-root turnover | 0.5–1.5 /yr | Gill & Jackson 2000 |
| Reserve before death | 1–5 years of maintenance | Richardson et al. 2013 |
| Shade height:diameter plasticity | 0–1 | Purves et al. 2007 |
| Crown lateral plasticity | 0–1 | Purves et al. 2007 |
| Effective seed input (seed rain × seedling survival, combined) | 10³–10⁵ /ac/yr, log scale | Ribbens et al. 1994 |
| Background mortality | 0.3–1.5 %/yr | Runkle 1982; Lorimer & Frelich 1989 |
| Extinction or clumping multiplier on crown transmission | 0.7–1.3 | Structural; report if it moves |

**Per-species hierarchy [R3].** Species traits are θ_s = θ_shared + δ_s. θ_shared is fitted (a few values). δ_s is constrained by sourced ranges (TRY, GLOPNET, silvics) and not a free unknown unless sourcing fails. Reviewers estimate 12–25 unknowns if every species is free. The v1 species list is short (sugar maple, American beech, yellow birch, red maple, white ash, red oak, eastern hemlock, white pine), collapsed to functional types where data are thin. Collapse rules are written before fitting.

## Sourced (fixed, uncertainty kept visible) [R3]
Amax and dark respiration (Ellsworth & Reich 1993; Walters & Reich); quantum yield 0.04–0.06; leaf mass per area and leaf lifespan (TRY, GLOPNET); construction cost 1.2–1.5 g glucose per g (Poorter); sapwood respiration with Q10 = 2 (Ryan 1991); wood density (Miles & Smith 2009); single-crown transmission (Canham et al. 1994); crown allometry (SORTIE; Bechtold 2004); leaf-on and leaf-off dates (Hubbard Brook phenology); diffuse fraction (NSRDB); latitude; drainage tolerance multipliers per species × soil class (Burns & Honkala 1990; draft in `DRAINAGE_DRAFT.md`).

Each sourced value records its table, page or figure, population and method. A citation alone does not show a value was applied correctly.

**Dropped** from the current `params.rs`: vigor, disease and foliage terms; light death and light requirement; self-thinning and SDI onset; age-tolerance; crown-width light terms and crown-ratio loss; seedling release and slow-growth terms; germination light terms; establishment light threshold and seedling survival; the height, growth and diameter-factor multipliers. SDI_MAX becomes a check only.

## Architecture
1. **Light** (Rust). Two passes per year (**decided**): spring leaf-off (deciduous crowns transparent, conifers opaque) and leaf-on. **[R3 note, user]** The spring pass uses a single sun position: solar noon (12:00 local solar time) on one representative spring leaf-off date, so no sun sweep is run for it. Date to confirm (default: mid-April, before canopy leaf-out). Parallel sun rays from a grid of points, recording each crown's entry and exit, so partial transparency works (Beer–Lambert per crown chord). The sun path is sampled across each season, stratified (one per hour and week) and jittered each year, seeded from run seed and year (**decided**), weighted by beam irradiance times sine of altitude. Overcast diffuse from 16–46 sky directions, with a convergence test to pick the count [R3]; first estimate its total volume to decide whether it is worth the cost. Floor-light map for seedlings. CPU is the reference (**decided**).
   - **[R3] Crown representation** must be specified before implementation: geometry, foliage density profile per species (shell or volume, set by shade tolerance and leaf economics, not leaf habit), clumping, and branch and trunk interception.
   - **[R3] Seedling-to-tree handover:** seedlings use the floor-light map, larger trees use the ray trace. The light a tree receives must change smoothly across the handover. A jump is a Level 1 failure.
2. **Carbon** (Rust). A closed budget in named units [R3]:
   - Incident PAR in mol photons per m² per year; absorbed PAR in mol per m² leaf; photosynthetic carbon in g C per year; biomass in g dry matter; leaf area in m²; stored carbon in g C. Carbon-to-dry-mass conversions are explicit.
   - Photosynthesis: saturating response applied per layer before summing, not to crown-averaged light. Per-species light response. Functional form fixed in phase 2.
   - Maintenance respiration applies to living tissue only (not heartwood or dead wood), temperature-dependent. Construction respiration applies to new growth. Root respiration is separate.
   - Turnover of leaves and fine roots. A stored-carbon reserve with a maximum that scales with size, and a rule for mobilisation before leaf-out. Reserve cannot go negative without a defined consequence.
   - **[R3] Root return:** roots cost carbon. Their return is nutrient uptake, expressed through the fertility unknown. A root mass with no stated return is removed from the budget.
   - **[R3] Leaf economics:** a leaf layer is kept only if its light times lifespan pays back construction plus support cost (branches and fine roots, dark respiration included).
   - **[R3] Self-pruning:** a crown layer whose net balance is negative for N consecutive years abscises and the crown base rises. N is set in phase 2 and reported.
   - **[R3] Seasonal substeps:** an annual step contains a few physiological substeps (spring, leaf-on, autumn), so leaves cannot finance their own construction before they exist. Test whether fewer substeps change the result.
3. **Allocation** (Rust). Carbon balance sets height, diameter, leaf and root mass [R3]:
   - Stem allocation fraction (unknown). Height:diameter bounded by a structural ratio per species (sourced) and shade plasticity (unknown). Trees with unstable height:diameter fail the invariant check.
   - Crown lateral growth into freed space (crown plasticity unknown; Purves et al. 2007).
   - The Carmean curve is replaced, but its height constraints are kept as structural checks.
4. **Mortality** [R3]. A hazard, not a threshold: P(death in year t) = 1 − exp(−λ_t). λ_t depends on recent growth history, shade tolerance (Kobe et al. 1995), reserve status, size and background mortality. Starvation and background causes are separate terms, and their overlap is checked for double counting.
5. **Stand dynamics** (Rust). **[R3] Spring pass reinstated (decided):** germination is not light-limited (all ground can germinate), but survival depends on both the spring leaf-off light and the summer light each seedling receives. Spring light before canopy leaf-out separates hemlock, sugar maple and birch regeneration. Seed supply has a source limit: a dispersal kernel from seed trees, with mast-year variation, not unlimited availability. Seedling self-shading and later-germinant competition are explicit at high density.
   - **[R3] Cohorts** group seedlings only where light and competitive conditions are similar. Individuals are kept once their growth diverges.
   - **[R3] Deer browse** is not modelled in v1 (**decided**). Stated as a limitation, and the seed-input unknown must not absorb it.
   - **[R3] Disturbance:** v1 represents undisturbed or minimally disturbed succession. Background mortality is individual-level. Gap formation and stand-level disturbance are excluded and stated.
6. **Output** [R3]. Annual tree records (carbon budget, reserve, leaf area, crown dimensions, light received and absorbed, allocation, mortality cause, recruitment), annual stand summaries, and light maps for debugging. Not only CSV at target ages.
7. **Interface** (CLI). `sim run --params P --site S --years N --seed K --out DIR`, plus `sim validate`, `sim verify` (carbon conservation, non-negative biomass and leaf area, valid crown dimensions, no impossible growth, valid tree IDs, consistent coordinates, no orphaned cohort state, energy conservation), `sim inspect-run`, `sim benchmark`, `sim compare`, `sim export-manifest`. [R3]
8. **Registry** (one file). Each parameter has: name, unit, category, valid domain, prior or fixed value, species applicability, source with table and page, conversion formula, dependencies, calibration status, uncertainty. Dependency checks: leaf area and leaf mass per area imply plausible biomass; reserve capacity fits within maximum tissue mass; crown geometry gives non-negative dimensions. A range check alone is not enough. [R3]
9. **Run manifest and cache** [R3]. Each run is keyed by a hash of a canonical manifest: parameter file and registry version; model source and build version; site and initial stand data; species configuration; duration and time step; spatial resolution and tiling; sun and sky sampling configuration; seed; numerical configuration. Results keep the manifest or a durable reference to it.
10. **Random streams** [R3]. Independent deterministic streams per process (mortality, seed arrival, sun jitter), so adding one tree does not change another tree's draws. Common random numbers across parameter sets within an optimisation batch.

## Specification before code [R3]
Before phase 1, a mathematical specification is written: state variables, units, every equation, annual and substep timing, carbon pools and transfers, crown and foliage geometry, allometry, the mortality hazard and the recruitment rule. Each equation is dimensionally checked. This is the next milestone, ahead of the full light engine.

## Evaluation
- **Mechanistic gates** (Level 1 and 2, before fitting): energy conservation (absorbed plus floor equals incoming, within 1%); stable under grid halving and 3×3 tiling (within 2%); dense-plantation light cap (basal area levels off); single-crown transmission against Canham et al. 1994, used as a source, not as the test; floor light 1–5% under closed sugar maple (development benchmark); compensation light for sugar maple seedlings of about 1–2%; height:diameter rising in shade; two overlapping crowns partition light without creating energy; hemlock floor darker than deciduous under matched foliage, compared separately in summer and winter.
- **Red-team scenarios** before any calibrated run [R3]: one large sugar maple in an empty plot; one seedling under an opaque canopy; seedling released from shade; two identical overlapping crowns; dense stand in leaf-off; dense stand followed by a large gap; dry south-facing versus moist north-facing with equal light; 200 years without recruitment; one mast year then poor seed years; high density then self-thinning; several species with very different shade tolerance; identical inputs on CPU and GPU. Also: the immortal tree (unbounded light); the starvation tree (20 years under dense canopy); the perfect replacement forest (clear-cut then regeneration); the zero-carbon test (assimilation set to zero, no hidden growth); radiation conservation under increasing foliage density.
- **Stand gates** (Level 3, after dynamics run): leaf area index 4–7 as an output; Reineke slope checked only on fully stocked, even-aged, single-species control stands, not as a universal target [R3]; stand GPP about 1200–1500 g C/m²/yr (Harvard Forest eddy flux); NPP about 10–13 t/ha/yr (Whittaker 1974); no unbounded reserve, negative structural biomass, perpetual leaf-area expansion, recruitment without seed, or spontaneous species.
- **Shape checks** (not fitted): sapling growth–light curves (Pacala et al. 1994, 1996); growth–mortality (Kobe et al. 1995). Pacala et al. 1996 is the precedent for light-only competition in the Northeast, within its stated domain.
- **Calibration grouping** [R3]: targets are grouped (structure: BA and QMD; height and site index; density; recruitment). Group-level scores are reported, so correlated targets do not count one discrepancy several times. Dominant height and site index are one group.
- **Plausibility** [R3]: I = |model − data| / √(σ²_obs + σ²_process + σ²_numerical + σ²_parameter). σ_process comes from seed-to-seed replicates (3–5 seeds per design point). σ_numerical comes from convergence tests. Structural error is not inflated into σ. Expert and relayed statements get wide σ. Report the full distribution, maximum, signed residuals, residual patterns by species, age and site, and the count of targets near failure. A parameter set is plausible if its second-largest implausibility is ≤ 3 and no group is far off.

## Optimiser harness
- Python, drives the Rust binary. Parallel workers. Cache keyed by manifest hash. Full log.
- **Replicates [R3]:** 3–5 seeds per parameter vector in stage B, so the emulator fits the mean and the seed variance.
- Stage A: Morris screening, about 20 trajectories. Screen from several starts and check the retained set is stable. Use μ* and σ, not only average effect, so interaction-dominated parameters are not dropped.
- Stage B: maximin Latin hypercube of 150–300 design points (×3–5 seeds), a Gaussian-process emulator on summary outputs (not full histories), history matching in waves. Emulator accuracy is checked against held-out full runs in each regime. An emulator cannot rule out a region until its accuracy there is shown.
- Stage C: an ensemble, not one best set. Keep the non-implausible ensemble and report what it leaves uncertain. Check across seeds at SI 50, 60 and 70 and across site classes.
- **Structural fault rule [R3]:** a parameter at a bound is diagnostic, not a conclusion. Report its sensitivity, correlations, and fit under widened or alternative priors before deciding. Do not widen automatically, and do not declare a structural fault automatically.
- **Budget [R3]:** 300 design points × 3–5 seeds × about 4 stands is 3,600–6,000 stand-runs per wave. Phase 1 measures seconds per stand-year. The target is 0.5 s per stand-year. Above 2 s, the plan is re-scoped before the optimiser is built.

## Phases and gates [R3]
Gates are per mechanism, and integrated tests run early. Phases are revisited, not locked.

0. **Specification and clean-up.** Write the mathematical specification. Populate the registry with provenance. Rewrite BRIEF.md to remove stale text. Run the cheap tests on the current engine: seed variance across 10 seeds; target correlation across the 261 existing runs; timing of the existing ray tracer on 10,000 crowns. Gate: specification reviewed, registry complete, test results recorded.
1. **Light and integration.** Parallel rays, sun sweep with jitter, spring and leaf-on passes, overcast diffuse, floor map. Gate: Level 1 light checks pass, including continuity across the handover; cost measured against the budget.
2. **Single-tree end-to-end.** Minimal loop: tree state → crown geometry → light → photosynthesis → allocation → growth → updated geometry, for one tree in full sun, shade, and a seasonal cycle. Gate on shape and sign: positive balance in full sun; compensation light in the literature range; height:diameter rising in shade; reserve behaviour over several poor years; release response; root return tested with and without. No fit to the professor's numbers yet.
3. **Stand dynamics and site.** Seedling cohorts, seed-source kernel, self-shading, mortality hazard, background mortality, fertility and drainage multipliers. Gate: stand gates pass; site index output checked against SI 50, 60, 70; red-team scenarios pass.
4. **Interface, manifest, registry.** CLI, validation, verify command, manifest and cache, deterministic output. Gate: same seed, same output on two machines within tolerance; bitwise on the same target.
5. **Optimiser harness.** Screening and emulation on synthetic truth. Gate: recovers known unknowns from synthetic data.
6. **Fit and validate.** Fit on calibration targets. Evaluate once on locked validation data. Gate: held-out scores within calibration bounds. Report every unknown's value, bound status and ensemble.
7. **Acceleration.** CPU is the reference. GPU and browser builds only after phase 6 passes (**decided**: deferred). Gate: stands equivalent in distribution across seeds.

## Risks and cheapest tests [R3]
1. **Runtime.** Time the existing ray tracer on 10,000 crowns. Phase 0.
2. **Energy or growth cap fails.** Synthetic dense plantation with Canham k. Phase 1.
3. **Ten unknowns not identifiable, or seed noise swamps the bands.** Seed variance; target correlation across 261 runs. Phase 0.
4. **Compensating errors.** The optimiser hits aggregate targets through wrong mechanisms. Process-level Level 2 checks and red-team scenarios before stand fitting.
5. **Roots and self-pruning undefined.** Single-tree test with and without root return. Phase 2.
6. **Seedling-to-tree handover discontinuity.** Light continuity sweep across the threshold. Phase 1.

## Decisions made
- Sun approximation (**decided**): two passes from SE and SW (±45° from south), each at solar-noon altitude and half the day's weight. Single solar-noon pass is the fallback. Overhead and pushed-up altitudes are rejected (see BRIEF.md, clump tests).
- Water at steady state; drainage as species × soil-class multipliers; loam first. (**decided**)
- Full sun sweep, not a fixed 60° sun. (**decided**)
- Overcast diffuse included; total volume estimated first. (**decided**)
- Two light passes per year: spring leaf-off and leaf-on. (**decided**, reversing the earlier skip)
- Stratified, jittered sun sampling, seeded from run seed and year. (**decided**)
- CPU reference; GPU and browser later, matching CPU within tolerance. (**decided**)
- Browse, drought and frost heave excluded in v1. (**decided**)
- Single-tree and stand runs share the same biological code. [R3]

## Open questions
1. Crown geometry and foliage density per species: which representation (phase 1 blocker).
2. Seed-source kernel and mast-year model: which data.
3. Climate: fixed normal (leaning) or weather sequence for v1.
4. Drainage multiplier values: source chapters still to be read (`DRAINAGE_DRAFT.md`).
5. Self-pruning N and substep count: set in phase 2.
6. Locked validation datasets to request first (Hubbard Brook, Bartlett, Harvard Forest, FIA remeasurements).
