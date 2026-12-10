# Stand observations and plots

One data file holds every stand observation we use, and one script draws the plots from it.

- Data: `docs/research/stand-observations.csv` (one row per observation, with its source)
- Plots: `tools/stand_plots/plot_stand.py` writes `docs/research/plots/*.png`

## Adding data

Append a row to `docs/research/stand-observations.csv`. Do not re-run `import_observations.py`:
it rebuilds the file from the published tables and would drop hand-added rows.

Columns:

| column | meaning |
|---|---|
| `id` | unique, short: `source_key` (for example `nash2024_h2`) |
| `source`, `citation`, `url` | where it came from; give the table or figure number |
| `region`, `state`, `forest_type`, `land_use_history` | stand description; `land_use_history` is `Pasture` or `Woodlot` when the source says so |
| `stand_age_yr` | exact age, when the source gives one |
| `age_min_yr`, `age_max_yr`, `age_kind` | an age class, when that is all the source gives (`class`, or `class_open` for an open-ended class such as "over 150") |
| `data_kind` | `measured_plot`, `measured_median`, `model`, or `simulated` |
| `ba_ft2_ac`, `ba_min_dbh_in` | basal area, and the smallest diameter it counts |
| `tpa`, `tpa_min_dbh_in` | trees per acre, and the smallest diameter it counts |
| `qmd_in` | quadratic mean diameter, when given |
| `status` | `verified` (values checked against the printed source), `project_extract` (copied from a project table), or `unverified` (read from text or a figure, not checked) |
| `notes` | anything that limits use: an age that is a class definition, a figure that was read by eye, and so on |

Use metric units from the source converted to imperial: basal area ×4.356 (m²/ha to ft²/ac),
stems per hectare ÷2.471 (to trees per acre), cm ÷2.54 (to inches).

Keep `ba_min_dbh_in` and `tpa_min_dbh_in` honest. Keeton's plots count live trees over 5 cm
(2.0 in) and FIA counts 5 in and up, so they are not directly comparable and the plots say so.

## Plotting

    ~/.venvs/forestsim-plots/bin/python tools/stand_plots/plot_stand.py

To add a simulation run, pass its folder (it must contain `stand_annual.csv`):

    ~/.venvs/forestsim-plots/bin/python tools/stand_plots/plot_stand.py \
        --run "pasture seed 1=/path/to/run_dir"

The plotter draws simulated basal area and trees per acre from `ba_all_ft2_ac` and
`tpa_all_ac`, which count every tree and seedling. That is the all-size definition the observed
rows use only when their `*_min_dbh_in` says so. Compare like with like.

Matplotlib lives in `~/.venvs/forestsim-plots` because system pip is locked (PEP 668). To rebuild it:

    python3 -m venv ~/.venvs/forestsim-plots && ~/.venvs/forestsim-plots/bin/pip install matplotlib

## Where the rows came from

- Keeton et al. 2011, Forest Science 57(6), Table 1: 56 plots (Maine, New Hampshire, New York). Ages are class definitions.
- Raymer et al. 2013, Ecosphere 4(5), Table 1: undisturbed stand types at Harvard Forest (230, 132, 135 years). The girdled and post-hemlock-decline columns are left out because they are disturbed.
- FIA DataMart state medians by age class, from `docs/research/published-stand-data.csv`.
- Solomon & Leak 1986 (NE-578) Table 7: model output, not measured.
- Spurr 1956 and Bartlett (NRS-132 p.8): no usable age, kept for reference.
- Nash et al. 2024 (Can. J. For. Res.): listed as `unverified`. Its basal area values are in figures that have not been read yet. This is the best candidate for the young-stand gap.
