# Plan: light-first stand simulator, built to be fitted by an optimiser (revision 2)

Revised after the Opus review of revision 1. Changes are marked **[R2]**.

## Goal
One simulator that grows New England stands from seedling to old growth, driven by absolute light, with
a small set of unknowns fitted to recorded data. The simulator is a pure function: parameters, site and
seed in, annual stand history out. An optimiser runs thousands of these and scores each against the
evaluation data.

## Principles
- Light is the only competing resource. Water and roots are not modelled. Site differences come from soil
  (fertility, depth, drainage), slope, aspect and climate.
- Every parameter is one of three kinds: **sourced** (fixed, cited), **site** (from maps), or **unknown**
  (fitted, listed below). **[R2]** Unknowns are capped at ten. Anything without a source is either an
  unknown or removed.
- The model must be right on its own mechanics before it is fitted to stands.
- **[R2]** Four data roles, kept apart: sourced inputs, mechanistic gates, calibration data, held-out
  validation data. A source used for one role is not counted for another.

## Water and soil (decided)
- Steady-state equilibrium soil moisture: no dynamic water balance or bucket model.
- Soil classes (loam, silt, bottomland, sandy outwash, and others later) each carry a drainage parameter. It sets a species-specific performance multiplier, sourced from silvics drainage tolerance, not fitted.
- Build and test on loam first. Other soil classes, and slope and aspect, come after the loam case passes its gates.

## Architecture
1. **Light** (Rust). Parallel sun rays from a grid of points, recording each crown's entry and exit, so
   partial transparency works. Two passes per year: a spring leaf-off pass (deciduous crowns transparent, conifers opaque) and a leaf-on pass. Sun path sampled across each season, stratified and jittered each
   year (seeded from run seed and year), weighted by beam irradiance times sine of altitude. Overcast
   diffuse light from 16–46 sky directions. A separate floor-light map for seedlings. CPU is the reference.
2. **Carbon** (Rust). Photosynthesis from light, saturating per layer, with a per-species light response.
   Maintenance and construction respiration, leaf and fine-root turnover, a stored-carbon reserve. Death
   from negative balance.
3. **Allocation** (Rust). Carbon balance sets height, diameter, leaf and root mass. **[R2]** Crown rules are
   explicit: leaves are kept in a layer only if light times leaf lifespan pays back construction cost, and
   lateral crown growth into freed space follows the sun-exposed surface of the crown.
4. **[R2] Site to growth.** Site fertility and climate (growing degree days, frost-free days) set a
   multiplier on photosynthetic capacity. Site index is then an **output**, checked against the SI 50, 60
   and 70 curves, not an input.
5. **Stand dynamics** (Rust). Seedlings are created from seed supply, and survival is set by the light each seedling receives in the spring and summer passes. Spring light before canopy leaf-out is the mechanism that separates hemlock, sugar maple and birch regeneration. **[R2]** Seedling self-shading and later-germinant competition are modelled
   explicitly, because culling after germination is not equivalent to germinating only where seedlings
   survive at high density. Death from negative balance plus background mortality.
6. **Output.** **[R2]** Annual values at every year, not 10-year logs interpolated to target ages.
7. **Interface.** `sim run --params P --site S --years N --seed K --out DIR`. Deterministic for a given seed.
   Parameter files are validated against the registry, so unknown or out-of-range keys fail.
8. **Registry** (one file). Each parameter has name, unit, kind (sourced, site, unknown), range, value or
   fit range, and citation. It is the only place parameters are declared.

## Unknowns (fitted)  **[R2]**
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

Seed input and seedling survival are fitted as one combined value. Stem allocation and the fertility
multiplier are expected to trade off, so both are checked together.

## Sourced (fixed)  **[R2]**
Amax and dark respiration (Ellsworth & Reich 1993; Walters & Reich); quantum yield 0.04–0.06; leaf mass per
area and leaf lifespan (TRY, GLOPNET); construction cost 1.2–1.5 g glucose per g (Poorter); sapwood
respiration with Q10 = 2 (Ryan 1991); wood density (Miles & Smith 2009); single-crown transmission
(Canham et al. 1994); crown allometry (SORTIE; Bechtold 2004); leaf-on dates (Hubbard Brook phenology);
diffuse fraction (NSRDB); latitude.

**Dropped** from the current `params.rs`: vigor, disease and foliage terms; light death and light
requirement; self-thinning and SDI onset; age-tolerance; crown-width light terms and crown-ratio loss;
seedling release and slow-growth terms; germination light terms; establishment light threshold and
seedling survival; the height, growth and diameter-factor multipliers. SDI_MAX becomes a check only.

## Evaluation  **[R2]**
- **Calibration data** (fitting): NE-578 / SIMTIM basal areas; NRS-132 Table 17 QMD; the professor's
  seedling description; Holleran's statements; FIA state medians by class, one-sided where harvests lower
  observed values.
- **Held-out validation** (never fitted): independent stand data, to be sourced: Bartlett or Hubbard Brook
  remeasured plots, Harvard Forest old-field chronosequences, FIA remeasured growth and mortality rates.
  FIA is held out now as a first check.
- **Mechanistic gates** (must pass before any fit, phase 1 and 2): energy conservation (absorbed plus floor
  light equals incoming within 1%); results stable under grid halving and 3×3 tiling (change under 2%); a
  dense-plantation light cap (basal area levels off); floor light of 1–5% under closed sugar maple; single
  crown transmission per Canham et al. 1994; compensation light for sugar maple seedlings of about 1–2%;
  height:diameter rising in shade.
- **Stand gates** (phase 3, after dynamics run): leaf area index 4–7; Reineke slope −1.6 ± 0.2; stand GPP
  about 1200–1500 g C/m²/yr (Harvard Forest eddy flux); NPP about 10–13 t/ha/yr (Whittaker 1974).
- **Shape checks** (not fitted): sapling growth–light curves (Pacala et al. 1994), growth–mortality curves
  (Kobe et al. 1995).
- **Plausibility** **[R2]**: implausibility I = |model − data| / √(σ²_data + σ²_discrepancy + σ²_seed + σ²_emulator).
  A parameter set is plausible if its second-largest implausibility is ≤ 3 (standard history matching), not
  the largest. Relayed statements from the professor and the expert get wide σ. Each target keeps its own σ.

## Optimiser harness
- Python, drives the Rust binary. Parallel workers. Cache keyed by parameter hash and seed. Full log.
- **[R2] Runtime budget:** 3,000 runs × 4 stands × 230 years on 16 cores in a day allows about 0.5 s per
  stand-year. The light module must fit inside that.
- Stage A: Morris screening, about 20 trajectories over the unknowns.
- Stage B: maximin Latin hypercube of 150–300 runs, a Gaussian-process emulator, history matching in waves.
- Stage C: minimise within the remaining space, then check across 10 seeds at SI 50, 60 and 70.
- **[R2]** An unknown at a bound is reported as a structural fault, not widened.
- **[R2]** Stochastic equivalence: stands with different seeds are compared as distributions, not as identical stands.

## Phases and gates  **[R2]**
0. **Clean-up and literature.** Populate the registry with citations. Rewrite BRIEF.md to remove stale text.
   Run the three cheap tests on the current engine: seed variance (10 seeds); correlation of targets across
   the 261 existing runs (count independent constraints); timing of the existing ray tracer on 10,000 crowns.
   Gate: registry complete, BRIEF clean, the three test results recorded.
1. **Light module.** Parallel rays, sun sweep with jitter, overcast diffuse, floor map. Measure cost per
   stand-year. Gate: mechanistic light gates pass on synthetic stands; cost within the 0.5 s budget.
2. **Carbon and allocation, one tree.** Single crown in full sun and in shade. Gate on shape and sign only:
   positive balance in full sun; compensation light in the literature range; height:diameter rising in shade.
   No fit to the professor's numbers yet.
3. **Stand dynamics and site.** Seedling cohorts, self-shading, death, seed input, the site-to-capacity rule.
   Gate: stand gates pass (LAI, Reineke, GPP band); site index output checked against SI 50, 60, 70.
4. **Interface and registry.** One CLI, parameter validation, deterministic output. Gate: same seed, same
   output on two machines.
5. **Optimiser harness.** Screening and emulation on a synthetic truth. Gate: the harness recovers known
   unknowns from synthetic data.
6. **Fit and validate.** Fit on calibration data. Check on held-out data. Gate: held-out scores within the
   same plausibility bounds as calibration. Report every unknown's value and bound status.
7. **Browser and GPU.** CPU is the reference. GPU and phone builds match CPU within a stated tolerance.
   Gate: stands equivalent in distribution across seeds.

## Risks and cheapest tests
1. **Runtime.** Test: time the existing ray tracer on 10,000 crowns with a grid of sun rays. Phase 0.
2. **Light does not conserve energy or cap growth.** Test: synthetic dense plantation with Canham k. Phase 1.
3. **Data cannot identify ten unknowns, or seed noise swamps the bands.** Tests: seed variance across ten
   seeds at current defaults; target correlation across the 261 existing runs. Phase 0.

## Decisions needed
1. Approve phase 0 as the start: registry, BRIEF clean-up, and the three cheap tests.
2. Which independent stand datasets to request first for held-out validation (Hubbard Brook, Bartlett,
   Harvard Forest, FIA remeasurements).
3. Whether the browser build is needed before the fit or after.
