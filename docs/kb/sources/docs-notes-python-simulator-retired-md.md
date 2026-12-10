---
title: "Retired Python simulator"
slug: docs-notes-python-simulator-retired-md
source_path: /home/ben/projects/ForestSim/docs/notes/python-simulator-retired.md
group: notes
kind: notes
status: read
tags: [simulator, python, rust-engine, parameters, placeholders, parity, northeast-forest, model-constants]
data_refs: [tools/tuning/registry.csv]
summary: Retired Python simulator files (last at af0531c) replaced by the Rust ne-engine; lists the placeholder constants at retirement and where Python and Rust values differ.
---

# Retired Python simulator

## What it is

A project note (internal, undated in the file) recording that three Python modules, `tools/ne_constants.py`, `tools/ne_stand_generator.py` and `tools/ne_stand_sim.py`, were replaced by the Rust engine in `tools/ne-engine`, which compiles to the browser. It gives the last commit that contains the Python files, the commands to restore them, a snapshot of the Python constants at retirement, and the four cases where Python and Rust values disagree. The viewer's packing and build scripts (`tools/viewer/*.py`) are still Python and remain in use.

## Key facts

- Last commit containing the retired files: `af0531c` (section "Values at retirement", opening lines).
- Snapshot is the printed output of `python3 tools/ne_constants.py` at `af0531c`, listing only constants with status placeholder, choice or open (section "Values at retirement").
- GENERATOR `block_acres` = 10 (choice); `target_ba` = 65.0 (choice); `q_factor` = 1.5 (choice, reverse-J per 2-in class); `class_width_in` = 2 (choice); `min_dbh_in` = 3.0 (choice).
- GENERATOR `mix_default` basal-area shares: SM 0.35, YB 0.15, AB 0.15, RM 0.10, EH 0.10, WA 0.05, WP 0.05, RS 0.05 (choice).
- Mix shares sum to 1.00 (derived by us from the listed values).
- GENERATOR `hopkins_index` = 0.0 (placeholder); crown width uses it, to be set from island elevation and latitude.
- LIGHT `k_evergreen` = 0.75 (placeholder); the note says to test across its range and not treat it as sourced.
- GROWTH `GROWTH_CYCLE_YEARS` = 10 (choice); `SITE_INDEX_BASE` = 60.0 (placeholder).
- SIM `years` = 50 (choice); `light_layer_on` = False (choice).
- MORTALITY `DD_ONSET_RD` = 0.55 (placeholder); `DD_RATE_PER_YEAR` = 0.1 (placeholder); `BACKGROUND_MORT_PER_YEAR` = 0.002 (placeholder).
- ESTABLISHMENT `SEED_RAIN_PER_ACRE_YR` = 200.0 (placeholder); `GERM_MAX` = 0.3; `GERM_HALF_LIGHT` = 0.2; `SEEDLING_SURVIVAL` = 0.1; `SEEDLING_DBH_IN` = 0.5; `SEEDLING_HT_FT` = 1.5 (all placeholder).
- Open items at retirement: `shade_response_curve`, `leaf_on_dates`, `mwt_replaces_light`, `MORT_MWT_SHADE`, `CROWN_WIDTH_SUSPECT` (listed as ['YB']).
- Python vs Rust, seed rain: 200 vs 1400 per acre per year (section "Where the Python values differ").
- Python vs Rust, germination: `GERM_MAX` 0.30 vs 1.00; `GERM_HALF_LIGHT` 0.20 vs 0.01.
- Python vs Rust, seedling survival: `SEEDLING_SURVIVAL` 0.10 vs 1.00.

## Use in this project

Answers the question "which Python constants existed, and which values were placeholders, at retirement" and "how do the old Python seeding and germination values differ from the Rust engine the browser uses". It is the reference for tracing a simulator parameter back to its pre-Rust value. Parameter sourcing is tracked in `tools/tuning/registry.csv`.

## Caveats

- Values are placeholders, choices or open items as the note itself labels them. Most are not sourced from measurements, and the note says so for `k_evergreen`.
- The note is a text summary of printed output. It was not checked against `af0531c` in this pass, and the values were not re-run.
- Units are not stated for every constant. `CROWN_RATIO_UNITS` is marked "inferred" and the note asks for confirmation.
- `CROWN_WIDTH_SUSPECT` flags a likely column misalignment: YB gives 53 ft at 16 in.
- The note does not say which of the Python or Rust values is correct for each difference; it states only that the Rust values are the ones the browser uses.
- The parity test `tools/ne-engine/tests/parity.rs` keeps the Python golden numbers as literals (per the note), so the test runs without Python. This was not verified here.

## Related

None confirmed by slug; omitted.
