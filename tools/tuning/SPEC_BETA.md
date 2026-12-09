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

**2.2 Leaf-on pass (summer survival and growth).**
- Full sweep, reference method: sample the sun over month × hour strata with one jittered sample per stratum each year. Direction count set by convergence of floor light under canopy holes [TBD: convergence test; estimate 100–300 directions a year, untested].
- Weight per sample: sin(α) × Δt, where α is altitude.
- Crown transmission per tree: transmittance along each ray T = exp(−K · chord), summed over crowns in order (entry and exit per crown).
- Output: absorbed PAR per tree per layer.

**2.3 Diffuse light.** Overcast sky, 16–46 directions [TBD: convergence test; decide whether a per-cell calculation is worth it].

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
