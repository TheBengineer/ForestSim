# ne-beta contracts

Frozen interfaces for the beta simulator (BUILD_PLAN.md wave 1, tasks T01 to T06, revised in waves 2 to 5).
Sources: `tools/tuning/SPEC_BETA.md` (§12 wins over §4 and §5), `PLAN_V4.md` §5, §6.6, §6.7,
and the Opus decision files `tools/tuning/WAVE1_DECISIONS.md` to `WAVE3_DECISIONS.md`.

**Freeze rule.** Changes after the freeze need PM approval and a row in the changelog
below. Do not rename or renumber anything listed here.

## Units

The engine is SI. Only `output` converts to imperial units.

| Quantity | Engine unit | Output unit (column suffix) |
|---|---|---|
| Length, position | m | ft (`_ft`) |
| DBH | cm | in (`_in`) |
| Basal area | m² ha⁻¹ | ft² ac⁻¹ (`_ft2_ac`) |
| Density | ha⁻¹ | ac⁻¹ (`_ac`) |
| Leaf area | m² | ft² (`_ft2`) |
| Dry mass | g | (not written) |
| Carbon | g C | lb C (`_lbc`) |
| Carbon flux | g C m⁻² yr⁻¹ | lb C ac⁻¹ yr⁻¹ (`_lbc_ac_yr`) |
| Light: irradiance, direction and floor weights, `Cohort.light_history`, `Tree.lagged_light` | mol PAR per m² of ground over the pass period (WAVE2 Q32) | (not written) |
| Absorbed and entering light (per tree cell); transmitted (per block) | absolute mol PAR per pass, not per m² (WAVE3 Settled first) | `absorbed_*_mol`, unconverted |
| Extinction | m⁻¹ | (not written) |
| Mol PAR | mol | (not written) |

Light has no imperial unit, so light columns keep the engine unit and are written as `_mol`.
Conversions live in `output.rs` as constants. Do not convert anywhere else.

## Module map (`src/lib.rs`)

Every module is implemented. No stubs remain. Placeholder *parameter values* (`[ph]`) are
still listed in the module docs of `alloc`, `lateral`, `mortality` and `recruit`; those are
values, not missing code.

| Module | Owner | Status |
|---|---|---|
| `state` | T02 | Implemented: `Tree`, `Seedling`, `Cohort`, `Site`, `Stand` |
| `species` | T02 | Implemented |
| `light` (mod.rs) | T03 | Implemented: interface, `FloorGrid`, `LightConfig`, `OpenSky` (no-crown reference model used by tests) |
| `light::directions` | T11 | Implemented: sun and sky direction sets, mol PAR weights |
| `light::r0` | T12 | Implemented: CPU reference ray tracer (default engine) |
| `light::bvh` | T12 | Implemented: bounding-volume hierarchy used by R0 |
| `light::c1_voxel` | T14 | Implemented: DDA voxel propagation (torus only in v1) |
| `light::c2_fragment` | T15 | Implemented: exact fragment buffer (fit default) |
| `light::c3_cv` | T16 | Implemented: optional wrapper, not in the production set |
| `params` | T04 | Implemented |
| `output` | T05 | Implemented |
| `rng` | T06 | Implemented |
| `geom` | T10 | Implemented: crown geometry |
| `carbon` | T20 | Implemented |
| `leaf` | T21 | Implemented |
| `alloc` | T22 | Implemented (placeholder parameter table) |
| `lateral` | T23 | Implemented (placeholder parameters) |
| `mortality` | T24 | Implemented (placeholder coefficients) |
| `recruit` | T25 | Implemented (placeholder rules) |
| `sim` | T26 | Implemented: annual loop and `light_model` selection |
| `verify` | T27 | Implemented |

`src/main.rs` (`sim`) is owned by T01 and T26. Its subcommands are dispatched:
`validate`, `run`, `verify`, `inspect-run`, `benchmark`, `compare`, `export-manifest`.

## Public types

### species (T02)

`enum Species { SugarMaple, AmericanBeech, YellowBirch, RedMaple, WhiteAsh, RedOak, EasternHemlock, WhitePine }`

- `Species::ALL`, `code() -> &str` (for example `sugar_maple`), `from_code`, `is_conifer()`.
- `crown_shape() -> (n_shell, n_slice)`: hemlock (1, 4); others (3, 4).
- `saw_dbh_min_cm() -> f64`: sawtimber DBH threshold per species, cm. Hardwoods 27.94 (11.0 in), softwoods 22.86 (9.0 in). Replaces the removed global `SAW_DBH_MIN_CM`.

### state (T02, extended in waves 2 to 5)

Constants: `DEFAULT_N_SHELL = 3`, `DEFAULT_N_SLICE = 4`, `HISTORY_YEARS = 5` (cap on `npp_history_g_c` and `light_history`), `HANDOVER_HEIGHT_M = 1.37` (height at which a seedling becomes a tree, m; fixed by definition).

`struct CrownCells` (cells stored shell-major, index = shell × n_slice + slice)
- `n_shell: u8`, `n_slice: u8`
- `leaf_area_m2: Vec<f64>`: leaf area per cell, m²
- `k_per_m: Vec<f64>`: extinction per cell, m⁻¹ (k = 0.5 · Ω · LAD, §12 item 1)
- `new(n_shell, n_slice)`, `for_species(s)`, `n_cells()`, `index(shell, slice)`, `leaf_area_total_m2()`, `validate()`

`struct Tree`
- `id: u32`: unique in the stand, stable across years. Never reused (see `Stand.next_tree_id`).
- `species: Species`
- `x_m`, `y_m: f64`: stem base in block coordinates, m, in `[0, block_side_m)`
- `crown_offset_m: [f64; 2]`: crown centre minus stem base, m (east, north)
- `height_m: f64`, `crown_base_m: f64` (0 ≤ crown base ≤ height), m
- `dbh_cm: f64`: DBH at 1.37 m, cm
- `crown_radius_m: f64`: m
- `cells: CrownCells`
- `stem_dry_g: f64`: g dry mass. `sapwood_dry_g: f64`: living sapwood, g, ≤ stem
- `reserve_g_c: f64`: stored carbon, g C
- `born_year: i32`
- `lagged_light: PerPass<Vec<f64>>`: decision light. An exponential moving average (EMA) of absorbed light per cell, per pass, **absolute mol PAR per pass per cell** (not per m² of ground). Length = n_cells for each pass. The current-year weight is `LIGHT_EMA_WEIGHT` in `sim.rs`. Kept per pass, not summed.
- `npp_history_g_c: Vec<f64>`: NPP of the last `HISTORY_YEARS` years, g C, oldest first. Capped at `HISTORY_YEARS`. Feeds the starvation hazard (SPEC §7).
- Methods: `leaf_area_m2()`, `crown_centre_m()`, `validate()`

`struct Seedling` (WAVE2 Q21, WAVE3 seedling contract)
- `id: u32`: stable for the seedling's life, unique across all cohorts in the stand, never reused. Keys its survival draw (`Stream::SeedlingSurvival`).
- `pos_m: [f64; 2]`: position in block coordinates, m, (x, y), inside the block.
- `height_m: f64`: m. Finite, ≥ 0 and below `HANDOVER_HEIGHT_M` while in a cohort.

`struct Cohort`
- `id: u32`: unique within the stand.
- `species: Species`
- `born_year: i32`: year of arrival. Must be no later than `Stand.year`.
- `seedlings: Vec<Seedling>`: the living seedlings of the cohort.
- `light_history: Vec<[f64; 2]>`: per year, `[spring, summer]` floor light, **mol PAR per m² of ground over the pass period**, cohort mean. Index 0 is the oldest year. Capped at `HISTORY_YEARS`.
- Methods: `count() -> u32` (number of seedlings), `mean_height_m() -> f64` (0 for an empty cohort). Count and mean height are derived from `seedlings`; they are not stored fields.

`struct Site`
- `latitude_deg: f64` (44.0), `fertility: f64` (F, 1.0 at reference, §12 item 5), `diffuse_share: f64` (0.3, in [0, 1]), `block_side_m: f64` (64.0 default; was 60.0 before WAVE1 Stage A item 4), `torus: bool` (true)
- `Site::default_ne()`

`struct Stand`
- `site: Site`, `year: i32`, `trees: Vec<Tree>`, `cohorts: Vec<Cohort>`
- `next_seedling_id: u32`, `next_tree_id: u32`: monotone id counters. Never reused.
- `seed_input_per_m2_yr: f64`: seedlings per m² of block per year, before survival
- `background_mortality_per_yr: f64`: fraction per year, in [0, 1]
- `empty(site, year)`, `validate()`. `validate` checks: unique tree ids; tree stem bases inside the block; per-tree domains; unique cohort ids; `born_year ≤ year`; seedling ids unique across all cohorts; seedling positions inside the block; seedling heights finite, ≥ 0 and below `HANDOVER_HEIGHT_M`; non-negative seed input; background mortality in [0, 1].

### light (T03, extended in waves 2 and 3)

`enum Pass { Spring, Summer, Sky }` with `ALL` and `index()`.

`struct PerPass<T> { spring, summer, sky }` with `get(pass)`.

`struct Direction { dir: [f64; 3], weight: f64, pass: Pass }`
- `dir`: unit vector from ground toward source (east, north, up)
- `weight`: mol PAR per m² of ground over the pass period. A pass's weights sum to its incident light.

`struct LightConfig { floor_cell_m: f64, ray_m: f64, voxel_m: Option<f64>, torus: bool }`
- `floor_cell_m`: floor grid cell size, m (1.0 in tests)
- `ray_m`: ray spacing, m. Registry row `light_ray_m`, default `RAY_M_DEFAULT = 0.25`. Separate from `floor_cell_m`.
- `voxel_m`: voxel size, m, read by C1 only. Registry row `voxel_m`, default `VOXEL_M_DEFAULT = 0.5`. `None` means no voxel grid is configured.
- `torus`: true when rays wrap at the block edge (SPEC §12 item 9)
- Both `ray_m` and `voxel_m` are recorded in the manifest resolution field.

`struct FloorGrid { cell_m: f64, n: usize, values: PerPass<Vec<f64>> }`
- Row-major, `index = iy * n + ix`. Values are mol PAR per m² of ground over the pass period.
- `new(side_m, cell_m)` panics unless the side is an exact multiple of the cell size (WAVE1 Stage A item 4). `area_m2()`, `sample(x_m, y_m, pass)` (nearest cell, coordinates wrap modulo the covered side)

`struct LightResult`
- `n_trees: usize`
- `offsets: Vec<usize>`: CSR start per tree, length `n_trees + 1`. Tree `t` owns `offsets[t]..offsets[t + 1]`, one entry per crown cell. Replaces the old `n_cells` field so mixed hemlock and deciduous stands work.
- `absorbed: PerPass<Vec<f64>>`: **absolute mol PAR per pass, per tree cell** (not per m²). Index = `offsets[tree] + cell`.
- `entering: PerPass<Vec<f64>>`: absolute mol PAR per pass, per tree cell. The inward boundary flux: for each ray, the flux at each point where it enters the cell, summed over separate crossings. Same indexing as `absorbed`. Not part of the energy identity.
- `floor: FloorGrid`
- `incident: PerPass<f64>`: mol PAR per m² of ground over the pass period (sum of direction weights)
- `transmitted: PerPass<f64>`: **absolute mol PAR per pass, per block**. Sum of floor values (mol PAR per m² of ground) × cell area (m²).
- `energy_residual() -> PerPass<f64>`
- `check_cells`: validates the per-cell arrays against `absorbed` and `entering`.

`trait LightModel { fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult; }`

**Energy identity (per pass, all in mol):** Σ absorbed + transmitted = incident × `floor.area_m2()`. `incident` is mol PAR per m² of ground, so it is multiplied by the block area in m² to give mol.
Doc test: `OpenSky` closes it. Light models must close it to 1e-9 per ray (§12 item 2).

`incident_per_pass(&[Direction])` and `OpenSky` (no-crown reference model) are provided.

### params (T04)

Registry CSV columns, in any order, all required:
`name, unit, category, kind, value, lo, hi, scale, species, source, page, status, note`

- `category`: 1 to 6. `scale`: `linear` or `log` (log needs lo > 0). `lo ≤ value ≤ hi`. Names unique.
- `Registry::parse(text)`, `version()` (FNV-1a-64 of the file bytes), `get`, `rows`, `len`.

Parameter file: `name = value` lines. `#` starts a comment. The loader rejects unknown keys, duplicates, non-finite values, syntax errors and out-of-domain values. Keys not written take the registry default.

- `Params::parse(text, &Registry) -> Result<Params, ParamError>`
- `Params::get`, `iter`, `to_text()` (sorted, shortest round-trip floats), `hash_hex()`

The example registry used by the tests is `tests/fixtures/registry_example.csv`. The real registry is `tools/tuning/registry.csv` (T30, Agent B). It copies this schema.

### output (T05, extended in waves 1 and 3)

- Constants: `STAND_COLUMNS` (18 entries), `TREE_COLUMNS` (16 entries), `DBH_MIN_STAND_CM = 12.7` (5 in), `MANIFEST_SCHEMA = 1`. `SAW_DBH_MIN_CM` is removed; use `Species::saw_dbh_min_cm`.
- `enum MortalityCause { None, Starvation, Background, Size }`, `code()` gives `none`, `starvation`, `background`, `size`.
- `struct StandAnnual` (SI): `year`, `stand_id`, `seed`, `ba5_m2_ha`, `qmd5_cm`, `tpa5_per_ha`, `ht5_m`, `saw_ba_m2_ha`, `lai`, `gpp_g_c_m2_yr`, `npp_g_c_m2_yr`, `dead_starve_per_ha`, `dead_background_per_ha`, `dead_size_per_ha`, `tpa_all_per_ha`, `seedlings_per_ha`, `ba_all_m2_ha`, `qmd_all_cm`
- `struct TreeAnnual` (SI): `year`, `tree_id`, `species`, `x_m`, `y_m`, `dbh_cm`, `ht_m`, `crown_base_m`, `crown_radius_m`, `leaf_area_m2`, `absorbed_spring_mol`, `absorbed_summer_mol`, `absorbed_sky_mol`, `npp_g_c`, `reserve_g_c`, `cause`
- `stand_header()`, `stand_row(&StandAnnual)`, `tree_header()`, `tree_row(&TreeAnnual)`: imperial, fixed 6 decimals. Light columns are not converted.
- `fnv1a64(&[u8]) -> u64`, `fnv_hex(u64) -> String` (16 lowercase hex digits)
- `struct Manifest` (see below)

`stand_annual.csv` columns (18, in order):
`year, stand_id, seed, ba5_ft2_ac, qmd5_in, tpa5_ac, ht5_ft, saw_ft2_ac, lai, gpp_lbc_ac_yr, npp_lbc_ac_yr, dead_starve_ac, dead_background_ac, dead_size_ac, tpa_all_ac, seedlings_ac, ba_all_ft2_ac, qmd_all_in`

`stand_annual.csv` `seedlings_ac` is **not seedlings alone**. It is (seedlings + trees under the stand DBH threshold) per acre: a sub-threshold stem count. The threshold is the run's `stand_output_min_dbh_cm` (default 12.7 cm = 5 in; `--set stand_output_min_dbh_cm=...` changes it and `set_values` records the override). `manifest.json` `field_note_seedlings_ac` states the threshold the run used. The name is kept because the column schema is frozen. The seedling counts on their own are in `seedlings_annual.csv`.

`seedlings_annual.csv` columns (4, in order, one row per simulated year, block totals):
`year, seedlings_arrived, seedlings_died, seedlings_established`. `seedlings_arrived` is seeds that germinated that year, `seedlings_died` is seedlings that died on that year's light, and `seedlings_established` is seedlings that reached tree height and were handed over to trees (`trees_created`). The file is written beside `stand_annual.csv` and is not hashed.

`trees_annual.csv` columns (16, in order):
`year, tree_id, species, x_ft, y_ft, dbh_in, ht_ft, crown_base_ft, crown_radius_ft, leaf_area_ft2, absorbed_spring_mol, absorbed_summer_mol, absorbed_sky_mol, npp_lbc, reserve_lbc, mortality_cause`

**Manifest** (`manifest.json`). Canonical text, one `key=value` line each, in this fixed order:
`schema` (1), `params_hash`, `registry_version`, `git_commit`, `build_profile`, `site`, `initial_stand`, `species_config`, `years`, `step`, `resolution_m`, `tiling`, `sun_config`, `sky_config`, `seed`.

- `hash_hex()` is FNV-1a-64 of the canonical text.
- `threads` is written to `manifest.json` but **excluded from the hash** (see questions).
- `field_note_seedlings_ac` and `field_note_seedlings_annual` are written to `manifest.json` as explanatory notes (the meaning of `seedlings_ac` and of `seedlings_annual.csv`). They are excluded from the hash and `verify` skips them.
- `git_commit` is the short commit the binary was built from (`build.rs` sets `NE_BETA_GIT_COMMIT`), not the commit of the caller's working directory.
- `set_values` (after `threads`) records the applied `--set` pairs as `name=value;...`. It is excluded from the hash, since `params_hash` covers the values. `verify` skips it.
- `--set` read tracking: a `--set` name the selected light model never reads is an error at setup (`voxel_m` under `c2`, for example). Only `voxel_m` and the `c3_*` rules are read per light; other keys are read under every light.
- Golden test: `tests/fixtures/manifest_golden.txt`, hash `ce768d0d3954b6c1`.

### rng (T06, extended in wave 3)

`enum Stream` (`rng::Stream`, called `RngStream` in the changelog; `#[repr(u64)]`, tags fixed):

| Stream | Tag | Entity |
|---|---|---|
| `Mortality` | 1 | per tree, per year |
| `SeedArrival` | 2 | per seedling site, per year |
| `Mast` | 3 | per year (entity = 0) |
| `Placement` | 4 | per seed, per year |
| `SunJitter` | 5 | per stratum, per year |
| `SkyRotation` | 6 | per year (entity = 0) |
| `SeedlingSurvival` | 7 | per seedling (entity = seedling id) |
| `Handover` | 8 | per seedling. Reserved; draws no random numbers yet |

- `splitmix64(u64) -> u64`
- `u64_draw(seed, stream, year, entity, draw) -> u64`: chained SplitMix64 over each counter component
- `u01(seed, stream, year, entity, draw) -> f64` in `[0, 1)` with 53 bits

Pure function. Adding an entity leaves other entities' draws unchanged. Tests: χ² uniformity (10 bins, critical 27.88 at p = 0.001), counter independence, per-component sensitivity.

## Changelog

One changelog. The table is the record of decisions. The dated notes below it give the detail for the 2026-12-09 entries.

| Date | Change | Approved by |
|---|---|---|
| 2026-12-08 | Initial wave-1 freeze (T01–T06) | pending PM review |
| 2026-12-09 | Stage A of the pre-wave-2 list, item 1: `LightResult.n_cells` replaced by `offsets: Vec<usize>` (CSR start per tree, length `n_trees + 1`; absorbed and entering are indexed `offsets[t] + cell`) | Opus review (WAVE1_DECISIONS.md Part 2, item 1) |
| 2026-12-09 | `LightResult.entering: PerPass<Vec<f64>>` added: absolute mol PAR per pass, per tree cell; the inward boundary flux, summed over separate crossings (same indexing as `absorbed`) | Opus review (WAVE2_DECISIONS.md M2 and Q41; WAVE3_DECISIONS.md "Settled first") |
| 2026-12-09 | Stage A, items 2–3: `Tree.lagged_light` is `PerPass<Vec<f64>>` (kept per pass, not summed; per cell, from year t−1); `Tree.npp_history_g_c` added, capped at `HISTORY_YEARS = 5`. `dbh_increment_history_cm` and `growth_history_years` were not added | Opus review (WAVE1_DECISIONS.md Part 2, items 2–3) |
| 2026-12-09 | Stage A, item 4: default block side 64 m (was 60 m); `FloorGrid::new` panics unless the side is an exact multiple of the cell size | Opus review (WAVE1_DECISIONS.md Part 2, item 4) |
| 2026-12-09 | Stage A, item 5: `StandAnnual` gains `stand_id`, `seed`, `tpa_all_per_ha`, `seedlings_per_ha`, `ba_all_m2_ha`, `qmd_all_cm`; `STAND_COLUMNS` has 18 columns. Sawtimber threshold per species (`Species::saw_dbh_min_cm`: hardwoods 11.0 in, softwoods 9.0 in); the global `SAW_DBH_MIN_CM` is removed | Opus review (WAVE1_DECISIONS.md Part 2, item 5) |
| 2026-12-09 | Seedling contract (state.rs): new `Seedling { id, pos_m, height_m }`. `Cohort` fields `positions_m`, `count`, `mean_height_m` replaced by `id`, `species`, `born_year`, `seedlings: Vec<Seedling>`, `light_history` (cohort mean, capped at `HISTORY_YEARS`); `count()` and `mean_height_m()` are now methods. `Stand` gains `next_seedling_id` and `next_tree_id` (monotone, never reused). Seedling ids are unique across cohorts; heights are in `[0, 1.37)` m | Opus review (WAVE2_DECISIONS.md Q21; WAVE3_DECISIONS.md, seedling contract change) |
| 2026-12-09 | `LightConfig` gains `ray_m` (registry `light_ray_m`, default 0.25 m; ray spacing, separate from `floor_cell_m`) and `voxel_m: Option<f64>` (registry `voxel_m`, default 0.5 m; read by C1 only). Both are recorded in the manifest resolution field | Opus review (WAVE3_DECISIONS.md, Settled first) |
| 2026-12-09 | Units: `absorbed` and `entering` are absolute mol PAR per pass (per tree cell); `transmitted` is absolute mol PAR per pass (per block). They were previously carried as per m² of ground. Direction weights and floor values stay mol PAR per m² of ground over the pass period. The Units table is corrected to match | Opus review (WAVE3_DECISIONS.md, Settled first; Q11, Q18, Q25) |
| 2026-12-09 | Output: `absorbed_{spring,summer,sky}_ft2` in `trees_annual.csv` and `TreeAnnual.absorbed_*_m2` are renamed `absorbed_*_mol` and written unconverted (light has no imperial unit) | Opus review (WAVE3_DECISIONS.md Q37, W5) |
| 2026-12-09 | `RngStream` (`rng::Stream`): `SeedlingSurvival = 7` (per seedling, entity = seedling id) and `Handover = 8` (per seedling; no draws yet) added. Tags are fixed | Opus review (WAVE1_DECISIONS.md should-change 8; WAVE2_DECISIONS.md Q24; WAVE3_DECISIONS.md, seedling contract change) |
| 2026-12-09 | C1 (`light/c1_voxel.rs`): DDA voxel propagation with voxel size from `LightConfig.voxel_m`; ray spacing from `ray_m` (integer-multiple rule); `SUBSAMPLES = 4`. `torus = false` is rejected by a panic, not silently ignored (the WAVE3 review asked for an error; not yet changed) | Opus review (WAVE3_DECISIONS.md Q19, Q21–Q23) |
| 2026-12-09 | C3 (`light/c3_cv.rs`): optional wrapper, not used in production. `compute` clips negative absorbed and entering values to 0 (energy taken out is recorded as an energy note via `clip_negative`), then runs `check_cells` | Opus review (WAVE3_DECISIONS.md Q48, Part 2) |
| 2026-12-09 | Wave 5, R0 sun-side sweep (`wave5/r0-order`, da25eba): R0 sweeps overlapping crowns from the sun side, and trace.py does the same. Light units and interfaces are unchanged | Opus, Wave 5 (this session) |
| 2026-12-09 | Wave 5, direction floors (`wave5/directions`, 9940df9): production floors on the direction sets. `SUN_MIN_ALT_DEG = 2` (sun altitude, degrees) and `SKY_MIN_Z = 0.05` (sky direction, minimum z) | Opus, Wave 5 (this session) |
| 2026-12-09 | Wave 5, engine defaults (`wave5/engine-defaults`, d076441): `LightKind::FIT_DEFAULT = C2` (fits use C2; `RunOptions::default` and the tests keep R0). `LightKind::ALL` is `[Open, R0, C1, C2]`: C3 is removed from the fit set and can still be named on the command line | Opus, Wave 5 (this session) |
| 2026-12-09 | Wave 5, C1 torus (`wave5/engine-defaults`, d076441): `sim::light_model` returns `Err` for C1 when `site.torus` is false (C1 is torus-only in v1). The annual loop passes `stand.site.torus` as `LightConfig::torus`, so the check and the engine agree. R0 keeps the non-torus path for tests. This replaces the earlier panic | Opus, Wave 5 (this session) |
| 2026-12-09 | Wave 5, single_tree warm-up (`74bad53`, test only): in `reserve_stays_within_bounds_through_poor_years`, year 2000 is full sun so the decision light warms up; the poor years are now 2001–2003 (was 2000–2002); 2004–2005 stay full sun. No engine behaviour changes. Root cause (Opus): scenario fragility after the 2° sun floor, not an engine bug | Opus, Wave 5 (this session) |

**PM approval.** The Wave 5 rows above are pending PM approval. They cite the Opus decisions of this session (Wave 5): the R0 sun-side sweep, the direction floors, the engine defaults (C2 fit default, C3 out of `LightKind::ALL`), the C1 non-torus error, and the single_tree warm-up. The 2026-12-09 wave 1 to 3 rows keep their existing approvals.

### 2026-12-09 — light and leaf units (WAVE2 Q32, Q38; M1, M2, M4)
- Light unit is mol PAR per m² of ground over the pass period, everywhere light is carried as irradiance or weight: `Direction.weight`, `incident`, `FloorGrid`, `Tree.lagged_light` (EMA of absorbed per cell, absolute, see units table), `Cohort.light_history`. `LightResult.absorbed`, `entering` and `transmitted` are absolute mol PAR per pass, not per m² (corrected in the changelog table, same date). This replaces full-sun-equivalent (FSE) m². The scale from `∫ sin α dt` to mol PAR is applied once, in `light::directions`; carbon and leaf use the light as given and divide by leaf area where needed.
- `leaf::payback_g_c`: spring is its own carbon substep. The leaf-on light (summer plus sky) is one saturating response through `Pass::Summer` (Q38). `Pass::Sky` is never passed to carbon.
- `leaf::update_foliage`: empty cells are valued at their entering light (M2). When the crown base rises, cells re-bin and leaf area is conserved (M4).

### 2026-12-09 — pre-wave-2 contract fixes (Opus must-change list, WAVE1_DECISIONS.md)
- `LightResult.n_cells` replaced by `offsets: Vec<usize>` (per-tree start index; mixed hemlock and deciduous stands).
- `Tree.lagged_light` is now `PerPass<Vec<f64>>` (kept per pass, not summed).
- `Tree.npp_history_g_c` added, capped at `HISTORY_YEARS = 5` (placeholder).
- Default block side 64 m (was 60 m). `FloorGrid::new` panics unless the side is an exact multiple of the cell size.
- `StandAnnual`: `stand_id`, `seed`, `tpa_all_per_ha`, `seedlings_per_ha`, `ba_all_m2_ha`, `qmd_all_cm` added; `STAND_COLUMNS` now 18 columns.
- Sawtimber threshold per species (`Species::saw_dbh_min_cm`: hardwoods 11.0 in, softwoods 9.0 in); the global `SAW_DBH_MIN_CM` is removed.
- Done since (see the table above): `RngStream` tags 7 and 8, and cohort `born_year`.
- Still open: registry vocabulary validation in `params.rs`.
