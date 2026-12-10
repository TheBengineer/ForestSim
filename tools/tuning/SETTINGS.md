# Simulator settings

`registry.csv` is the one file for every tunable setting and every unknown.
Each row has a name, unit, range (`lo`, `hi`), status, source and note.

## Adjusting a value without rebuilding

Three ways, in order of precedence (highest first):

1. `--set name=value` on the command line (repeatable), for example
   `sim run ... --set background_mortality=0.005`.
2. A parameter file, `--params file.txt`, with `name = value` lines.
3. The `value` column in `registry.csv`.

Every value is checked against its `lo`/`hi` range. A value outside the range is rejected.
The run's manifest records the resolved parameter hash, so every output says which settings made it.

## Conflicts between the registry and the code

Where the registry and the code disagree, the code value is used for now (agreed rule).
Each such row says `CODE VALUE IN USE` in its note, and the old registry value is kept there.
The conflicting rows are: `construction_cost`, `stem_fraction`, `background_mortality`,
`seed_input`, and `clump_multiplier` / `quantum_yield` (not read by the code).

## Live and inert rows

72 of the 89 rows are read by the simulator. Changing them changes the output.

17 rows are documentation only. The simulator does not read them, so editing them has no effect:

- `latitude_deg` (site latitude is set in code)
- `clump_multiplier`, `quantum_yield` (see conflicts above)
- `leaf_off_doy`, `sun_min_alt_deg`, `sky_min_z` (set in `light/directions.rs`)
- `sapwood_q10`, `hd_shade_plasticity`, `lateral_plasticity`, `reserve_years` (not used by the current model)
- `sun_directions`, `sun_directions_spring`, `sky_directions`, `crown_cells_shell`,
  `crown_cells_shell_hemlock`, `crown_cells_slice`, `floor_grid_m` (these set array sizes in code,
  so they are not yet runtime settings)

## Pending rows

Four rows have no value yet and cannot be set: `crown_allometry`, `crown_transmission_canham`,
`dark_resp_ref`, `wood_density`. The simulator does not use them.

## Structural constants that stay in code

These are not tunable: `LIGHT_CELL_M` (1 m), `LATERAL_SECTORS` (8), `DEMO_TREES` (16),
`HISTORY_YEARS` (5), `HANDOVER_HEIGHT_M` and `BREAST_HEIGHT_M` (1.37 m), the tolerances in `verify.rs`,
and the boundary rule and species mix in `recruit.rs`.
