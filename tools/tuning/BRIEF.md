# Brief: a light-first model of New England stands, and the design to tune it

## What we have learned
1. **Light is the resource that matters.** Water is not limiting in New England except at extreme sites (very high altitude, very shallow ledge). Drainage is a soil property. So the variables that differ across the landscape are soil (fertility, depth, drainage, water-holding) and the light a site receives. Regional sunlight is treated as constant.
2. **A tree interacts with its neighbours only through shading its crown.** Root competition is not modelled.
3. **Crowns are partly transparent.** Light is absorbed through successive layers of foliage, and a layer that receives more light carries more leaves (crown shyness). Solid ellipsoids that intersect are an acceptable approximation because light strikes the outer surfaces and is split between trees.
4. **Crown light can be measured by rendering.** A ray from a crown centre gives the transmittance at one point, not the area a crown intercepts; an ID buffer measures intercepted area, which is what a carbon budget needs. An ID buffer (each tree drawn in a unique colour, foliage black, stand tiled 3×3), with a camera swept along the sun's arc, gives the sunlight each crown receives. A checkerboard of foliage pixels approximates partial transmission. This is the same quantity the ray-traced light in `sphere.rs` computes.
5. **Self-thinning should emerge from light.** A tree dies when the light it intercepts is too little to keep its crown, and the stand's total intercepted light limits how many trees survive. That replaces the self-thinning rate, the size cut-offs and the vigor and disease constants with physical quantities.

## Things we may have missed
- **Diffuse light.** The sun-arc sweep gives direct beam only. Under overcast skies, and for understory light generally, diffuse sky light is a large share of what reaches the forest floor. The sweep needs a sky term (for example, sampled hemisphere directions with cosine weighting), or the understory light is underestimated.
- **Slope, aspect and elevation.** "Constant sunlight across New England" holds for latitude alone (about 41° to 47.5° N), but not for slope and aspect. A north slope can receive far less direct light than a south slope, and that is a site property that belongs next to soil. Elevation also changes temperature and season length.
- **Growing season and temperature.** Growing degree days and frost-free days limit species and growth rate. They are climate properties, not water, and they should set the site index or growth potential.
- **Carbon balance as the mortality mechanism.** Mortality is most physically expressed as a negative carbon balance: photosynthesis from intercepted light, minus maintenance respiration (roughly proportional to leaf and sapwood mass). This would replace the vigor, disease and light-death constants with one budget, and SORTIE instead uses empirical growth-to-mortality functions fitted to field data (Kobe et al. 1995), which are the useful sources for New England species.
- **Light response is not linear.** Photosynthesis saturates at high light, and a tree has a compensation point below which it loses carbon. Growth should use a saturating light-response curve, and species shade tolerance is the parameters of that curve. This is the physical content of "shade tolerance", and the literature has it for many species.
- **Leaf area saturates.** A stand can hold a maximum leaf area per acre (northern hardwood leaf area index is commonly reported near 5 to 7). Once a stand is near that limit, intercepted light is shared, and self-thinning follows. This is a physical upper bound on the number of crowns, not a fitted constant.
- **Leaf-on phenology.** Deciduous trees intercept light only in leaf-on months, and leaf-off spring light reaches the understory, which matters for seedling survival. The light model should integrate over the season, not one day.
- **Understory vegetation.** Ferns, hobblebush and other ground vegetation compete for light, and deer browse controls seedling survival in many New England stands. Neither is light from crowns, but both change seedling outcomes and so the 10,000-to-actual drop in the expert's description.
- **Disturbance and browse mortality.** Wind, ice, insects, disease, and deer browse are mortality sources outside the light model. They should be named and set to literature rates, or left out and stated as a limit.
- **Seed supply.** Seed rain, seed predation and seedbank are a placeholder (1400 per acre per year). They set how fast a pasture fills, and they are not in the light model.

## Data we have for grading
- Professor's seedling description (4–6 in in years 1–2; 1–2 ft/yr for about 10 years; 7 ft and 0.5 in shaded at 10 years; 15 ft and 2 in in full sun).
- Expert statements (about 10,000 trees per acre at 10 years, most 0.5 in; typical DBH 4 in at 20 years).
- NE-578 / SIMTIM basal areas (SI 60, unthinned), NRS-132 Table 17 overstory DBH, FIA state ranges by age class (trees 5 in and up).
- Limits: the FIA stands have harvest histories and mixed species, and the model values are simulations. Treat them as bands, not measurements.

## Proposed structure of the light model
1. Per-tree crown light from the render or ray trace, direct and diffuse, over the leaf-on season, at a site's latitude, slope and aspect.
2. Photosynthesis from light, with a saturating response per species (shade tolerance as curve parameters).
3. Carbon balance = photosynthesis − maintenance respiration (leaf and sapwood mass).
4. Diameter and height growth from positive carbon balance; crown and leaf mass follow the balance layer by layer.
5. Mortality from negative carbon balance, plus stated background rates for browse, wind and disease.
6. Seedlings enter from seed supply, and survive only if their own carbon balance is positive.

## Parameters: what to tune and what to source
- **Source from literature (fixed):** species light response, respiration rates, leaf area per unit mass, latitude, leaf-on months, crown extinction, FVS-NE growth coefficients.
- **Site variables (set per site, from maps):** soil depth, fertility, drainage (as a soil property), slope, aspect, elevation.
- **Tune (few, interpretable):** the ones with no published value after the literature pass, each with a stated physical meaning.

## Design goals for the next design of experiments
- Fewer free parameters, each with a physical meaning and a range from the literature.
- Grade against the data bands above, with the largest-miss feasibility rule and per-target scores.
- Sensitivity first (screening), then a small fit (about 6 to 10 factors), then a check with several stand seeds.
- Report any parameter at a bound as a structural fault.
- Treat a fit that needs a magic constant as a failure of the model, not a success.

## Review findings (Opus, second round; hand-back in the session)
- The current growth is potential rate times relative light, with no cap from stand basal area or absolute intercepted light, so nothing limits stand growth. Growth must be driven by absolute intercepted energy.
- Crown extinction is far too low: the deciduous value gives about 58% transmission through a 6 m crown. Canham et al. (1994) report a few percent under single crowns. The value needs checking against the source before use.
- Sun samples are unweighted; they should be weighted by beam energy times sin(altitude). A checkerboard gives fixed transmission, not Beer-Lambert; use alpha = 1 - exp(-k * chord).
- Height still follows the Carmean curve, so carbon does not set allocation. The shade DBH miss (1.05 in against 0.5) is an allocation problem.
- The carbon budget needs leaf and fine-root turnover, construction respiration and a stored-carbon reserve.
- Light-driven terms that a carbon budget would double-count: SHADE_MORT_PCT, light_death, vigor disease, foliage, the SDI thinning term and the age-tolerance factor. An imposed leaf-area ceiling counts the same constraint twice; use LAI 5-7 as a check on output.
- Targets: each needs its own sigma (implausibility scoring). NE-578 and NRS-132 are simulations of regenerated stands with advance growth; old fields start after a 5-20 year lag. FIA is partly harvested, so its BA and sawtimber targets should be one-sided (model at or above FIA).
- Sequence: (1) prove the light cap with a unit test on a dense plantation; (2) build a sourced parameter table with species, unit, range and citation; (3) fix the targets and add emergent checks (LAI 4-7, Reineke slope near -1.6, 1-5% light under closed sugar maple).

## Sun geometry for the fast light model
- Representative direct beam: sun altitude 60 degrees above the horizon (SUMMER_SUN_ALT_DEG = 60, from the viewer brief). The engine already uses this value.
- Path length through a layer is 1 / sin(60 deg) = 1.155 times its thickness. A layer at height h shifts its shadow by h / tan(60 deg) = 0.577 h along the sun's azimuth.
- Azimuths sweep across the day (the current model uses three, at -45, 0 and +45 degrees from south). The fast model should use the same sweep, energy-weighted by sin(altitude).
- Diffuse light is still needed on top of the direct beam.

## Decisions (user, latest round)
- Seedling browse: left out for now.
- Drought: left out (New England water is not limiting except at extreme sites).
- Frost heave: left out.
- Light for germination and survival: one leaf-on (summer) pass per year. The spring leaf-off pass is skipped.
- Consequence to keep in view: without the spring pass, the model no longer gives deciduous stands the spring-light advantage for seedlings. Hemlock's shade still comes through in the summer pass, because its needles are present then. The spring advantage is the mechanism that would separate deciduous understories from hemlock ones, so it is a known gap, to revisit if the understory comparison fails.

## Decisions (user, latest round, after the Opus review)
- **Full sun sweep kept.** The direct beam is swept across the day and season, weighted by beam energy and sine of altitude. Trees directly south of large trees get no light without it, so a fixed 60° sun is not used.
- **Overcast diffuse light:** included, but first estimate its total volume to decide whether a full per-cell calculation is worth it, since it may only shift ranks slightly.
- **No spring pass.** Germination is not light-limited: all ground is assumed able to germinate. Only post-germination shade matters. Seedlings are then created in the summer pass and culled by the summer light they receive.
- **Equivalence condition:** culling after germination gives the same survivors as germinating only where seedlings would survive, provided survival depends only on summer light and seedlings do not change the light they receive. Both hold in the current model.
- **Known gap, accepted:** deciduous spring light advantage is lost (see the earlier decision). The reviewer's concern that spring light matters for species choice under hardwoods versus hemlock stands unresolved.

## Compute path (user, agreed)
- The CPU renderer is the reference, and it is the fallback everywhere.
- A GPU path is added later for supported hardware. It must match the CPU output within a stated tolerance, checked by a parity test on the pasture stand and the two-sphere case.
- The browser uses the GPU path where available and the CPU path otherwise, so every device produces the same stands.

## Sampling rule (user, agreed)
- Sun positions are stratified (one per hour and week of the leaf-on season) and jittered each year inside their strata. The random seed is derived from the run seed and the year, so runs reproduce and no tree gets its light at the same clock times each year.

## Corrections (after the second Opus review)
- Superseded: the checkerboard for partial transmission. Partial transmission is per-crown Beer-Lambert along entry and exit chords.
- Superseded: the fixed 60 degree sun. The full sun path across the leaf-on season is swept, weighted by beam irradiance times sine of altitude.
- Superseded: "the same quantity as sphere.rs". Ray tracing gives transmittance at a point; the layered and ray methods measure intercepted area only when crowns are integrated.
- Superseded: leaf area index as an upper bound. It is an output to check (4-7), not a cap.
- Superseded: the claim that culling after germination equals germinating only where seedlings survive. It does not hold at high density, because seedlings shade each other and later germinants.
- Superseded: FVS-NE coefficients as the growth source. Growth and allocation come from the carbon model; FVS values are not used in the revised plan.

## Reinstated: spring leaf-off pass (user, latest round)
- **Supersedes** the "no spring pass" decision above. Two light passes per year: spring leaf-off (deciduous crowns transparent, conifers opaque) and leaf-on. Seedling survival uses both.
- Reason: the spring window is the mechanism separating hemlock, sugar maple and birch regeneration. The leaf-off light is cheap to compute (already in `sphere.rs` as `leaf_off`), so the cost is small.
- The germination assumption stays: all ground can germinate, and light acts only on survival.

## Review round 3 (three external reviews: gpt.md, gemini.md, Grok.md)
- Shared points, already in the plan: light-only competition needs a stated limit; seed supply and recruitment need a source limit; carbon needs a closed unit system; self-pruning rule for lower crown layers; GPU and phone parity; the Reineke slope is a check only, not a target; FIA and NE-578 are not independent observations.
- Water: the user's position stands. Water is abundant in New England, drought mortality is rare, and drainage and nutrition belong in soil properties. Reviewers suggest a simple bucket model as an option. Open question, not decided.
- NRS-132: one review calls it an Indiana source. Our data cites Leak, Yamasaki & Holleran 2014, a Northeast silviculture guide (`docs/research/ne-site-index-curves.csv`). The citation stands; verify against the PDF before phase 1.
- Open: self-pruning rule; per-species unknown count (reviewers put it at 12–25 against our ten); sigma for multiple seeds; climate input (fixed normals or weather sequence).

## Water and soil (user, decided)
- **Steady state.** Rain is frequent and the soil has reached equilibrium, so no soil-moisture bucket or dynamic water balance is modelled. This answers the open bucket question from the review round.
- **Soil classes carry a drainage parameter.** Examples: loam, silt, bottomland, sandy outwash. Each class sets a species-specific performance multiplier, read from the species' drainage tolerance. Example: white pine on loam grows only slightly better than on sand, but most hardwoods cannot tolerate well-drained sand, so pine outcompetes them there.
- **Sourcing.** These multipliers are species × soil-class values. They should be sourced from silvics drainage-tolerance classes (e.g. Burns & Honkala), not fitted, so they do not add to the ten fitted unknowns.
- **Scope now.** Build and test on loam only, where water is not limiting.
- **Later.** Add other soil classes, and slope and aspect (northern and southern slopes, and so on), as site inputs once the loam case passes its gates.

## Review check (gpt.md, full read) and source checks
- gpt review adds: a data-role split (parameter source / development benchmark / locked validation), a three-level validation (numerical, process, system), a rule to keep config categories separate (numerical settings need convergence tests, not citations), a red-team scenario list, and a warning about compensating errors that fit aggregate stats. These are adopted as design principles for PLAN_V3 revision 3.
- NRS-132: web search confirms GTR NRS-132 (Leak, Yamasaki & Holleran 2014) is a Northeast northern-hardwood silviculture guide. Our citation stands. The Indiana publication named by the reviews was not checked directly.
- Drainage: draft table in `tools/tuning/DRAINAGE_DRAFT.md`. Silvics snippets support the white pine example and suggest red oak and hemlock are sensitive to wet soils.

## Spring pass sun position (user)
- The spring leaf-off pass uses one sun position: solar noon (12:00 local solar time) on a representative leaf-off date. No sun sweep for the spring pass. Date default: mid-April, to confirm.
- Known effect: a single noon sun shortens the shadows that a sweep would give for trees south of large trees in spring. Accepted as the cost of the single-position design; test it in phase 1 by comparing against a short spring sweep on synthetic stands.

## Sun approximation test, five-tree clump (experiments/clump5.py)
- Setup: 5 ellipsoid crowns within 2.5 m, open 40 x 40 m field, 1 m floor grid, 44 N, 5-min sweep as reference. Equinox and summer solstice.
- Metric: IoU of shadow footprints (cells with sweep transmission < 0.9) and RMSE inside them. Whole-plot correlation was dropped because open ground dominates it.
- Result, best to worst on shadow IoU: SE + SW at solar-noon altitude (0.45 equinox, 0.36 summer) > single solar noon (0.23, 0.21) > single pushed up (0.15, 0.14) ≈ single pushed down > overhead (0.03, 0.12). Totals are within about 3% of the sweep for all, because each approximation carries the day's weight.
- Conclusion: keep the physical solar-noon altitude. Pushing up is not better, and overhead is poor. Two passes from SE and SW improve the shadow pattern. Single-pass noon remains the fallback for germination.
- Caveats: one clump placement, extinction K = 0.5, no diffuse light, one day per season. Re-test on real stem maps and a full leaf-on season before relying on it.

## Hemlock crowns are cones (user, mid-task)
- Hemlock crowns are modelled as cones (apex up, base 6 m, apex 20 m, base radius 3.5 m) in `experiments/clump_cone.py`. The ellipsoid result above is for a generic crown and is superseded for hemlock.
- Same ranking with cones: SE + SW at solar-noon altitude is best (IoU 0.47 equinox, 0.33 summer). Single solar noon second (0.22). Pushed up and overhead are worse.
- The ray march is numerical (0.2 m steps), not analytic. Good enough for a comparison; the engine's analytic cone intersection is needed before using these numbers in the model.

## Two-pass sun approximation (decided by the user)
- Use two passes from SE and SW (azimuth ±45° from south), each at solar-noon altitude, each carrying half the day's weight W.
- Azimuth check (cone crowns): ±45° gives the best equinox overlap (0.47) and is near the best at the solstice (0.33 vs 0.34 at ±60°). ±30° and ±60° are close.
- Single pass at solar noon is the fallback. The single-pass altitude scan shows noon is the peak; neither pushing up nor down helps.
- Still to test: real stem maps, a full leaf-on season, diffuse light, and an analytic cone intersection in the engine.

## Spring pass and summer jitter (user, latest round)
- **Spring germination pass:** the two-pass SE + SW approximation at solar-noon altitude is acceptable. Deciduous crowns are absent in leaf-off, so the spring light is set mostly by trunks and conifers. Narrow trunk shadows move quickly across the day, so small placement errors do not matter.
- **Why the error is tolerable:** germination location feeds the summer pass, which decides survival and is the more important layer. Small spring location errors are reduced by the summer calculation.
- **Scope caveat:** in a hemlock stand, conifer crowns stay opaque in spring. Trunks are not the only shade there. The spring approximation must be tested on hemlock stems, since that contrast is the point of the spring pass.
- **Summer pass:** full jittered sweep, not the two-pass approximation. Jitter in both time of day and month. Example: 2:17 pm in March and 2:47 pm in August. Strata are month × hour block; one sample per stratum per year, 24–48 strata per year, rotated across years. Seeded from run seed and year.

## Summer pass needs many more directions (user)
- The summer sweep must resolve light through small canopy holes down to the ground. The "24–48 strata per year" figure is too small and is replaced by a convergence requirement.
- Estimate (to test): a 2 m hole through about 10 m of canopy accepts sun directions within roughly ±6° (about 0.2 rad). Direction spacing must be finer than that, about 3–5°. Across the sun's annual path that is on the order of 100–300 distinct directions, not 24–48. Diffuse light faces the same resolution need.
- Required test: a canopy with one or more holes; floor light under the hole must converge as the direction count rises. The count is then set by that convergence, not by a fixed number.

## Ray-direction convergence result (beta)
- Stratified over the time-ordered sun path beats random by about 2× and importance sampling by a similar margin. A fixed grid aliases with the weekly sampling and does not converge.
- About 200 stratified sun directions a year gives under 5% sparse-light error. Random needs about 512.
- Diffuse: 46 Fibonacci sky directions, about 3% error overall, 4% on sparse-light cells.
- Caveat: one synthetic stand, one season, and a reference of 1,246 directions, so error is measured against that reference, not truth. The scene is ellipsoids only.
- Tricks: stratify on the path; use a Fibonacci set for sky; keep the sparse-light cells as the accuracy target; precompute transmission matrices once per geometry, so any subset costs one matrix product; reuse matrices across years only when crowns do not move.

## Spring method locked (user)
- The two-pass SE + SW approximation at solar-noon altitude is the spring germination method. The user accepts the closed-canopy bias and the untested hemlock case for the speed gain. A third pass at solar noon is the fallback if this later proves to matter.

## Blocker decisions accepted (user)
- All twelve Opus proposals accepted (SPEC_BETA §12, BLOCKERS_OPUS.md). Root uptake term dropped; fertility sets leaf nitrogen.
- Diffuse share 0.3 kept as an assumption and added to the tuned variables (range 0.1–0.5 [ph]). This makes eleven tuned unknowns, one above the cap of ten. Reported, not hidden.
- Placeholders still open: branch:leaf ratio; lateral growth φ, e_min, θ_max; fertility range; per-species Canham values; the leaf-area allometry; the NSRDB diffuse share.
