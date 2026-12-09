# Specification, beta (plan v4, phase 0)

Status: **draft**. Decided items are written as equations or rules. Items marked **TBD** need a decision or a source before phase 0 can close (see PLAN_V4.md §13).

## 1. Time and state
- Annual step for stand structure. Physiological substeps within each year: spring, leaf-on, autumn [TBD: substep count and boundaries].
- State per tree i: position (x_i, y_i), height H_i, diameter D_i, leaf area per layer A_{i,l}, fine-root mass R_i, sapwood/stem mass S_i, stored carbon C_i (g C), age a_i, crown base height H_cb,i.
- State per seedling cohort c: position set, count n_c, mean height h_c, light history.
- Stand: site (fertility F, soil class, latitude φ = 44° N, slope and aspect [TBD: entering light]), seed input rate, background mortality rate m_b.

## 2. Light (per year)
Two passes are not the same kind of pass.

**2.1 Spring leaf-off pass (germination and seedling survival).**
- Sun: two directions, SE and SW (azimuth ±45° from south), each at solar-noon altitude on the March leaf-off date (decided: March, which sets the sun altitude; default 21 March, altitude about 46° at 44° N). Each carries half the day's weight.
- Deciduous crowns transparent; conifer crowns opaque (hemlock stands).
- Output: floor light at seedling positions, spring component.
- Accuracy: an approximation. It must be tested on hemlock stems before use (PLAN_V4 §8).
- **Locked (user):** the two-pass SE + SW approximation at solar-noon altitude is the spring method. Accepted risks: under closed canopy the approximation may overstate floor light (noon altitude is high for slanted morning and afternoon paths), and it is untested on hemlock stems. If later testing shows this matters, add a third pass at solar noon. Speed is the reason for accepting the risk.

**2.2 Leaf-on pass (summer survival and growth).**
- Full sweep, reference method: sample the sun over month × hour strata with one jittered sample per stratum each year. Direction count: about 200 stratified directions a year for under 5% error on sparse-light cells (measured on a synthetic 160-crown stand; see §11). Stratified over the time-ordered path, not a fixed grid and not importance sampling.
- Weight per sample: sin(α) × Δt, where α is altitude.
- Crown transmission per tree: transmittance along each ray T = exp(−K · chord), summed over crowns in order (entry and exit per crown).
- Output: absorbed PAR per tree per layer.

**2.3 Diffuse light.** Overcast sky, 46 directions on a Fibonacci set (about 3% error overall, 4% on sparse-light cells, against a 512-direction reference). Per-cell calculation is affordable at this count [TBD: confirm it is worth it at full stand scale].

**2.4 Random streams.** Sun jitter stream seeded from (run seed, year). Independent streams for mortality, seed arrival and other processes. Adding a tree does not change another tree's draws.

## 3. Carbon (per substep)
- Incident PAR → absorbed PAR per layer (§2).
- Gross photosynthesis per layer: A_l = Amax · (1 − exp(−α · I_l / Amax)) [TBD: functional form, species parameters; the form is illustrative until phase 2].
- Respiration: maintenance on living tissue only, R_m = r_m · (R_i + S_i^{living}) · Q10-type temperature term; construction on new growth; no respiration on heartwood or dead wood.
- Net carbon: NPP_i = Σ_l A_{i,l} − R_m − R_c.
- Reserve: C_i ≤ C_max(D_i) [TBD: scaling with size]. Mobilisation before leaf-out [TBD].
- Closure check (`sim verify`): Δ(total carbon in pools) = inputs − outputs, within numerical tolerance.

## 4. Roots and nutrient uptake (decided: roots scale with leaves)
- Fine-root mass is proportional to leaf mass: R_i = ρ_R · L_i, with ρ_R the root:leaf mass ratio (one parameter; its range stays a fitted unknown, 0.5–1.5). Roots are not a separate state variable.
- **Uptake term dropped (accepted):** no saturating uptake. Fertility F sets leaf nitrogen directly (§12).
- Root construction and maintenance are folded into the cost of each leaf: a leaf's annual cost = leaf construction + ρ_R × root construction + maintenance for its share of roots. A layer that cannot pay this is removed (§5).
- Water is not a factor (steady state, loam, §0 decisions). Roots therefore carry no water return; their only return is nutrient uptake, which enters through the fertility multiplier. [TBD: whether uptake is saturating in leaf mass. Leaf-proportional roots make a saturating form in L the natural choice.]
- Fertility F has one role: a multiplier on photosynthetic capacity (through leaf nitrogen). Its range (0.5–1.2) still needs a source.

- Uptake capacity U_i = F · u(R_i), where u is saturating in fine-root mass R_i. The fertility multiplier F sets the maximum.
- Fertility enters photosynthetic capacity only through leaf nitrogen [TBD: a single role for F; the current range 0.5–1.2 is not yet sourced].
- A root mass with no uptake return is removed from the budget.

## 5. Leaf economics and crown layers
- A layer is kept only if its annual light × lifespan pays back construction plus support cost (branches and fine roots, dark respiration included).
- Layers that do not pay back are removed in the same year; no separate self-pruning rule.
- Carry-over: [TBD: rule preventing a layer being dropped and regrown in alternate years].
- Layer definition for the per-layer interface: [TBD: horizontal slices or shells].

## 6. Allocation and growth
- Net carbon is split: stem fraction f_s (fitted), with the remainder to leaves and roots by the leaf:root ratio (fitted).
- Height:diameter bounded by sourced structural ratio per species and shade plasticity (fitted).
- Lateral crown growth (decided direction): each year the crown centre moves toward the side that received the most light, by a fraction of the year's height growth (so a tree at maximum height can still grow sideways). Movement is penalised, and a maximum trunk-lean angle limits how far the centre can move from the trunk base. Per-year movement is a few inches. [TBD: the fraction, the penalty form, and the lean angle; sources: crown plasticity, Purves et al. 2007; trunk mechanics].

## 7. Mortality
- P(death in year t) = 1 − exp(−λ_t), λ_t = λ_starve(C_i, NPP history) + λ_bg + λ_size [TBD: functional forms].
- λ_starve uses reserve status once. Growth-history dependence and shade tolerance (Kobe et al. 1995) are the shape of λ_starve; Kobe is not also used as a validation shape check.
- Background λ_bg is one fitted unknown.

## 8. Recruitment
- Germination: not light-limited. All ground can germinate.
- Survival: a function of spring and summer light received by each seedling (§2).
- Seed input: kernel from seed trees, including seed trees outside the plot [TBD: boundary rule and kernel scale], with mast-year variation [TBD: frequency].

## 9. Numerical and execution configuration (recorded in the manifest)
- Ray step or intersection method; analytic for ellipsoids and cones in the engine.
- Floor grid resolution (1 m in tests); tiling 3×3.
- Sun direction count and rotation scheme; sky direction count.
- Random seed; thread count; build version.

## 10. Verification invariants (`sim verify`)
Carbon closure; non-negative biomass and leaf area; valid crown dimensions; no impossible growth; valid tree IDs; consistent coordinates; no orphaned cohort state; energy conservation (absorbed + transmitted = incident, per ray and in aggregate); height:diameter within bounds.

## 11. Ray-direction convergence (measured, synthetic stand)
Scene: 160 ellipsoid crowns on 60 × 60 m, 1 m floor grid. Reference: 1,246 sun directions (weekly days May–September, 15-min steps) and 512 sky directions. Error is relative RMSE against the reference, over all cells and over sparse-light cells (reference transmission 0.05–0.5).

| Sun directions | Random | Stratified (time-ordered) | Importance | Fixed grid |
|---|---|---|---|---|
| 32 | 16% | 15% | 14% | 9% |
| 128 | 7.6% | 5.2% | 7.0% | 3.4% |
| 256 | 5.0% | 2.8% | 5.3% | 5.9% |
| 512 | 3.1% | 1.3% | 3.8% | 5.7% |

Sparse-light cells: stratified 6.5% at 128, 3.5% at 256, 1.6% at 512. Random needs about 512 for the same accuracy.

Sky (Fibonacci per n): 16 → 7.7% (9.4% sparse); 46 → 3.2% (4.0%); 128 → 1.4%.

Limits: one stand and one season; errors are relative to a 1,246-direction reference, not to a truth; the scene uses ellipsoids for all crowns, including conifers.

## 12. Blocker decisions (accepted from Opus proposals, BLOCKERS_OPUS.md)
All twelve proposals are accepted. Values marked [ph] are placeholders until sourced.
1. **Deciduous crowns:** ellipsoid from crown width (Bechtold 2004) and crown length. Foliage is set by leaf economics, not prescribed. Extinction per cell k = 0.5 · Ω · LAD, Ω the clumping unknown. Open: per-species transmission values (Canham et al. 1994) and a leaf-area allometry source.
2. **Layers:** 3 equal-volume shells × 4 height slices per deciduous crown; hemlock 1 × 4. Chords are cut at shell and slice boundaries; each segment absorbs T_in·(1 − e^(−k·len)). Checks: energy closure to 1e-9 per ray; 3×4 vs 6×8 changes per-crown light under 2%.
3. **Carry-over:** foliage in year t is set from year t−1 light (preformed buds). A kept cell needs Π ≥ 0. An empty cell re-foliates only if Π ≥ c_br · LA, where c_br is branch construction carbon per leaf area (branch:leaf ratio [ph]). No regrowth below crown base; no epicormic sprouting in v1.
4. **Lateral growth:** g = Σ E_c û_c / Σ E_c; Δc = φ · e · g · (1 − (θ/θ_max)²), with e = max(ΔH, e_min). φ = 0.3, e_min = 0.1 m/yr, θ_max = 10° [ph], to be checked against Muth & Bazzaz 2002.
5. **Fertility:** one role, a multiplier on leaf nitrogen at the reference site, Amax = Amax_ref · F, b ≈ 1 (Reich et al. 1997). Range 0.75–1.25 [ph], to be checked against Ollinger et al. 2002.
6. **Root uptake:** dropped. Fertility sets leaf N; the saturating form and its half-saturation are not used.
7. **Approximation threshold (per crown):** median error ≤ 2%, 95th percentile ≤ 10%; NPP sign wrong for ≤ 1% of trees (≤ 2% of suppressed trees); 10-year bias ≤ 1%; stand total within 1%; sparse-cell RMSE ≤ 5%.
8. **Diffuse:** per cell, about +18% cost at 46 directions. Sky set rotated by a random azimuth each year. Diffuse share is an assumption (0.3) and is **searched during tuning**, range 0.1–0.5 [ph]. §11's 3.2% sky error understates the diffuse term (about 3× larger). Test: 46 rotated vs 512 fixed at years 10 and 100; if it fails, try 64.
9. **Direction count:** test on hardwood and hemlock-mixed scenes at ages 10, 40 and 100, against about 4,000 sun and 512 sky directions. Candidate n: stratified sun {64, 128, 200, 256, 400}; sky {16, 46, 64}; 30 replicates. Choose the smallest n that passes item 7 in every scene. Also test a 1 m vs 0.5 m grid, and trace on a torus (modular coordinates), because low-sun shadows reach about 290 m, past a 3×3 tile. The 3×3 and torus results must agree within 1%.
10. **Hemlock third pass:** add the solar-noon pass if spring sparse-cell RMSE > 10% [ph] or > 5% of seedling outcomes flip [ph]. Keep it only if it cuts both errors.
11. **Closed-canopy bias:** B = mean(F_approx − F_ref)/mean(F_ref) over sparse cells at LAI ≥ 4. Trigger: B > +15% [ph] or a 5-point change in seedling survival. A third noon pass cannot fix this (bias comes from altitude), so a trigger returns the decision to the user.
12. **Cone intersection:** closed-form quadratic with slab clipping, a = d_x² + d_y² − m²d_z², b and c as given in BLOCKERS_OPUS.md §12. Check against the ray march in `clump_cone.py` to within the march error (about 0.1 m per chord), plus two analytic cases.

**Budget:** light cost is about 250 directions a year (≈80× the PLAN_V4 §6.1 estimate of 3). Phase 1 re-times it, and the §9 budget is revised then.

