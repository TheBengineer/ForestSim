---
title: Stand observations and plots README
slug: tools-stand-plots-readme-md
source_path: /home/ben/projects/ForestSim/tools/stand_plots/README.md
group: tools
kind: code-doc
status: read
tags: [stand-observations, basal-area, trees-per-acre, forest-inventory, keeton, raymer, fia, plotting]
data_refs: [docs/research/stand-observations.csv, docs/research/published-stand-data.csv]
summary: How-to README for the stand observation CSV (column meanings, unit conversions, source list) and the matplotlib plotter that draws it.
---

# Stand observations and plots README

## What it is

Project README (not a published source) for the stand observation workflow in ForestSim. It states that one CSV, `docs/research/stand-observations.csv`, holds every observed stand row used in the project, and that `tools/stand_plots/plot_stand.py` draws PNG plots from it into `docs/research/plots/`. It covers how to append rows by hand, the column schema, unit conversions, how to add a simulation run to the plots, and the provenance of each source group.

## Key facts

- Data file: `docs/research/stand-observations.csv`, one row per observation (README line 5).
- Plot output: `docs/research/plots/*.png` from `tools/stand_plots/plot_stand.py` (line 6).
- Do not re-run `import_observations.py`; it rebuilds the CSV from published tables and drops hand-added rows (lines 10-11).
- Column `status` takes `verified`, `project_extract`, or `unverified` (line 26).
- Column `data_kind` takes `measured_plot`, `measured_median`, `model`, or `simulated` (line 22).
- Age can be exact (`stand_age_yr`) or a class (`age_min_yr`, `age_max_yr`, `age_kind` = `class` or `class_open`) (lines 20-21).
- Basal area conversion: m²/ha × 4.356 = ft²/ac (line 29).
- Trees per acre conversion: stems per hectare ÷ 2.471 = trees per acre (line 30).
- Diameter conversion: cm ÷ 2.54 = inches (line 30).
- Keeton et al. 2011 counts live trees over 5 cm (2.0 in); FIA counts 5 in and up. The two are not directly comparable (lines 32-33).
- Keeton et al. 2011, Forest Science 57(6), Table 1: 56 plots in Maine, New Hampshire, New York; ages are class definitions (line 54).
- Raymer et al. 2013, Ecosphere 4(5), Table 1: undisturbed Harvard Forest stand types at 230, 132, and 135 years; girdled and post-hemlock-decline columns excluded as disturbed (line 55).
- FIA DataMart state medians by age class come from `docs/research/published-stand-data.csv` (line 56).
- Solomon & Leak 1986 (NE-578) Table 7 is model output, not measured (line 57).
- Spurr 1956 and Bartlett (NRS-132 p.8) have no usable age and are kept for reference only (line 58).
- Nash et al. 2024 (Can. J. For. Res.) rows are `unverified`; their basal area values are in figures not yet read, and the README calls this the best candidate for the young-stand gap (line 59).
- Plotter reads `ba_all_ft2_ac` and `tpa_all_ac` from a run's `stand_annual.csv`, which count all trees and seedlings (lines 39-45).
- Python environment: `~/.venvs/forestsim-plots` (matplotlib; system pip is locked under PEP 668) (lines 37, 48-50).

## Use in this project

Explains how to add a new observed stand row or a simulation run to the comparison plots, and which unit and diameter-threshold rules keep observed and simulated basal area and trees per acre comparable. It is the entry point for anyone editing the stand observation table.

## Caveats

- This is a how-to README, not a data source. It contains no stand measurements of its own; the only numbers are the conversion factors and the table references above, which are stated in the file.
- The 0.6 and other derived values are not in this file; do not take numbers from here without checking the CSV or the original table.
- Source provenance lines cite table and page numbers as written by the project. They were not checked against the printed sources in this pass.
- The README references files that were not opened for this note (`plot_stand.py`, `import_observations.py`, `published-stand-data.csv`).
- The `all-size` definition is an assumption the README asks the reader to honor. Whether each observed row matches it depends on its `*_min_dbh_in` value.

## Related

Related notes are omitted because the slugs of the sibling source notes are not confirmed in this pass.
