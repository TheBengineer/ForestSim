# Blockers for SPEC_BETA: proposals (Opus)

Status legend: SOLVED, PARTIAL, PASS TO USER. Values marked **[ph]** are placeholders with no source.

**Note first.** The locked full summer sweep (about 200 directions) plus 46 sky directions plus 2 spring passes is about 250 directions a year. PLAN_V4 §6.1 "Cost" (3 directions a year) and the §9 budget are therefore out of date: per-year light cost is roughly 80× the PLAN_V4 assumption. Re-time in phase 1.

## 1. Deciduous crown geometry and foliage profile: PARTIAL
- **Shape:** an ellipsoid. Horizontal semi-axis = crown width / 2, from a species crown-width equation (Bechtold 2004). Vertical semi-axis = crown length / 2, from H − H_cb.
- **Foliage:** not prescribed. Leaf economics (spec §5) decides which cells (blocker 2) hold leaves. Inner shells fail in shade, giving a monolayer, and survive in sun for high-saturation species, giving a multilayer. Horn's (1971) pattern becomes an output, not a rule.
- **Link to shade tolerance:** through sourced traits only (LMA, lifespan, Amax, dark respiration, quantum yield) and the cell leaf-area density.
  - Extinction per cell: k_c = G · Ω · LAD_c, with G = 0.5 (spherical leaf angles, the standard assumption) and Ω the clumping multiplier (fitted, 0.7–1.3).
- **Check (Level 2, development benchmark):** an open-grown mature crown, per species, should give vertical transmission in the ranking of Canham et al. (1994): sugar maple, beech and hemlock lowest; birch higher.
- **Left to do:**
  - Read the per-species transmission values from Canham et al. 1994.
  - Choose the total leaf-area allometry (leaf area vs DBH or sapwood area); the source is not chosen.

## 2. Layer definition: SOLVED
- **Cells:** 3 concentric shells × 4 vertical slices = 12 cells per crown (numerical configuration).
  - Shells are scaled copies of the crown with scale factor λ ∈ {0.693, 0.874, 1}, the cube roots of 1/3, 2/3 and 1, so the shells have equal volume.
  - Slices divide the crown into 4 equal heights between H_cb and H.
  - Hemlock (cone, foliage through the volume): 1 shell × 4 slices.
- **Inside an analytic chord:**
  1. Collect the boundary parameters t along the ray: the shell roots (2 per shell) and the slice planes, t = (z_k − o_z)/d_z.
  2. Sort them. Assign each segment to a cell by its midpoint.
  3. Each segment absorbs E_seg = T_in · (1 − e^(−k_c · len)); then T_in ← T_in · e^(−k_c · len).
- **Shell roots:** use the ellipsoid quadratic from `clump5.py` with q_c = (o_x² + o_y²)/a² + o_z²/b² − λ².
- **Check:** energy closure per ray (absorbed + transmitted = incident, to 1e-9). Changing 3×4 to 6×8 should change per-crown absorbed light by less than 2%.

## 3. Leaf-economics carry-over: SOLVED
Two physical asymmetries prevent a layer dropping and regrowing in alternate years. Neither adds a free parameter.
- **Lag:** foliage in year t is set from cell light in year t−1, because leaves are preformed in buds (determinate shoots). Payback uses that lagged light.
- **Asymmetric threshold:**
  - Keep a foliated cell if Π_c ≥ 0, where Π_c is lifetime carbon gain minus leaf cost (leaf cost includes the root share, spec §4).
  - Re-foliate an empty cell only if Π_c ≥ c_br · LA_c, where c_br is the branch construction carbon per unit leaf area. A kept cell already has its branches; a new one must build them.
  - c_br comes from the branch:leaf mass ratio × construction cost. Branch:leaf ratio is **[ph]** until sourced.
- **No regrowth below the crown base:** slices below the current H_cb never re-foliate, because shed branches are gone. Epicormic sprouting is out of v1.
- **Check:** force the cell light to alternate around the threshold from year to year. Foliage must not oscillate, and the crown base must rise monotonically.

## 4. Lateral crown growth: PARTIAL
- **Rule:**
  - Light asymmetry: g_i = Σ_c E_c · û_c / Σ_c E_c, where û_c is the horizontal unit vector from the stem axis to cell c's centroid. |g| ≤ 1.
  - Displacement: Δc_i = φ · e_i · g_i · (1 − (θ_i/θ_max)²), where θ_i is the current lean, atan(|c_i − stem base| / H_cb). Movement stops at θ_max.
- **Movement scales with g, not its unit vector,** so a symmetric crown does not move.
- **The spec has a contradiction:** "a fraction of height growth, so a tree at maximum height can still grow sideways" fails, because height growth is zero at maximum height. Use e_i = max(ΔH_i, e_min), where e_min is the branch extension at maturity.
- **Values:**
  - φ = 0.3 **[ph]**: about 3–4 in a year at ΔH = 1 ft.
  - e_min = 0.1 m/yr **[ph]**.
  - θ_max = 10° **[ph]**.
- **Sources to read:**
  - Muth & Bazzaz 2002 (crown displacement at gap edges, northern hardwoods) for total displacement.
  - Purves et al. 2007 give crown plasticity in a spatially implicit model; it does not map directly onto φ.
- **Check:** a sapling at a gap edge moves toward the gap and stops at θ_max. Total displacement should be checked against Muth & Bazzaz.

## 5. Fertility: PARTIAL
- **One role:** F multiplies the area-based leaf nitrogen at the reference site. Amax = Amax_ref · F^b, with b ≈ 1 (Amax roughly proportional to N_area; Reich et al. 1997, PNAS). F does not enter uptake or allocation.
- **Range, by derivation:** F spans the site-to-site range of foliar N in Northeast northern hardwoods, relative to the mean. Ollinger et al. 2002 (Ecology, White Mountains foliar chemistry) is the source to read.
  - Working range 0.75–1.25 **[ph until read]**. It replaces 0.5–1.2, which was not sourced.
- **Check:** SI 50/60/70 should map to F values inside this range in phase 5.

## 6. Root-uptake form: PASS TO USER
With roots proportional to leaves and F fixed per site, uptake per unit of leaf is constant. A saturating u(L) = L / (L + L_h) would add a half-saturation L_h that has no source. The root cost is already the price of F.

**Recommendation:** drop u, and let F set leaf N directly, as in blocker 5.

If the user keeps saturation: U_i = F · L_i / (L_i + L_h), with L_h **[ph]**, counted as an eleventh unknown.

## 7. Pass threshold on per-crown absorbed light: SOLVED (numerical configuration, not cited)
This applies to any reduced sampling (the stratified summer sweep, sky count, spring pass on conifers), measured against the reference.
- **Per crown, all crowns with reference light above their compensation point:**
  - median |E_i − E_ref| / E_ref ≤ 2%
  - 95th percentile ≤ 10%
- **Consequence test:** the sign of NPP (from §3 with lagged foliage) differs from the reference for ≤ 1% of trees, and for ≤ 2% of suppressed trees (reference E within 2× compensation).
- **Bias:** averaged over 10 jittered years, mean signed error per crown ≤ 1%.
- **Stand total:** within 1%.
- **Floor:** sparse-cell RMSE ≤ 5%, as §11 already uses.

## 8. Diffuse at stand scale: SOLVED (with test)
- **Keep a per-cell and per-crown-cell calculation.** At 46 directions it adds about 18% to a year's light (46 of about 250). Under closed canopy, diffuse light is most of what reaches the floor outside sunflecks, so it decides seedling survival.
- **Rotate the sky set:** turn the Fibonacci set by a random azimuth each year (sun-jitter stream). This removes the fixed-set bias, and multi-year averages converge.
- **The §11 sky error is understated for the diffuse term itself.** The 3.2% is measured on combined light with a 0.3 diffuse share and exact sun, so the error in the diffuse component is about 3×, roughly 10%.
- **Diffuse share:** 0.3 is an assumption. Use NSRDB growing-season diffuse fraction at 44° N **[ph until read]**.
- **Test:** at year 10 (dense) and year 100, compare 46 rotated directions with 512 fixed directions using the blocker-7 metrics, averaged over 10 years. If they fail, try 64.

## 9. Direction count on real stems: SOLVED (test design)
- **Scenes:** hardwood and hemlock-mixed (cones), at ages 10 (dense, synthetic), 40 and 100, leaf-on season. Use real stem maps for ages 40 and 100 where available (Harvard Forest mapped plots; source to confirm), synthetic otherwise.
- **Reference:** sun every 3rd day May–September in 10-minute steps (about 4,000 directions), sky 512 directions, 0.5 m grid.
- **Candidates:** stratified sun n ∈ {64, 128, 200, 256, 400}; rotated sky n ∈ {16, 46, 64}; 30 jitter replicates each.
- **Decision:** the smallest n that passes blocker 7 in every scene.
- **Also test:**
  - Floor grid 1 m vs 0.5 m.
  - Tiling. At altitude 5° a 25 m tree's shadow is about 290 m long, more than a 3×3 tiling of a one-acre block. Trace on the torus (modular coordinates, rays capped at an optical depth or a length) instead of 9 copies. Check that 3×3 and torus agree within 1%.

## 10. Hemlock spring third-pass trigger: SOLVED
- **Scenes:** hemlock-mixed age 40 and 100 (as in blocker 9).
- **Reference:** a 21 March sweep in 5-minute steps; deciduous crowns transparent, cones opaque.
- **Add a third pass at solar noon if either holds:**
  - spring floor light at seedling positions has sparse-cell relative RMSE > 10%, or
  - seedling survival outcomes (the §8 survival rule, with summer light held at the reference) differ for > 5% of seedling positions.
- Both thresholds are **[ph]** numerical configuration.
- **After adding the pass:** re-measure, and keep the third pass only if it cuts both errors.

## 11. Closed-canopy floor-light bias: SOLVED (trigger and measurement)
- **Measurement:** at LAI ≥ 4 (both scene types), B = mean(F_approx − F_ref) / mean(F_ref) over sparse cells, spring pass against the blocker-10 reference.
- **Trigger:** B > +15% **[ph]**, or a change of more than 5 percentage points in modelled seedling survival.
- **Remedy mismatch:** the locked remedy, a third pass at noon, does not reduce this bias, because noon is the highest sun and the bias comes from altitude. If this trigger fires, the decision returns to the user. Options are a lower effective altitude, or a correction factor measured per LAI class.

## 12. Analytic cone intersection: SOLVED
**Setup:**
- Apex at (x_c, y_c, z_a), base plane z_b < z_a, base radius R, slope m = R / (z_a − z_b).
- Ray p(t) = o + t·d, with |d| = 1 and d_z > 0 (rays from floor or crown points toward the sky).
- Let ō_x = o_x − x_c, ō_y = o_y − y_c, w = z_a − o_z.

**Inside the double cone:** (ō_x + t·d_x)² + (ō_y + t·d_y)² − m²(w − t·d_z)² ≤ 0, that is a·t² + b·t + c ≤ 0, with:
- a = d_x² + d_y² − m²·d_z²
- b = 2(ō_x·d_x + ō_y·d_y + m²·w·d_z)
- c = ō_x² + ō_y² − m²·w²
- Δ = b² − 4ac; roots t₁ ≤ t₂.

**Quadric set Q:**
- a > ε: Q = [t₁, t₂] if Δ > 0, otherwise empty.
- a < −ε: Q = (−∞, t₁] ∪ [t₂, ∞). If Δ ≤ 0, Q is the whole line; the slab removes the upper nappe.
- |a| ≤ ε: one root t* = −c/b. Q = (−∞, t*] if b > 0, otherwise [t*, ∞).

**Slab:** S = [(z_b − o_z)/d_z, (z_a − o_z)/d_z] ∩ [0, ∞). The cap z ≤ z_a excludes the upper nappe.

**Chord:** total length of Q ∩ S. The finite cone is convex, so at most one piece is non-empty. Hemlock has one shell, so slices only, using the same slab split as blocker 2.

**Check:** compare with the 0.2 m ray march in `clump_cone.py`; it should agree within the march error (about 0.1 m per chord). Add analytic cases: a vertical ray through the axis gives chord z_a − max(z_b, o_z) for o inside the base disc, and a horizontal-limit case.
