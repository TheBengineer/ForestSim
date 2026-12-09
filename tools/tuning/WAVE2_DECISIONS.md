# Wave 2 decisions and module review (Opus)

Questions are numbered by line in WAVE2_QUESTIONS.txt. "M#" refers to the must-fix items in Part 2.

## Part 1: decisions

Q# | decision | reason | affects | needs user
---|---|---|---|---
1 | Accept the branch reset | Correct base | — | no
2 | The registry value is an annual **probability** (0.3–1.5 %/yr). T26 converts it once with `prob_to_rate`. The state.rs doc stays "fraction per year" | The literature reports annual probabilities | T26 | no
3 | Accept the softplus-of-Kobe-logistic form, with M7 (size-free G and S) | Fixed reserve and NPP references bias the hazard by tree size | mortality.rs | no
4 | Accept `[ph]`; registry rows in T30b | | registry | no
5 | Accept the competing-risks split | Standard | — | no
6 | Accept | | — | no
7 | Use the FVS-NE Bechtold form (source 01) and copy every species row from alpha `generator.rs`. The Hopkins index is alpha's constant, added as a site registry row (no contract change) | Repo source wins over the "2004" label | alloc.rs, registry | no
8 | Accept the H:D placeholders; source them in T30b | | registry | no
9 | Accept. LAD per cell comes from a new geom helper for cell volume (M3); T26 sets k each year | k = 0.5·Ω·LA_cell/V_cell needs volumes | geom.rs, T26 | no
10 | Accept the cap, but measure lean from the crown-centre height z_c = (H + H_cb)/2, not H | H_cb can be 0 for open crowns; H understates lean | lateral.rs | no
11 | Accept | | — | no
12 | Accept | | — | no
13 | Accept | | — | no
14 | Key the cache on the engine's pre-run hash from `sim export-manifest` | One identity everywhere | runner.py, T26 | no
15 | For alpha, seed k means stand ids 4k..4k+3 (as in T07) | Matches the tuner | runner.py | no
16 | The field is `manifest_hash` (output.rs). The runner reads that, not `hash` | Contract name | runner.py | no
17 | Wire the hook to alpha now, mapping the 4 group scores to (n, 4); switch to beta after T26 | Lets the phase-5 gate run early | doe/synthetic.py | no
18 | Accept parameter-file switches | Works with forkserver | — | no
19 | Accept `[ph]` in RecruitParams; T30b adds rows | | registry | no
20 | **Implement R6 option B now:** uniform external seed rain = `seed_input`, plus a torus kernel for in-plot seed trees (fecundity per m² BA `[ph]`) | Under a torus-only rule a pasture start never fills; the starting-stand test needs B | recruit.rs | no
21 | **Approve the contract change:** Cohort holds per-seedling `ids` and `heights_m`; hand over seedlings individually | PLAN_V4 §6.5; also stabilises the draws (Q24) | state.rs, recruit.rs | no
22 | **Fix units (M8):** lagged light = I_floor × projected crown area × (1 − e^(−k·LAI_crown)), split across cells by leaf area | Floor × leaf area lets LAI > 1 absorb more than the incident light | recruit.rs:409–414 | no
23 | Accept | WAVE1 Q6 | — | no
24 | Add `SeedlingSurvival = 7` and `Handover = 8`; key survival by stable seedling id, not index | Draws now shift when neighbours die | rng.rs, recruit.rs:349 | no
25 | Add `FloorGrid::relative` (WAVE1 Q23) in wave 3 | Same value, one owner | light/mod.rs | no
26 | Accept until Q21 lands, then keep per-seedling history | | recruit.rs | no
27 | Accept | Ids only key draws | — | no
28 | Accept | | — | no
29 | **The spec wins:** sun jitter is seeded from (run seed, year), so the seed changes summer jitter and sky rotation. Fix the test wording | SPEC §2.4 | directions tests | no
30 | **Spring carries the full daily global light (no 1 − f_d)** | The spring pass is the whole leaf-off light; with only two locked directions there is no spring diffuse pass, so 1 − f_d drops 30% of spring light. f_d applies to leaf-on only | directions.rs:128, 141 | no
31 | Accept month × 20-minute bins (about 215) with exact bin integrals | Meets 0.1% closure | directions.rs | no
32 | **Units (M1):** weights are mol PAR m⁻² over the pass period. Scale = PAR per sin-α hour `[ph, NSRDB]`. Monthly days weight the months. Spring period runs from 21 March to leaf-out (`leaf_on_doy`) | One unit from light to carbon | directions.rs, carbon.rs | no
33 | Accept local solar time | Equation-of-time effect is negligible on season totals | — | no
34 | Accept | | — | no
35 | Accept. Shell 0 is innermost and slice 0 is at the crown base; write both into CONTRACTS.md. Add the tree→shape mapping (M3) | Engines need one mapping | geom.rs | no
36 | Accept | | — | no
37 | Accept `[ph]`; T30b | | registry | no
38 | **Merge sky into the leaf-on substep:** I_leaf-on = summer + sky per cell, one saturating response. Spring is a substep for conifers and seedlings; autumn is not modelled in v1 | Direct and diffuse arrive together; separate substeps with fixed Amax shares are arbitrary | carbon.rs:28–29, 47–48, 76 | no
39 | Accept temp_factor = 1 | Fixed climate normal | — | no
40 | **c_br = branch_leaf_ratio × LMA × carbon_fraction × (1 + construction_cost)** | Matches the foliage-build formula (carbon.rs:108); my WAVE1 Q4 formula was wrong | carbon.rs:115–117 | no
41 | Decision light = an EMA stored in `lagged_light`: L ← 0.5·L_new + 0.5·L, α `[ph]`. The empty-cell candidate uses the new `entering` light (M2) | No new state field; prevents one-year flips | T26, light/mod.rs | no
42 | Accept as permanent. A tree with zero leaf area dies that year (cause: starvation) | No epicormics in v1 | mortality.rs, T26 | no
43 | Slice 0 at the bottom is confirmed, but **re-bin cells when the crown base rises (M4)** | Index-based slices leave empty slices above the new base | leaf.rs:165–172 | no
44 | **Debt mapping:** (1) debt removes foliage and root carbon (c_f·LMA·(1 + ρ_R) per m²) from the lowest-payback cells; (2) if it exceeds all foliage, the tree dies, cause starvation; (3) NPP history records the negative NPP. Mortality treats S = 1 when the reserve is 0 | Turns debt into tissue loss and a hazard signal | T26, mortality.rs | no
45 | Accept; alloc places growth | | alloc.rs | no
46 | Yes: add changelog rows for CarbonParams, LeafParams, MortalityParams and RecruitParams | Shared by T26 | CONTRACTS.md | no

No question needs the user.

## Part 2: module review

**Must fix before wave 3 (the light engines depend on these):**
- **M1. Light units are applied twice.**
  - directions.rs:125–131 and 174 scale the weights by a caller `scale` and by f_d. carbon.rs:47 and 91 then multiply again by `par_mol_per_fse_m2` per pass (600/2400/1200), and carbon.rs:76 splits Amax by `duration_frac`.
  - Months are weighted equally (one mid-month day each, directions.rs:112–119).
  - Fix: weights in mol PAR m⁻² over the pass period (Q32), × days per month; carbon uses absorbed mol directly; Amax is scaled by the pass's daylight hours; drop `par_mol_per_fse_m2` and the sky duration share (Q38).
- **M2. Empty cells have no light.** `LightResult` (light/mod.rs:157–171) gives absorbed light only, so an empty cell (k = 0) has no light for the regrowth payback (leaf.rs:149–158).
  - Add `entering: PerPass<Vec<f64>>` per tree-cell: light entering the cell.
  - The candidate absorbed light is then entering × (1 − e^(−k_cand·ℓ̄)), with ℓ̄ = V_cell / A_proj.
- **M3. No shared tree→shape mapping.** geom.rs builds shapes from caller values only (Q35), so each engine could map trees differently. Add, in geom.rs:
  - `crown_shape(&Tree) -> Shape`. Ellipsoid: centre (x + offset, y + offset, (H + H_cb)/2), vertical semi-axis (H − H_cb)/2, horizontal = crown radius. Hemlock cone: apex H, base H_cb, radius = crown radius.
  - `cell_volume(shape, shell, slice)`.
  - Torus imaging stays with the engines.

**Must fix before T26 (annual loop):**
- **M4. Slices are not re-binned (leaf.rs:165–172).** After the crown base rises to slice l1, slices are redefined over the shorter crown, but the leaf area stays at its old indices, leaving empty indices < l1 above the new base. Shift cells down by l1 (conserving leaf area) when the base moves.
- **M5. No leaf or root turnover cost (carbon.rs:148–166).** `run_substep` charges maintenance only. Deciduous trees rebuild all foliage and part of their fine roots each year, but nothing pays for it, so leaves are free after year one.
  - Charge LA × `foliage_build_g_c_per_m2` / lifespan, plus fine-root turnover (registry `fine_root_turnover`), before growth.
- **M6. c_br formula (carbon.rs:115–117).** See Q40.
- **M7. Mortality hazard is size-dependent (mortality.rs:122–135).**
  - G = mean NPP / fixed 1,000 g C: large trees can never starve and seedlings always do.
  - S also uses a fixed reference.
  - Use G = mean(NPP / maintenance) and S = 1 − reserve / `reserve_cap_g_c(dbh)`.
  - Note that the softplus adds a floor of about ln(1 + e^a_sp) to λ at high growth; keep `a_sp` ≤ −5 so it stays below λ_bg.
- **M8. Recruitment fixes.**
  - Handover light units (Q22, recruit.rs:409–414).
  - Survival draw keying (Q24, recruit.rs:349).
  - Boundary option B (Q20; recruit.rs:56–68 and 112 default `Torus`).
  - Per-seedling ids and heights (Q21).

**Should fix (do not block):**
- directions.rs:136–152: spring weight per Q30.
- carbon.rs:13: `!(i > 0.0)` returns 0 for NaN silently; assert finiteness instead.
- mortality.rs:171: draw index 0 is fine; document that `decide` must be called once per tree per year.
- recruit.rs:368–370: seedling height growth ignores species shade tolerance. Accept for v1, but log it as a limit (the hemlock/maple contrast rests on survival only).
- alloc.rs:107: negative NPP asserts. T26 must route debt (Q44) before calling it.

**Sound as built:**
- geom chords: robust roots, cone slab clipping, shell cuts, partition closure.
- Stratified, exactly integrated sun weights.
- SOC sky weighting and rotation.
- The non-rectangular hyperbola applied per cell before summing.
- Carbon closure accounting.
- The mortality competing-risks draw.
- Mast factor normalisation (mean 1).
