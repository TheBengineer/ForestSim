# Build plan: beta simulator (branch `beta`)

Sources: SPEC_BETA.md (where §5 and §12 disagree, §12 wins), PLAN_V4.md, BLOCKERS_OPUS.md, RESEARCH_APPROX.md.
- **New crate:** `tools/ne-beta/`. `tools/ne-engine/` stays untouched as the alpha baseline.
- **Machine:** 32 cores. Python has numpy but no scipy or scikit-learn, so the tuning layer is numpy-only unless the user allows installs (§7).
- **Crate conventions:**
  - No external crates (as in alpha); parallelism with `std::thread::scope`.
  - SI units inside the engine; imperial only in the output layer.
  - The core must also build single-threaded for wasm.

## 1. Task list

Size: S ≤ ½ day, M about 1–2 days, L about 3–5 days of agent work. **[C]** marks an interface contract: it must merge before its dependants, and changes after the freeze need PM approval and a CHANGELOG entry in `tools/ne-beta/CONTRACTS.md`.

### Contracts and phase-0 work

| ID | Goal | Inputs | Outputs | Files | Acceptance | Size |
|---|---|---|---|---|---|---|
| T01 [C] | Scaffold the crate with every module stubbed, so later tasks only edit their own files | Alpha `Cargo.toml` | Crate, `lib.rs` with all `pub mod` lines, `main.rs` CLI skeleton | `tools/ne-beta/{Cargo.toml, src/lib.rs, src/main.rs, src/*/mod.rs stubs, CONTRACTS.md}` | `cargo build` and `cargo test` pass; `sim --help` lists all subcommands | S |
| T02 [C] | State structs and units | SPEC §1, §12 items 1–4 | `Tree`, `CrownCells` (n_shell × n_slice, configurable, default 3×4; hemlock 1×4), `Cohort`, `Site`, `Stand`, `Species` | `src/state.rs`, `src/species.rs` | Doc-comment units on every field; compiles; unit test builds a 3-tree stand | M |
| T03 [C] | Frozen light interface | SPEC §2, §12 items 2, 7–8 | `Direction{dir, weight, pass}`, `Pass{Spring, Summer, Sky}`, trait `LightModel::compute(&Stand, &[Direction], &LightConfig) -> LightResult`; `LightResult{absorbed[tree × cell], floor: FloorGrid{spring, summer, sky}, incident, transmitted}`; `FloorGrid::sample(x, y, pass)` | `src/light/mod.rs` | A stub model satisfies the energy identity: Σabsorbed + floor transmission × area = incident × area, per pass | S |
| T04 [C] | Registry format and parameter-file contract | PLAN_V4 §5 and §6.7, SPEC §12 | `registry.csv` columns: name, unit, category (1–6), kind, value, lo, hi, scale, species, source, page, status, note. Parameter file of `name = value` lines; the Rust loader rejects unknown or out-of-domain keys | `tools/tuning/registry.csv` (schema plus 3 example rows), `src/params.rs` | Loader test: unknown key and out-of-range value both fail; round-trip works | S |
| T05 [C] | Output and manifest schema | PLAN_V4 §6.6, §6.7 | `stand_annual.csv` and `trees_annual.csv` columns (BA5, QMD5, TPA5, HT5, SAW, LAI, GPP, NPP, mortality cause); `manifest.json` fields; FNV-1a-64 hash over canonical manifest text | `src/output.rs`, `docs` section in CONTRACTS.md | Golden-file test: the same manifest gives the same hash | S |
| T06 [C] | Counter-based RNG streams | SPEC §2.4, PLAN_V4 §6.7 | `u01(seed, Stream, year, entity, draw)` built on SplitMix64. Streams: Mortality, SeedArrival, Mast, Placement, SunJitter, SkyRotation | `src/rng.rs` | Adding a tree leaves all other trees' draws unchanged (test); uniformity χ² test | S |
| T07 | PLAN_V4 phase-0 cheap tests on alpha | Alpha binary, `out/20261208-202116` | Seed variance over 10 seeds per target; target correlation matrix over 261 runs; ray-tracer timing at 10,000 crowns | `tools/tuning/phase0/*.py`, `out/phase0/` | Report table written; no alpha files changed | S |

### Light

| ID | Goal | Inputs | Outputs | Files | Acceptance | Size |
|---|---|---|---|---|---|---|
| T10 | Analytic chords | BLOCKERS §2 and §12 | Ellipsoid, shell and cone chords; split at slice and shell boundaries; robust quadratic | `src/geom.rs` | Matches the `clump_cone.py` march within 0.1 m; analytic axis cases; per-ray closure to 1e-9 | M |
| T11 | Direction sets | SPEC §2, §12 item 8 | Spring SE+SW at noon altitude on 21 March; summer month × hour stratified and jittered (about 200); 46 Fibonacci sky directions rotated each year (SOC weights) | `src/light/directions.rs` | Weights sum to the analytic day and season totals within 0.1%; same seed gives the same set | S |
| T12 | R0: reference ray tracer (f64, BVH, torus, event-sorted overlap mixing) | T03, T10, T11 | `LightModel` impl, the CPU reference | `src/light/r0.rs`, `src/light/bvh.rs` | Matches T13 numpy per-crown values ≤ 1e-6 relative; two-sphere symmetric split 50/50 ± 1e-6 | L |
| T13 | Independent numpy per-crown reference scenes | `raycount.py` scene (seed 3) | Scenes S1 (160 crowns), S2 (S1 with 3×4 cells), S3 (dense year 10, about 2,000 crowns), S4 (hemlock-mixed cones); matrices of floor and per-crown-cell absorbed light, 4,000 sun and 512 sky directions | `tools/tuning/reference/*.py`, `out/reference/*.npz` | S1 floor equals the existing `matrices.npz` (same directions) within 1e-6; closure per direction ≤ 1e-6 | M |
| T14 | C1: voxel propagation, 0.5 m (owner shares k_j/Σk; small crowns read the field) | T03, T10 | `LightModel` impl | `src/light/c1_voxel.rs` | T17 metrics on S1–S4 at 0.5 and 0.25 m | L |
| T15 | C2: exact orthographic fragment buffer | T03, T10 | `LightModel` impl | `src/light/c2_fragment.rs` | Matches R0 ≤ 1e-4 per crown (exact method); timing at S3 | L |
| T16 | C3: sun-band binning + scrambled Sobol + control variate | T03, T11, T12 | `LightModel` wrapper (direction reduction over R0 or any model) | `src/light/c3_cv.rs` | T17 metrics; prototype first in numpy on the existing `matrices.npz` | M |
| T17 | Approximation test harness | T13 | Blocker-7 metrics: per-crown median and p95, NPP-sign proxy (fixed light-response curve and compensation point until T20 exists), stand total, sparse RMSE, 10-year bias; error by crown radius | `tools/tuning/approx_test.py` | Gives zero error for R0 against itself; flags a deliberately biased model | M |
| T18 | Run the T17 tests for C1, C2, C3 against R0 and T13 | T12–T17 | `out/approx/report.md`, choice of production candidate | `out/approx/` | Blocker-7 pass or fail recorded per scene | S |

### Biology and engine

| ID | Goal | Inputs | Outputs | Files | Acceptance | Size |
|---|---|---|---|---|---|---|
| T20 | Carbon budget per substep | SPEC §3, §4, §12 items 5–6 | Photosynthesis per cell, maintenance and construction respiration, reserve with C_max(D), root share folded into leaf cost | `src/carbon.rs` | Closure ≤ 1e-9 g C; zero-assimilation test shows no growth | M |
| T21 | Leaf economics and carry-over | SPEC §12 item 3 | Lagged foliage; keep if Π ≥ 0; re-foliate if Π ≥ c_br·LA; no regrowth below crown base | `src/leaf.rs` | Alternating-light test shows no oscillation; crown base rises monotonically | M |
| T22 | Allocation and allometry | SPEC §6, §12 item 1 | Stem fraction, H:D with shade plasticity, crown width (Bechtold form), leaf area | `src/alloc.rs` | H:D rises in shade; H:D stays within bounds | M |
| T23 | Lateral crown growth | SPEC §12 item 4 | Δc = φ·e·g·(1 − (θ/θ_max)²) | `src/lateral.rs` | Gap-edge test: moves toward the gap and stops at θ_max | S |
| T24 | Mortality hazard | SPEC §7 | λ_starve (Kobe shape, reserve once), λ_bg, λ_size | `src/mortality.rs` | Starvation tree dies within the reserve horizon; background rate is recovered to 5% over 10⁵ draws | M |
| T25 | Recruitment | SPEC §8, PLAN_V4 §6.5 | Seed kernel, boundary rule (branch R6), mast, germination everywhere, cohorts, survival on spring and summer light, handover to trees | `src/recruit.rs` | Light is continuous across the handover (Level 1); no recruits without seed | L |
| T26 | Annual loop and CLI | All of the above | Substeps, `sim run/verify/validate/inspect-run/benchmark/compare/export-manifest` | `src/sim.rs`, `src/main.rs` | 230-year run completes; same output with 1 and N threads; manifest written | M |
| T27 | Verify invariants | SPEC §10 | `sim verify` checks | `src/verify.rs` | Each invariant has a failing fixture that it catches | M |
| T28 | Single-tree gates (PLAN_V4 phase 2) | T26 | Scenario files and runner | `tools/ne-beta/tests/single_tree.rs` | Phase-2 gate list passes | S |
| T29 | Red-team scenarios (PLAN_V4 §8) | T26 | Scenario files and expected behaviours | `tools/ne-beta/tests/redteam.rs` | All scenarios pass or are logged as a known fault | M |

### Tuning layer

| ID | Goal | Inputs | Outputs | Files | Acceptance | Size |
|---|---|---|---|---|---|---|
| T30 | Populate the registry | T04, PLAN_V4 §5, SPEC §12 | 11 unknowns (10 + diffuse share 0.1–0.5); sourced values with page or `[ph]`; numerical config | `tools/tuning/registry.csv`, `registry.py` | Loader validates; report counts `[ph]` rows | M |
| T31 | Targets and grading | `targets.py`, PLAN_V4 §8 | Implausibility with σ terms, groups, one-sided FIA, E1 widened, second-largest rule | `tools/tuning/grading.py`, `targets_beta.py` | Unit tests on hand-made model outputs | M |
| T32 | Runner | T05, T26 (a stub until then) | Parallel runs, manifest-hash cache, replicates, logs | `tools/tuning/runner.py` | Cache hit on repeat; 32-worker smoke run | M |
| T33 | Morris screening | numpy | μ*, σ, several starts | `tools/tuning/doe/morris.py` | Recovers the active factors of a known test function | S |
| T34 | Latin hypercube, GP emulator, history matching | numpy | Maximin LHS; GP with nugget; implausibility waves; held-out emulator check | `tools/tuning/doe/{lhs, gp, hm}.py` | Test function: retained region contains the truth; emulator coverage ≥ 90% | L |
| T35 | Synthetic-truth harness | T33, T34, alpha engine | Recovers known parameters | `tools/tuning/doe/synthetic.py` | PLAN_V4 phase-5 gate | M |
| T36 | Reports and charts | `svg.py` | `report.md` and SVG charts | `tools/tuning/report_beta.py` | Renders from a fixture run | M |
| T37 | Fit stages A–C on beta | All tuning tasks + T26 + T18 | Ensemble, bound diagnostics | `out/fit/` | PLAN_V4 §9 outputs | L |

## 2. Dependencies and parallel groups

```
T01 ─┬─ T02 ─┬─ T03 ─┬─ T10 ─┬─ T12 ─┬─ T16
     │       │       │       ├─ T14  ├─ T18 ◄─ T13, T17
     │       │       └─ T11 ─┘  T15 ─┘
     │       ├─ T20 ─┬─ T21
     │       │       └─ T22 ─ T23
     │       ├─ T24
     │       └─ T25 (needs T03, T06)
     ├─ T04 ─ T30
     ├─ T05 ─ T32
     └─ T06
T20–T25 + T12 (or the chosen candidate) ─ T26 ─ T27, T28, T29 ─ T37
T13 ─ T17 (numpy, independent of Rust)
T31, T33, T34, T35, T36, T07: independent of the crate
```

**Contract gate:** T01–T06 merge together as one bundle (Wave 1, agent A) before any other Rust task starts.

**No file conflicts:** each task owns the files listed in its row, and T01 creates every module stub. Only T01 and T26 touch `lib.rs` and `main.rs`.

## 3. Branch rules (fork one branch per option where unsettled)

| # | Choice | Option A | Option B | What decides it |
|---|---|---|---|---|
| R1 | Production light model | C1 voxel | C2 fragment buffer (exact) | T18: C1 if it passes blocker 7 on S1–S4 and is ≥ 2× faster than C2; otherwise C2. C3 stacks on either. |
| R2 | Overlap attribution | Event-sorted k-share mixing (recommended) | Whole-crown sequential (§12 item 2, literal) | Two-sphere 50/50 symmetry and per-crown difference on S3; adopt A if B's per-crown error exceeds 2% |
| R3 | C1 propagation | Shear-warp with bilinear resampling | 3D-DDA per ray column | Sparse-cell RMSE ≤ 5% first, then speed |
| R4 | Photosynthesis form | Non-rectangular hyperbola | Exponential (spec illustrative) | Level 2 fit to sourced sugar maple light-response data; lower RMSE wins, ties go to fewer parameters |
| R5 | Starting stand | Pasture | Advance regeneration | Both run through T37; report both. The calibration score per group decides, and only the user's judgement overrides. |
| R6 | Seed boundary | Torus kernel | Local kernel + uniform outside seed rain | Pasture fill rate against widened E1 and FIA TPA at age 40 |
| R7 | GP library | numpy-only GP (default) | scikit-learn | numpy unless the user allows installs; switch only if T34 coverage is < 90% |
| R8 | E1 target | Widened (default) | Dropped | Seed-input unknown at a bound when widened → drop |

## 4. Worker pool

- **Maximum concurrent agents:** 6.
- **Worktrees:** every Rust task gets its own isolated worktree, because cargo target locks and half-edited modules break other agents' builds. Python tasks that own separate files may share the main tree, but use worktrees for T13, T17 and T34, which run long.
- **Merges:** the PM merges in dependency order and runs `cargo test` plus `sim verify` on the merged tree.

| Wave | Agents (≤ 6) | Starts when |
|---|---|---|
| 1 | A: contracts T01–T06 · B: T30 (registry, with the T04 schema copied from A's draft at hour 0) · C: T31 + T36 · D: T33 + T34 · E: T13 + T17 · F: T07 | Now |
| 2 | T10 + T11 · T20 + T21 · T22 + T23 · T24 · T25 · T32 + T35 | Wave 1 agent A merged |
| 3 | T12 · T14 · T15 · T16 · T26 · T27 | T10 and T11 merged; T26 waits for wave-2 biology |
| 4 | T18 · T28 · T29 · T37 (stage A on the provisional model) | T12, T14–T16 and T26 merged |

## 5. Wave 1, fully specified

Common rules for every agent:
- Branch from `beta`.
- Touch only the listed files.
- No external crates; numpy only in Python.
- Report: files changed, tests run, and open questions.
- Read SPEC_BETA §12 as authoritative over the §4 and §5 TBDs.

**Agent A: contracts (T01–T06), worktree `beta-contracts`.**
- **Create** `tools/ne-beta/` with:
  - `Cargo.toml` (lib + bin `sim`, `crate-type = ["rlib", "cdylib"]`)
  - `src/lib.rs` declaring the modules state, species, params, output, rng, geom, carbon, leaf, alloc, lateral, mortality, recruit, sim, verify, and light (with `mod.rs`, `directions`, `r0`, `bvh`, `c1_voxel`, `c2_fragment`, `c3_cv`), each as a stub
  - `src/main.rs` with the subcommand skeleton
  - `CONTRACTS.md`
- **T02:**
  - SI units: metres, cm for DBH, g dry mass, g C, mol PAR.
  - `CrownCells` has configurable `n_shell` and `n_slice`, leaf area per cell and k per cell.
  - `Tree` holds id, species, stem base and crown-centre offset, height, crown-base height, diameter, crown radius, cells, stem and sapwood mass, reserve, born year and lagged light.
  - Also define `Cohort`, `Site` (latitude 44°, fertility, diffuse share, block side, torus) and `Stand`.
- **T03:** the trait and result types as in the table. Light is in mol PAR: absorbed and transmitted light are absolute mol PAR per pass (absorbed per tree cell, transmitted per block), and irradiance is mol PAR per m² of ground over the pass period. The energy identity is Σ absorbed + transmitted = incident × block area, in mol. Write the identity as a doc test.
- **T04:** the `params.rs` loader, validating against `registry.csv` given by `--registry`.
- **T05:**
  - Columns for `stand_annual.csv` and `trees_annual.csv`.
  - `manifest.json` fields: params hash, registry version, git commit, build profile, site, initial stand, species config, years, step, resolution, tiling, sun and sky config, seed, threads.
  - FNV-1a-64 hash.
- **T06:** SplitMix64 counter RNG and the stream enum.
- **Acceptance:**
  - `cargo test` passes in `tools/ne-beta`.
  - `cargo build --target wasm32-unknown-unknown`, if that target is installed.
  - `CONTRACTS.md` lists every public type with its units.

**Agent B: registry (T30).**
- **Files:** `tools/tuning/registry.csv`, `tools/tuning/registry.py`.
- **Rows:**
  - The 11 unknowns with ranges and sources from PLAN_V4 §5. Diffuse share is 0.1–0.5 `[ph]`; fertility is 0.75–1.25 `[ph]`.
  - The sourced list from PLAN_V4 §5, with `[ph]` where the page is unread.
  - Numerical config: 200 sun directions, 46 sky directions, 3×4 cells, 1 m floor grid, torus.
  - The placeholders φ, e_min, θ_max and c_br.
- **`registry.py`:** load, validate, write a parameter file, and count rows by status.
- **Acceptance:** every row validates; the status summary prints.

**Agent C: grading and reports (T31, T36).**
- **Files:** `tools/tuning/targets_beta.py`, `grading.py`, `report_beta.py`, `tests/test_grading.py`.
- **Grading rules:**
  - Implausibility I = |m − d| / √(Σσ²).
  - Groups: structure, height and SI, density, recruitment.
  - FIA BA and sawtimber targets are one-sided.
  - E1 is widened.
  - Plausible = second-largest I ≤ 3 and no group mean above 3.
- **Read targets from:** `docs/research/published-stand-data.csv`.
- **Acceptance:** unit tests pass; a report renders from a fixture CSV in the T05 schema (agent A can share a schema draft).

**Agent D: design-of-experiments core (T33, T34).**
- **Files:** `tools/tuning/doe/{morris, lhs, gp, hm}.py`, `tests/test_doe.py`.
- **Contents:**
  - Morris with r trajectories, reporting μ* and σ.
  - Maximin LHS.
  - GP with an anisotropic squared-exponential kernel, a nugget, and hyperparameters by multi-start gradient-free search in numpy.
  - History matching in waves with emulator variance in I.
- **Acceptance:**
  - On a 10-dimensional test function with 4 active factors, Morris ranks the active 4 first.
  - The GP's held-out 95% intervals cover ≥ 90% of points.
  - The retained region after history matching contains the truth.

**Agent E: per-crown reference (T13, T17).**
- **Files:** `tools/tuning/reference/{scenes, trace}.py`, `approx_test.py`, outputs in `out/reference/`.
- **Scenes:** S1–S4 as in the table, traced on a 0.25 m ray grid with analytic chords and event-sorted overlap mixing.
- **Directions:** sun every 3rd day May–September at 10-minute steps; sky 512 directions.
- **Store** floor and per-crown-cell absorbed light per direction (use float32, chunked).
- **`approx_test.py`:** the blocker-7 metrics, with error by crown radius.
- **Acceptance:**
  - S1 floor matches the existing `matrices.npz` on its shared directions within 1e-6.
  - Energy closes per direction within 1e-6.
  - The self-test gives zero error.

**Agent F: phase-0 tests (T07).**
- **Files:** `tools/tuning/phase0/*.py`, `out/phase0/report.md`.
- **Tests:**
  - 10 seeds of the alpha batch at the default parameters: σ per target against the band half-width.
  - Spearman correlation across the 261 runs in `out/20261208-202116`, with an effective count of independent targets.
  - Timing of alpha's `sphere.rs` light at 10,000 crowns, using a probe through the existing CLI only.
- **Acceptance:** the report contains all three tables; no alpha source is changed.

## 6. Risks and cheapest tests

| Risk | Cheapest test |
|---|---|
| Both references share a bug | T12 (Rust) and T13 (numpy) are independent; agree ≤ 1e-6 on S1 and S2 |
| Light too slow even with C1 or C2 | T07 timing now; `sim benchmark` at S3 as soon as T12 merges |
| Contract churn breaks parallel agents | Contracts merge first; changes via CONTRACTS.md changelog and PM approval only |
| Seed noise larger than the bands | T07 seed σ against the band half-width |
| numpy GP inadequate | T34 coverage on test functions before real fits |
| Carbon leaks or hidden growth | Closure and zero-assimilation tests in T20, run on every merge |
| Thread non-determinism | T26: 1 vs 32 threads give byte-identical output |
| 10,000 seedlings per acre too costly | T25 benchmark with 20,000 seedlings in cohorts |
| Placeholders dominate the fit | T30 status count; any `[ph]` unknown at a bound is reported first |
| Year-to-year leaf oscillation | T21 alternating-light test |

## 7. Decisions for the user

No decision blocks the build. Defaults run unless overridden:
1. **Python installs:** numpy-only (no scipy or scikit-learn download). Allowing scikit-learn would only speed up T34.
2. **Starting stand:** both pasture and advance regeneration are built and graded (R5). The user chooses only if the scores tie.
3. **Compute limit for fitting:** defaults to 32 cores and 3 days per fit stage. The PM rescopes if it is exceeded.
