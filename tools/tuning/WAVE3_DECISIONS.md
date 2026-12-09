# Wave 3 decisions, C3 ruling and review (Opus)

Questions are numbered by line in WAVE3_QUESTIONS.txt. "W#" refers to the must-fix items in Part 3.

## Settled first

**Units.** `absorbed`, `entering` and `transmitted` are **absolute mol PAR per pass**: per tree-cell, and per block for `transmitted`.
- Direction weights are mol PAR per m² of ground; weight × ray cell area gives mol.
- The identity is Σ absorbed + transmitted = incident (mol m⁻²) × area (m²), all in mol.
- This is what R0, C1 and C2 do. The phrase "mol PAR·m²" is also wrong: the unit is mol.
- `carbon::cell_assimilation` divides by leaf area, giving mol per m² leaf, which is consistent.
- Docs to correct:
  - `light/mod.rs` doc lines for `absorbed` and `entering` (around lines 165–177), and the module header
  - CONTRACTS.md light section
  - the `carbon.rs:28` units line
  - `output.rs` `TreeAnnual.absorbed_*` (see Q37)

**Entering.** `entering[cell]` is the inward boundary flux: for each ray, the flux at each point where the ray enters the cell, summed over separate crossings.
- R0 (per segment entry) and C1 (top of each consecutive voxel run) both satisfy this. C2 must match, and T18 checks C2 against R0.
- The candidate absorption for an empty cell is entering × (1 − e^(−k_cand·ℓ̄)), with ℓ̄ = V_cell / A_proj. This lives in leaf/sim, not in the engines.

**C1 voxel size, and ray spacing for every engine.** Both are numerical configuration (PLAN_V4 category 5).
- Add `LightConfig { floor_cell_m, ray_m, voxel_m: Option<f64>, torus }`. This is a contract change; I approve it.
- Values come from registry rows `light_ray_m` (default 0.25) and `voxel_m` (default 0.5). Both are recorded in the manifest's resolution field.
- `C1Voxel::new` reads `cfg.voxel_m`.

**C1 and the torus.** v1 is torus-only for production.
- C1 must return an error (not silently ignore) when `torus = false`.
- R0 keeps its non-torus path for tests.
- All engines assert crown radius < block side / 2.

## Part 1: decisions

Q# | decision | reason | affects | needs user
---|---|---|---|---
1 | Accept the branch setup | | — | no
2 | Accept the API. Wire it into `sim verify` and a per-year `--check` mode (W4) | Gates need physical checks | main.rs, sim.rs | no
3 | `update_foliage` returns the pre-shift array in `FoliageReport`; sim calls `leaf_area_rebin` | The callee knows the shift | leaf.rs, sim.rs | no
4 | Pass `RecruitReport.seeds_arrived`; add cohort `born_year` (see the state change) | Stand-only check | verify.rs | no
5 | Accept relative 1e-9 (energy, carbon) and 1e-12 (rebin) | Tighter than any approximation tolerance | verify.rs | no
6 | Enforce in `check_stand` only; do not add it to `Tree.validate` | Avoids a contract change; trees enter at 1.37 m | — | no
7 | Add non-negative biomass and leaf area, unique ids, coordinates, orphaned cohorts and H:D bounds now; per-ray energy stays a unit test | SPEC §10 list | verify.rs | no
8 | Accept | | — | no
9 | T18 runs C2 against R0 on the 20-crown scene and S1–S3 | | T18 | no
10 | Accept k-share mixing as R2 option A for all engines; option B is not built | Two-sphere test passes in R0 (r0.rs:513) | — | no
11 | Absolute mol (see Settled first) | The identity rules | docs | no
12 | C2 uses `cfg.ray_m`; run T18 at 0.25 m | The floor grid and ray grid are separate | c2_fragment.rs | no
13 | Add a cone test against R0 in T18 | Hemlock coverage | T18 | no
14 | Accept wrap_range; T18 runs the 3×3-vs-torus test on S3 | SPEC §12 item 9 | T18 | no
15 | Wire C2 into `light_model()` (W1); add a changelog row | R1 by configuration | sim.rs, CONTRACTS | no
16 | T18 times C2 and C1 on S3 | R1 2× rule | T18 | no
17 | Accept | | — | no
18 | Absolute mol | Same as Q11 | docs | no
19 | DDA only; shear-warp is not built (R3 option B is dropped unless DDA fails T18). Voxel size via `LightConfig.voxel_m` | | c1_voxel.rs | no
20 | Accept occupancy-weighted shares | Reduces to k-share | — | no
21 | Error when `torus = false` (see Settled first) | Do not ignore silently | c1_voxel.rs | no
22 | Accept the integer-multiple rule, with h = `ray_m`; block 64 m | | c1_voxel.rs | no
23 | Keep SUBSAMPLES = 4; raise it to 6 only if T18 per-crown p95 fails at 0.5 m | Cost | c1_voxel.rs | no
24 | Accept; this matches the entering definition | | — | no
25 | Absolute mol; correct the docs | | docs | no
26 | Accept | | — | no
27 | Accept (option A) | | — | no
28 | Accept: inward boundary flux per crossing | | — | no
29 | Accept the asserts; use radius < side/2 for all engines | One rule | r0.rs, c1, c2 | no
30 | Wire R0 (W1) | | sim.rs | no
31 | T18 benchmarks R0 at S3; R0 is the reference, not production | | T18 | no
32 | **Wire R0, C1 and C2 into `light_model()` now (W1)**; `--light open` is for tests only | The loop has never run on real light | sim.rs:145–153 | no
33 | Accept these names; T30 adds the `par_scale` row (`[ph]` NSRDB) | One naming | registry | no
34 | Registry `seed_input` is per m² per year (0.247–24.7, log scale); the CLI flag overrides it for tests only | WAVE1 Q6 | registry, sim.rs | no
35 | Move all to the registry: `stem_fraction` (tuned), `clumping` is the existing `clump_multiplier` row with Ω = 0.8 × multiplier, `hopkins_index`, `light_ema_weight`, `wood_density` (per species, `[ph]`), `lateral_sectors` (numerical). Demo LAD and sapwood fraction stay fixture-only | No constants outside the registry | sim.rs, registry | no
36 | Per-species crown-width rows from alpha `generator.rs`, and per-species mortality intercepts, before T37 (not before T18) | Science, not plumbing | alloc.rs, mortality.rs | no
37 | Write `absorbed_*_mol` columns unconverted (mol PAR) | Light has no imperial unit | output.rs | no
38 | Add the changelog rows; fix the state.rs doc to "annual probability" | | CONTRACTS, state.rs | no
39 | Confirmed: roots implied by ρ_R; stem ∝ D²H; DBH and height never shrink | SPEC §4, §6 | — | no
40 | Accept: deciduous trees get no spring carbon, and full maintenance falls in leaf-on. **But see W2:** the engines must make deciduous crowns transparent in spring | | sim.rs | no
41 | Accept 8-point rim sampling for v1; log it as a limit | No per-cell azimuth in the interface | — | no
42 | Accept the timing and forcing | WAVE2 Q44 | — | no
43 | Move the CLI to verify.rs checks (Q2) | | main.rs | no
44 | Accept: identical CSVs plus an identical hash is the acceptance; `threads` stays in manifest.json | WAVE1 Q18 | — | no
45 | Add `sim benchmark --scene S3` once the T13 scene loader exists | | sim.rs | no
46 | See Part 2 | | | no
47 | Accept | | — | no
48 | Add the changelog rows; C3 must run `check_cells` and clip negative absorbed light at 0 (with an energy note) | Negative coefficients break `absorbed ≤ entering` | c3_cv.rs | no

No question needs the user.

## Part 2: C3, option (a)

Keep C3 as an optional wrapper. It is not used in production.

**Reasons:**
- Sky reduction fails badly: 31–38% sparse error at 15 of 46 directions.
- Summer at one third misses the 5% target even without the control variate (5.3–6.2%).
- The production budget can be met by the engine choice (C1 or C2 at full direction count), and that has not been measured yet.
- C3 has never been run against R0 or T13; the current numbers come from internal tests.

**Next step (in T18, after R1):** test C3 on summer only, with sky kept at the full 46.
- Fractions {1/2, 2/3} of the summer strata, without and with the control variate, wrapping the R1 winner.
- Compared against R0 on S3 and S4, using the T17 metrics over 10 jitter years.
- Pass: per-crown median ≤ 2%, p95 ≤ 10%, sparse RMSE ≤ 5%, 10-year bias ≤ 1%.
- Adopt C3 only if it passes and saves ≥ 25% of a year's light time. Otherwise drop it from the build after wave 4.
- The un-ignored test `c3_cv.rs:947` stays ignored until then.

## Part 3: review

**Must fix before wave 4:**
- **W1. The light engines are not wired (`sim.rs:145–153`).** `light_model()` returns an error for R0, C1, C2 and C3, so the annual loop has only run on `OpenSky`.
  - Add the arms, reading `LightConfig` from the registry.
  - Make the default `--light r0` for tests and the R1 winner for fits.
- **W2. No spring leaf-off transparency in any engine** (r0.rs:323, c1_voxel.rs, c2_fragment.rs). Spring is handled like the other passes, so deciduous crowns shade the floor in spring. SPEC §2.1 says deciduous crowns are transparent.
  - `sim.rs:461` zeroes deciduous spring absorption afterwards. That discards the energy, breaks the identity, and leaves spring floor light wrong for seedlings: the hemlock-versus-maple mechanism.
  - Fix: in the spring pass, every engine sets k = 0 for crowns with `!is_conifer()`.
  - Test: a deciduous-only stand gives spring floor light = incident, with the identity closed.
- **W3. Ray grid is tied to the floor grid** (r0.rs:332–335, C2 likewise; `sim.rs:63` `LIGHT_CELL_M = 1`). Per-crown light for saplings at 1 m rays is coarse. Use `cfg.ray_m` (default 0.25) separately from `floor_cell_m` (1 m).
- **W4. `sim verify` checks files, not physics** (main.rs to `sim.rs:880`).
  - Wire the verify.rs checks: energy identity per pass per year, carbon closure per substep, `check_stand`, rebin, recruits without seed, manifest hash.
  - Add `sim run --check` so gate runs fail fast. Store per-year residuals in a `checks.csv`.
- **W5. Absorbed columns are converted as if area** (output.rs `tree_row`). See Q37.
- **W6. Seedling contract change** (below). Needed before the recruitment gates and E1.
- **W7. Constants outside the registry** (sim.rs:63–97). See Q35. These must be registry rows before T37; `stem_fraction` is a tuned unknown and is hard-coded at 0.6.

**Should fix (wave 4, does not block T18):**
- Engines are single-threaded; all parallelism is in the tree update (`sim.rs:573`). Light dominates.
  - Parallelise over directions with per-thread buffers, reduced in direction order, so output stays byte-identical.
  - Do this before timing R1, or the comparison is unfair to whichever engine parallelises better.
- `sim.rs:698`: the demo crown base (0.3 or 0.4 × H) is a fixture. R5 starting stands (pasture, advance regeneration) need loaders.
- Per-species crown width and mortality intercepts (Q36) before T37.

**Checked and fine:**
- The tree update uses the real carbon (`sim.rs:479`, `:483`), alloc (`:503`), leaf (`:522`), lateral (`:447`), mortality (`:547`) and recruit (`:687`) modules.
- Chunked threads are joined in order, so CSVs are byte-identical and the hash is unchanged (Q44).
- R0 k-share mixing and the two-sphere 50/50 split (r0.rs:513).
- Energy closure in R0, C1 and C2 tests.
- Torus imaging.

## Seedling contract change (state.rs)

Replace the `Cohort` fields `positions_m`, `count` and `mean_height_m` with:

```
pub struct Seedling { pub id: u32, pub pos_m: [f64; 2], pub height_m: f64 }
pub struct Cohort {
    pub id: u32,
    pub species: Species,
    pub born_year: i32,
    pub seedlings: Vec<Seedling>,
    pub light_history: Vec<[f64; 2]>,   // capped at HISTORY_YEARS, cohort mean
}
```

**Stand additions:**
- `next_seedling_id: u32` and `next_tree_id: u32`, monotone counters that are never reused.
- `count()` and `mean_height_m()` become methods on `Cohort`.

**Validation:**
- Seedling ids are unique across all cohorts.
- Positions are inside the block.
- Heights are finite, ≥ 0 and < 1.37 m.
- `born_year` ≤ `Stand.year`.

**Draws:**
- Seedling survival uses `Stream::SeedlingSurvival`, entity = seedling id.
- Handover takes `next_tree_id`; a seedling is handed over individually when its own height reaches 1.37 m.

**Places to update:**
- CONTRACTS.md changelog row
- `recruit.rs`: arrivals, `survive_and_grow`, handover
- `verify.rs` `check_stand`
- `output.rs` `seedlings_ac`
