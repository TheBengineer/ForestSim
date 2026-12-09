# ne-beta contracts

Frozen interfaces for the beta simulator (BUILD_PLAN.md wave 1, tasks T01 to T06).
Sources: `tools/tuning/SPEC_BETA.md` (§12 wins over §4 and §5), `PLAN_V4.md` §5, §6.6, §6.7.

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
| Light: irradiance, direction and floor weights, `Cohort.light_history` | mol PAR per m² of ground over the pass period (WAVE2 Q32) | (not written) |
| Absorbed and entering light (per tree cell); transmitted (per block) | absolute mol PAR per pass, not per m² (WAVE3 Settled first) | `absorbed_*_mol`, unconverted |
| Extinction | m⁻¹ | (not written) |
| Mol PAR | mol | (not written) |

Conversions live in `output.rs` as constants. Do not convert anywhere else.

## Module map (`src/lib.rs`)

| Module | Owner | Wave 1 content |
|---|---|---|
| `state` | T02 | Implemented |
| `species` | T02 | Implemented |
| `light` (mod.rs) | T03 | Implemented: interface, stub model `OpenSky` |
| `light::{directions, r0, bvh, c1_voxel, c2_fragment, c3_cv}` | T11, T12, T14–T16 | Empty stubs |
| `params` | T04 | Implemented |
| `output` | T05 | Implemented |
| `rng` | T06 | Implemented |
| `geom` | T10 | Stub |
| `carbon` | T20 | Stub |
| `leaf` | T21 | Stub |
| `alloc` | T22 | Stub |
| `lateral` | T23 | Stub |
| `mortality` | T24 | Stub |
| `recruit` | T25 | Stub |
| `sim` | T26 | Stub |
| `verify` | T27 | Stub |

`src/main.rs` (`sim`) is owned by T01 and T26. `validate` is live. The other
subcommands print "not implemented" and exit 2.

## Public types

### species (T02)

`enum Species { SugarMaple, AmericanBeech, YellowBirch, RedMaple, WhiteAsh, RedOak, EasternHemlock, WhitePine }`

- `Species::ALL`, `code() -> &str` (for example `sugar_maple`), `from_code`, `is_conifer()`.
- `crown_shape() -> (n_shell, n_slice)`: hemlock (1, 4); others (3, 4).

### state (T02)

`DEFAULT_N_SHELL = 3`, `DEFAULT_N_SLICE = 4`.

`struct CrownCells` (cells stored shell-major, index = shell × n_slice + slice)
- `n_shell: u8`, `n_slice: u8`
- `leaf_area_m2: Vec<f64>`: leaf area per cell, m²
- `k_per_m: Vec<f64>`: extinction per cell, m⁻¹ (k = 0.5 · Ω · LAD, §12 item 1)
- `new(n_shell, n_slice)`, `for_species(s)`, `n_cells()`, `index(shell, slice)`, `leaf_area_total_m2()`, `validate()`

`struct Tree`
- `id: u32`: unique in the stand, stable across years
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
- `lagged_light: PerPass<Vec<f64>>`: per pass, per cell, mol PAR per m² of ground over the pass period, from year t−1. Length = n_cells.
- Methods: `leaf_area_m2()`, `crown_centre_m()`, `validate()`

`struct Cohort`
- `id: u32`, `species: Species`
- `positions_m: Vec<[f64; 2]>`: seedling (x, y), m. Length must equal `count`.
- `count: u32`
- `mean_height_m: f64`: m
- `light_history: Vec<[f64; 2]>`: per year, `[spring, summer]` floor light, mol PAR per m² of ground over the pass period. Index 0 is the oldest year.

`struct Site`
- `latitude_deg: f64` (44.0), `fertility: f64` (F, 1.0 at reference, §12 item 5), `diffuse_share: f64` (0.3, in [0, 1]), `block_side_m: f64` (60.0 default), `torus: bool` (true)
- `Site::default_ne()`

`struct Stand`
- `site: Site`, `year: i32`, `trees: Vec<Tree>`, `cohorts: Vec<Cohort>`
- `seed_input_per_m2_yr: f64`: seedlings per m² of block per year, before survival
- `background_mortality_per_yr: f64`: fraction per year, in [0, 1]
- `empty(site, year)`, `validate()` (unique ids, positions inside block, cohort counts)

### light (T03)

`enum Pass { Spring, Summer, Sky }` with `ALL` and `index()`.

`struct PerPass<T> { spring, summer, sky }` with `get(pass)`.

`struct Direction { dir: [f64; 3], weight: f64, pass: Pass }`
- `dir`: unit vector from ground toward source (east, north, up)
- `weight`: mol PAR per m² of ground over the pass period. A pass's weights sum to its incident light.

`struct LightConfig { floor_cell_m: f64, torus: bool }`

`struct FloorGrid { cell_m: f64, n: usize, values: PerPass<Vec<f64>> }`
- Row-major, `index = iy * n + ix`. Values are mol PAR per m² of ground over the pass period.
- `new(side_m, cell_m)`, `area_m2()`, `sample(x_m, y_m, pass)` (nearest cell, coordinates wrap modulo the covered side)

`struct LightResult`
- `n_trees`, `n_cells`
- `absorbed: PerPass<Vec<f64>>`: absolute mol PAR per pass, per tree cell (not per m²), index = `offsets[tree] + cell`
- `entering: PerPass<Vec<f64>>`: absolute mol PAR per pass, per tree cell. The inward boundary flux: for each ray, the flux at each point where it enters the cell, summed over separate crossings. Same indexing as `absorbed`.
- `floor: FloorGrid`
- `incident: PerPass<f64>`: mol PAR per m² of ground over the pass period
- `transmitted: PerPass<f64>`: absolute mol PAR per pass, per block. Sum of floor values (mol PAR per m² of ground) × cell area (m²).
- `energy_residual() -> PerPass<f64>`

`trait LightModel { fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult; }`

**Energy identity (per pass, all in mol):** Σ absorbed + transmitted = incident × `floor.area_m2()`. `incident` is mol PAR per m² of ground, so it is multiplied by the block area in m² to give mol.
Doc test: `OpenSky` closes it. Light models must close it to 1e-9 per ray (§12 item 2).

`incident_per_pass(&[Direction])` and `OpenSky` (stub) are provided.

### params (T04)

Registry CSV columns, in any order, all required:
`name, unit, category, kind, value, lo, hi, scale, species, source, page, status, note`

- `category`: 1 to 6. `scale`: `linear` or `log` (log needs lo > 0). `lo ≤ value ≤ hi`. Names unique.
- `Registry::parse(text)`, `version()` (FNV-1a-64 of the file bytes), `get`, `rows`, `len`.

Parameter file: `name = value` lines. `#` starts a comment. The loader rejects unknown keys, duplicates, non-finite values, syntax errors and out-of-domain values. Keys not written take the registry default.

- `Params::parse(text, &Registry) -> Result<Params, ParamError>`
- `Params::get`, `iter`, `to_text()` (sorted, shortest round-trip floats), `hash_hex()`

The example registry used by the tests is `tests/fixtures/registry_example.csv`. The real registry is `tools/tuning/registry.csv` (T30, Agent B). It copies this schema.

### output (T05)

- Constants: `STAND_COLUMNS`, `TREE_COLUMNS`, `DBH_MIN_STAND_CM = 12.7` (5 in), `SAW_DBH_MIN_CM = 27.94` (11 in).
- `enum MortalityCause { None, Starvation, Background, Size }`, `code()` gives `none`, `starvation`, `background`, `size`.
- `struct StandAnnual` (SI): `year`, `ba5_m2_ha`, `qmd5_cm`, `tpa5_per_ha`, `ht5_m`, `saw_ba_m2_ha`, `lai`, `gpp_g_c_m2_yr`, `npp_g_c_m2_yr`, `dead_starve_per_ha`, `dead_background_per_ha`, `dead_size_per_ha`
- `struct TreeAnnual` (SI): `year`, `tree_id`, `species`, `x_m`, `y_m`, `dbh_cm`, `ht_m`, `crown_base_m`, `crown_radius_m`, `leaf_area_m2`, `absorbed_{spring,summer,sky}_m2`, `npp_g_c`, `reserve_g_c`, `cause`
- `stand_header()`, `stand_row(&StandAnnual)`, `tree_header()`, `tree_row(&TreeAnnual)`: imperial, fixed 6 decimals.
- `fnv1a64(&[u8]) -> u64`, `fnv_hex(u64) -> String` (16 lowercase hex digits)
- `struct Manifest` (see below)

`stand_annual.csv` columns:
`year, ba5_ft2_ac, qmd5_in, tpa5_ac, ht5_ft, saw_ft2_ac, lai, gpp_lbc_ac_yr, npp_lbc_ac_yr, dead_starve_ac, dead_background_ac, dead_size_ac`

`trees_annual.csv` columns:
`year, tree_id, species, x_ft, y_ft, dbh_in, ht_ft, crown_base_ft, crown_radius_ft, leaf_area_ft2, absorbed_spring_ft2, absorbed_summer_ft2, absorbed_sky_ft2, npp_lbc, reserve_lbc, mortality_cause`

**Manifest** (`manifest.json`). Canonical text, one `key=value` line each, in this fixed order:
`schema` (1), `params_hash`, `registry_version`, `git_commit`, `build_profile`, `site`, `initial_stand`, `species_config`, `years`, `step`, `resolution_m`, `tiling`, `sun_config`, `sky_config`, `seed`.

- `hash_hex()` is FNV-1a-64 of the canonical text.
- `threads` is written to `manifest.json` but **excluded from the hash** (see questions).
- Golden test: `tests/fixtures/manifest_golden.txt`, hash `ce768d0d3954b6c1`.

### rng (T06)

`enum Stream` (`#[repr(u64)]`, tags fixed): `Mortality=1, SeedArrival=2, Mast=3, Placement=4, SunJitter=5, SkyRotation=6`.

- `splitmix64(u64) -> u64`
- `u64_draw(seed, stream, year, entity, draw) -> u64`: chained SplitMix64 over each counter component
- `u01(seed, stream, year, entity, draw) -> f64` in `[0, 1)` with 53 bits

Pure function. Adding an entity leaves other entities' draws unchanged. Tests: χ² uniformity (10 bins, critical 27.88 at p = 0.001), counter independence, per-component sensitivity.

## Changelog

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

## Changelog

### 2026-12-09 — light and leaf units (WAVE2 Q32, Q38; M1, M2, M4)
- Light unit is mol PAR per m² of ground over the pass period, everywhere light is carried: `Direction.weight`, `incident`, `FloorGrid`, `Tree.lagged_light`, `Cohort.light_history`. `LightResult.absorbed`, `entering` and `transmitted` are absolute mol PAR per pass, not per m² (corrected in the changelog table, same date). This replaces FSE. The scale from `∫ sin α dt` to mol PAR is applied once, in `light::directions`; carbon and leaf use the light as given and divide by leaf area where needed. `Tree.lagged_light` type corrected to `PerPass<Vec<f64>>` (matches the entry above).
- `leaf::payback_g_c`: spring is its own carbon substep. The leaf-on light (summer plus sky) is one saturating response through `Pass::Summer` (Q38). `Pass::Sky` is never passed to carbon.
- `leaf::update_foliage`: empty cells are valued at their entering light (M2). When the crown base rises, cells re-bin and leaf area is conserved (M4).

### 2026-12-09 — pre-wave-2 contract fixes (Opus must-change list, WAVE1_DECISIONS.md)
- `LightResult.n_cells` replaced by `offsets: Vec<usize>` (per-tree start index; mixed hemlock and deciduous stands).
- `Tree.lagged_light` is now `PerPass<Vec<f64>>` (kept per pass, not summed).
- `Tree.npp_history_g_c` added, capped at `HISTORY_YEARS = 5` (placeholder).
- Default block side 64 m (was 60 m). `FloorGrid::new` panics unless the side is an exact multiple of the cell size.
- `StandAnnual`: `stand_id`, `seed`, `tpa_all_per_ha`, `seedlings_per_ha`, `ba_all_m2_ha`, `qmd_all_cm` added; `STAND_COLUMNS` now 18 columns.
- Sawtimber threshold per species (`Species::saw_dbh_min_cm`: hardwoods 11.0 in, softwoods 9.0 in); the global `SAW_DBH_MIN_CM` is removed.
- Not yet done (should-change list, deferred): `RngStream` additions `SeedlingSurvival`/`Handover`, cohort `born_year`, registry vocabulary validation in `params.rs`.
