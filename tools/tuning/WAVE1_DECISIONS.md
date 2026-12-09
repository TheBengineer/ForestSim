# Wave 1 decisions and contract review (Opus)

Questions are numbered in the order of WAVE1_QUESTIONS.txt (42 lines).

## Part 1: decisions

Q# | decision | reason | affects | needs user?
---|---|---|---|---
1 | Commit BUILD_PLAN, SPEC_BETA, PLAN_V4, BLOCKERS and RESEARCH to `beta` now | Agents read the plan from an untracked checkout | repo | no
2 | Fertility range 0.75–1.25 `[ph]` | SPEC §12 wins | registry | no
3 | Keep the empty rows as `ph`; add task T30b to read the sources and fill them; wave 2 tests use fixture values | Do not invent numbers in the registry | registry, T20 | no
4 | c_br is derived: c_br = branch_leaf_ratio × LMA × construction_cost. Add `branch_leaf_ratio` = 0.5 `[ph]`, fixed | No source found; this makes c_br computable | registry, T21 | no
5 | Duplicate. Keep `lateral_phi` as the tuned unknown (0–1, prior 0.3); delete `lateral_plasticity` | φ is the plasticity in SPEC §12 item 4; the count of tuned unknowns stays 11 | registry | no
6 | Accept SI storage: 0.247–24.7 seeds m⁻² yr⁻¹, log scale, prior 2.47 | Engine is SI. Note: "effective" now means germination × survival from causes other than light, because light survival is modelled | registry, T25 | no
7 | `category` uses the PLAN_V4 §2 meanings (1 physical constant, 2 empirical trait, 3 site, 4 fitted, 5 numerical, 6 execution). Add a `group` column for topic. `kind` ∈ {fixed, tuned, config}. `status` ∈ {sourced, ph, locked, derived, config}. `params.rs` validates these vocabularies | The agent's topic categories conflict with the plan | registry.csv, params.rs | no
8 | Accept the check bounds; set θ_max to 0–30° | These are bounds, not priors | registry | no
9 | As Q1 | | | no
10 | Grading reads the T05 names (`ba5_ft2_ac`, etc.); keep the alpha aliases | T05 is merged and uses lowercase names with unit suffixes | grading.py | no
11 | Add a fifth group, "seedling", fed by the T28 single-tree probe output; wide σ | P1–P7 are the only data on early growth | T28, T31 | no
12 | Accept E1 at 5,000–15,000 with σ 5,000 | R8 default | targets_beta | no
13 | Accept `[ph]`. Replace σ_process with T07 seed variance and σ_numerical with T18 convergence error | Measured values exist or will soon | grading | no
14 | Accept | Consistent with one-sided FIA | grading | no
15 | Accept and flag; open item 10 (Table 17: measured or SIMTIM) stays | Known approximation | targets_beta | no
16 | As Q1 | | | no
17 | Accept the fixture location | Avoids an ownership clash | — | no
18 | `threads` recorded but **not hashed** | Output must be byte-identical across thread counts (T26 acceptance) | output.rs | no
19 | Sawtimber by species, using the FIA definition: hardwoods ≥ 11.0 in, softwoods ≥ 9.0 in. Verify how the FIA sawtimber column in published-stand-data was computed | FIA bands are 4 of the sawtimber targets; alpha's 10.5 in came from NRS-132 Table 5 | output.rs | no
20 | White pine is an ellipsoid with 3×4 cells and evergreen foliage (present in spring) | SPEC only makes hemlock a cone; a mature pine crown is not conical; leaf economics sets shell occupancy | species.rs | no
21 | SI engine with imperial output is right. Grading converts the SI check bands (GPP, NPP) | Targets are imperial; physics is SI | output.rs, grading | no
22 | Default block side **64 m**, not 60 | Divides exactly into 1, 0.5 and 0.25 m grids; about 1 acre | state.rs | no
23 | Accept, and add `FloorGrid::relative(x, y, pass)` = value / incident | Seedling survival needs relative light | light/mod.rs | no
24 | Lagged light **per pass**, not summed | Carbon runs per substep (spring for conifers, leaf-on) and the light response is nonlinear | state.rs | no
25 | As Q1; the DOE matches BUILD_PLAN §5 agent D | | | no
26 | Accept | | | no
27 | Accept | | | no
28 | Keep `nugget_floor`, set to σ²_process / n_rep from T07 | Coverage needs it | doe/gp.py | no
29 | Accept; K is about 30 in practice, so the second-largest rule applies | | doe/hm.py | no
30 | Accept; the runner folds σ²_obs + σ²_process + σ²_numerical into var_obs | | T32 | no
31 | Accept the float64 check against raycount's formula; do not regenerate matrices.npz | That file is float32 by design | T13 | no
32 | Keep the 1 m centres for the S1 floor check. **Add the 0.25 m ray grid** for the per-crown matrices | Per-crown attribution (T17) needs it | T13 | no
33 | S1 = 1 cell per crown; S2 = 3×4 | Accept | T13 | no
34 | Accept; run once and cache | | T13 | no
35 | Accept: the reference sky set is fixed, not rotated | A reference must be fixed | T13 | no
36 | Accept uniform k, and add S2b with outer-shell k = 2 × inner | Tests per-cell attribution | T13 | no
37 | Matches SPEC | | | no
38 | As Q1 | | | no
39 | Accept one seed = one 4-stand batch | Matches the tuner | T07 | no
40 | Accept about 1 s/yr as rough. Beta R0 will cost more than alpha's sphere tracer, so C1 or C2 is required | Budget | T18 | no
41 | Report Li–Ji (11) as the effective target count. **Flag:** about 11 independent constraints for 11 unknowns is tight; add the seedling group (Q11) and keep the LAI and GPP checks | Identifiability | T31, T37 | no
42 | Commit raw CSVs under 1 MB to `tools/tuning/out/phase0/`; keep larger files out | Reproducibility | repo | no

No question needs the user.

## Part 2: contract review

The contracts are mostly fit to build on. Units, the RNG, the manifest hash, the energy identity and the parameter loader are sound. Five items must change before wave 2, and four more should follow.

**Must change before wave 2:**
1. **`light/mod.rs:160–163`, uniform `n_cells`.** "Models must use one shape" breaks every mixed stand, since hemlock has 4 cells and the others 12.
   - Replace with `cell_offset: Vec<usize>` (length n_trees + 1, CSR-style). Absorbed index = `cell_offset[t] + cell`.
   - Update `OpenSky` (line 232) and CONTRACTS.md line 62.
2. **`state.rs:119–121`, `lagged_light`.** Change to `PerPass<Vec<f64>>` (Q24).
3. **`state.rs` `Tree`, missing growth history for λ_starve.** SPEC §7 uses NPP history, with the Kobe growth-history shape.
   - Add `npp_history_g_c: Vec<f64>` and `dbh_increment_history_cm: Vec<f64>`, each capped at `growth_history_years`.
   - Add `growth_history_years` = 5 `[ph]` as a numerical config row.
4. **`state.rs:214`, block side, and `light/mod.rs:116–119`, floor grid.**
   - Set the default block to 64 m.
   - `FloorGrid::new` must assert that the side is an exact multiple of the cell, as its doc says. Today it rounds, so `area_m2()` can differ from the block area and the energy identity silently changes.
5. **`output.rs:31–44`, stand columns cannot grade E1.**
   - E1 is TPA of all stems including seedlings. Add `tpa_all_ac` (trees + cohort counts) and `seedlings_ac`.
   - Add `stand_id`, `seed`, `ba_all_ft2_ac` and `qmd_all_in` for alpha comparison.
   - Make `SAW_DBH_MIN_CM` per species (Q19).

**Should change (non-breaking; can land in wave 2 with a changelog row):**
6. **`light/mod.rs:86–91`, direction weights.** State that T11 applies `diffuse_share` (sky weights × f_d, summer × (1 − f_d)) and that light models never apply it, to avoid applying it twice.
7. **`state.rs:186–188`, cohort light history.** `Cohort.light_history` is unbounded. Cap it at `growth_history_years` and add `born_year`.
8. **`rng.rs:11–24`, streams.** Append `SeedlingSurvival = 7` and `Handover = 8` now, so T25 does not need a contract change.
9. **`params.rs:94–117`, registry vocabularies.** Validate the category, kind and status vocabularies (Q7).

**Fine as is:**
- `LightModel::compute(&self)`: C1 can rebuild its grid on each call.
- Torus-only floor sampling.
- Species codes.
- FNV-1a manifest hashing with `threads` excluded.
- `CrownCells` shell-major indexing.
