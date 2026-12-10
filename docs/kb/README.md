# ForestSim knowledge base

Start here. Everything we know about stand basal area, trees per acre, thinning response and the sources behind them.

## Find things

- **Index:** [INDEX.md](INDEX.md) lists every data set, every source note by group, and tags.
- **Search from the terminal:**

  ```bash
  python3 tools/kb/search.py "thinning basal area"
  python3 tools/kb/search.py "sawtimber" --data
  python3 tools/kb/search.py --tag young-stands
  python3 tools/kb/search.py --data-set stand-observations --head 20
  ```

- **Machine index:** [index.json](index.json) (used by the search tool).

## Hard data (use these for numbers)

| id | file | what it holds |
|---|---|---|
| `stand-observations` | [docs/research/stand-observations.csv](../research/stand-observations.csv) | One row per observation with source, age, basal area, trees per acre, minimum diameter and status |
| `bartlett-compartment-stand-metrics` | [docs/research/bartlett-compartment-stand-metrics.csv](../research/bartlett-compartment-stand-metrics.csv) | Basal area and trees per acre by Bartlett compartment and year, 1931 to 2017 (derived by us) |
| `kane-plot-metrics-derived` | [docs/research/sources/kane_plot_metrics_derived.csv](../research/sources/kane_plot_metrics_derived.csv) | Kane plot basal area by year (derived; assumes 0.6 ac measured per plot) |
| `extracted-records` | [docs/kb/data/extracted-records.csv](data/extracted-records.csv) | 337 records from ten readable PDFs, each with a verifier verdict |
| `published-stand-data` | [docs/research/published-stand-data.csv](../research/published-stand-data.csv) | NE-578 model basal area, FIA class medians, NRS-132 QMD by age |
| `registry` | [tools/tuning/registry.csv](../../tools/tuning/registry.csv) | Simulator parameters with their sources |

Plots of these data: `docs/research/plots/` (regenerate with `tools/stand_plots/plot_stand.py`).

## Status values

- `verified`: checked against the printed table or text.
- `project_extract`: copied from an existing project table.
- `measured_median`: a state or class median, not a single stand.
- `model`: simulated, not measured.
- `extracted_unverified`: read from a source, not yet checked.
- `unverified`: read from a figure or abstract only.

Always check `status`, `age_kind` (exact, class or approximate) and `ba_min_dbh_in` before comparing rows.

## Source notes

Each source has one note in [sources/](sources/). Notes start with frontmatter (title, source path, kind, status, tags, data it supports, one-line summary), then key facts, use, caveats and related links.

Notes come in three kinds of coverage:

- **read**: the note was written from the full text.
- **partially-read**: parts were unreadable (scans, OCR, binary PDFs), and the note says which.
- **catalogued**: listed from the file name or header only. Supplements and large CSVs are catalogued.

## Add a source or a data row

1. Add the row to `docs/research/stand-observations.csv` with its source, status and notes.
2. Write a note in `docs/kb/sources/<slug>.md` using the same frontmatter (copy an existing note).
3. Run `python3 tools/kb/build_kb.py index` to rebuild [INDEX.md](INDEX.md) and [index.json](index.json).

`tools/kb/make_manifest.py` lists the files in scope. `tools/kb/build_kb.py scripted` writes notes for new CSV and catalogue files and never overwrites a note that was read.

## Scope

- `docs/research`, `docs/plans`, `docs/notes`, `docs/scenes`, and the top-level design documents in `tools/tuning`.
- The Kairon research dump at `/home/ben/projects/Kairon/research/PDFs` (PDFs and data). Notes point to those files and do not copy them.
- Not covered: simulator run outputs under `tools/tuning/out` and `tools/tuning/experiments` (large generated files), and source code.
