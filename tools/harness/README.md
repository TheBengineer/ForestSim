# Research comparison harness

This harness boots the New England stand simulator (`tools/ne-beta/target/release/sim`),
runs named tests with fixed seeds and settings, and compares the stand-level
basal area (BA) and trees per acre (TPA) with the measured research observations in
`docs/research/stand-observations.csv`. It writes `out/report.md` and `out/report.json`.

It only reads `docs/`. It does not change the simulator or the registry.

Standard library only. Python 3.11 or later.

## Run it

```sh
cd /home/ben/projects/ForestSim
python3 tools/harness/run_harness.py --list                    # test names and settings
python3 tools/harness/run_harness.py --dry-run                 # print sim commands, run nothing
python3 tools/harness/run_harness.py --only smoke_plumbing_5yr # one test
python3 tools/harness/run_harness.py                           # all tests
```

Options:

- `--only NAME` runs one test. Repeat it to run several.
- `--list` prints each test with its stand, light, years, seed, check flag and comparison window.
- `--dry-run` prints each sim command and a rough runtime estimate. It creates no output.
- `--sim PATH` overrides the sim binary. The default comes from `tests.json`.
- `--tests PATH` uses a different test file.

Exit status is 0 when every test passes, is `no_data`, or is `not_run`. It is 1 when any
test fails or errors.

Output layout:

```
tools/harness/out/
  report.md                     human-readable summary and per-test comparison tables
  report.json                   everything, including every comparison and skipped row
  <test>/sim.log                the exact sim command, exit code and stdout/stderr
  <test>/<stand>_<light>_y<years>_s<seed>_t<threads>/   sim outputs (stand_annual.csv, trees_annual.csv, manifest.json, checks.csv)
```

Tests with identical run settings (stand, light, years, seed, threads, start year, `--set`
overrides, params file and `--check`) share one sim run. The second test's report says so.
`pasture_growth_ba_tpa` and `mature_80_plus` are one run.

## Tests

`tests.json` defines the tests. Top-level `defaults` set the sim binary, registry,
observation file, start year (2000), threads (8), stand (pasture), light (c2) and seed (1).

| test | what it runs | what it checks |
|---|---|---|
| `smoke_plumbing_5yr` | pasture, 5 years, `--check` | Plumbing only. Passes when the sim exits 0. |
| `pasture_growth_ba_tpa` | pasture, 250 years, seed 1, c2 | BA and TPA against every measured observation whose age window fits the horizon. Passes only if every compared value is within tolerance (`min_pass_fraction` 1.0). |
| `invariants_pasture` | pasture, 60 years, `--check` | Passes when every per-year invariant holds (exit 0, `checks.csv` written). No research data. |
| `young_stand_0_50` | pasture, 60 years | Observations whose whole age window is within 0-50. Reports `no_data` when none match. |
| `mature_80_plus` | pasture, 250 years | Observations whose whole age window is 80 years or older. |

Test status values:

- `pass`: the run succeeded and the comparison met `min_pass_fraction`, or it is an invariant test that exited 0.
- `fail`: the comparison fell below `min_pass_fraction`, or a `--check` run exited non-zero.
- `error`: the sim failed to run (non-zero exit without `--check`), or its outputs are missing.
- `no_data`: the run succeeded but no observation was compared.
- `not_run`: the test was not selected.

## What a comparison means

Observations used: `status` is `verified` or `project_extract`, and `data_kind` starts with
`measured`. That covers `measured_plot` and `measured_median`. Rows with `data_kind` = `model`
(Solomon & Leak SIMTIM yield tables) are excluded because they are simulated yield, not
measurement. `unverified` rows are excluded.

Age matching. Each observation has a stand age or an age window.

- An exact `stand_age_yr` is a window of one year.
- A `class` row (for example `age_min_yr` 80, `age_max_yr` 150) is a window.
- An open-ended row (`age_min_yr` 150, no max) runs to the simulated horizon.
- An observation is compared only if its whole window lies inside the test's `age_window`.
- Sim age = `year - start_year`. For windows, the sim value is the mean over the sim ages in the window that the run covers.
- Windows that the run never reaches are counted as `outside_horizon`. They are not compared.

Value match. The sim value must lie within the observed value +/-25%. The tolerance is set per test in `compare.tolerance_pct`.

Column choice. Observations report a minimum DBH. Sim columns are chosen to match:

| observed minimum DBH | BA column | TPA column |
|---|---|---|
| 5.0 in | `ba5_ft2_ac` (5 in and up) | `tpa5_ac` (5 in and up) |
| below 5 in (for example 2.0, 4.5) | `ba_all_ft2_ac` (all trees) | not compared |
| not reported | not compared | not compared |
| above 5 in | not compared | not compared |

`tpa_all_ac` is never used. It counts seedlings too, so it does not match any DBH-limited
survey. TPA under 5 in cannot be matched because the stand output has no per-size TPA column. Those
rows appear under "Skipped" in the report with the reason.

Pass fraction. `fraction_passed` is passed comparisons divided by compared comparisons.
Each observation gives one BA and one TPA comparison when both values and columns exist.

## Known limits

- **Measured vs model.** SIMTIM rows (`model`) are excluded. The FIA rows (`fia_*`) are
  population medians across all forest conditions, not single stands. Read them as ranges.
- **Sparse young data.** Few observations are under 50 years. Most of the 0-50 data is FIA
  class medians (31-50 years) and one approximate clearcut row (`ne_rp139_young`, 25 years,
  0.5 in minimum DBH, a different land use than the pasture start). `young_stand_0_50` can
  return `no_data` or compare against a handful of rows.
- **Minimum DBH differs between surveys.** Survey minimums range from 0.5 to 6 in. A BA value
  from a 2.0 in survey is compared with the sim's all-tree BA, which includes the smallest
  trees the sim carries. The difference is not corrected. A 4.5 in survey is compared with
  the all-tree BA too, which gives the sim more small trees than the survey counted.
  The report shows each row's minimum DBH.
- **Unknown minimum DBH.** Several rows give no minimum DBH (Raymer, Spurr, Bartlett 1936/NRS-13,
  some Argonne rows). They are skipped, not guessed.
- **Land use and history.** Observations are mostly old-growth, thinned, selectively cut
  or residual-stand plots. The simulated stand is a pasture that starts with no trees and
  regenerates from seed input. A mismatch can reflect the starting condition, not growth.
- **Calendar-year series not used.** `bartlett-compartment-stand-metrics.csv` and
  `sources/kane_plot_metrics_derived.csv` are indexed by calendar year. The stand origin
  year is not recorded for them, so their ages are unknown. They are not compared.
- **Single seed.** Every test uses one seed. A pass or fail says nothing about seed spread.
- **Runtime.** A 250-year pasture run at 8 threads has not been timed on a grown stand. The
  rough estimate in `--dry-run` assumes 2 s per year at 8 threads, interpolated from the
  measured 1.3 s/yr at 16 threads and 12 s/yr at 1 thread. Expect about 8 minutes for 250
  years and about 2 minutes for 60. The 5-year smoke run took 0.08 s because a pasture
  starts empty.

## Add a test

Add an object to the `tests` array in `tests.json`:

```json
{
  "name": "pasture_growth_ba_tpa_tuned",
  "description": "Pasture 120 years with a fertility override, compared with all measured rows.",
  "years": 120,
  "check": false,
  "set": { "fertility": "1.1" },
  "params": null,
  "compare": { "age_window": [0, null], "metrics": ["ba", "tpa"], "tolerance_pct": 25, "min_pass_fraction": 1.0 }
}
```

Fields:

- `name` must be unique. Use letters, digits, `_` or `-`.
- `stand`, `light`, `seed`, `threads`, `start_year` override the defaults. The defaults are pasture, c2, 1, 8 and 2000.
- `set` is a map of registry names to values. Each becomes `--set name=value`.
- `params` is an optional path relative to the repo root, passed as `--params`.
- `check: true` adds `--check` and passes when the sim exits 0.
- `compare: null` runs the sim with no research comparison.
- `compare.age_window` is `[lo, hi]`. Use `null` for an open upper bound.
- `compare.min_pass_fraction` is the fraction of compared values that must pass. The default 1.0 means all must pass.

Check with `--list` and `--dry-run`, then run a short version with `--only` first.
