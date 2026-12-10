---
title: NE stand batch output format for the 3D view
slug: docs-scenes-ne-stand-batch-output-md
source_path: /home/ben/projects/ForestSim/docs/scenes/ne-stand-batch-output.md
group: scenes
kind: data-description
status: read
tags: [ne-engine, batch-output, csv-format, 3d-view, mortality, establishment, light-layer, simulation-output]
data_refs: []
summary: Describes the stands.csv and trees.csv output of the Rust ne-engine batch run, its 10-year cycle limits, and placeholder mortality, establishment and light results.
---

# NE stand batch output format for the 3D view

## What it is

Format specification and usage notes for the batch output of the Rust engine in `tools/ne-engine`, written for the 3D viewer. It covers the `ne-engine batch` command line, the 10-by-10 block layout of stands, the column definitions of `stands.csv` (one row per stand per cycle) and `trees.csv` (one row per tree per logged year), and the limits that matter for animation. It also documents three placeholder model options (density-dependent mortality, establishment, and a light layer) and their test results. The author is not named in the file; it is an internal project document with no publisher or date.

## Key facts

- Batch command: `cargo run --release -- batch 100 50 8 out/stands.csv out/trees.csv` (N stands, years, threads, stands CSV, trees CSV). Output is identical for 1 and 4 threads (Determinism section).
- A 100-stand, 50-year batch with tree logging gives about 1.0 million tree rows, 53 MB as CSV, in 0.4 s on 8 threads (Limits / size line).
- Stand layout: 10-acre blocks, side = sqrt(43,560 × 10) ≈ 660 ft (derived from the stated formula). A 100-stand batch tiles a 6,600 ft square (derived).
- Growth is logged in 10-year cycles; the log holds cycle-end states only (Limits for animation).
- Site index is a placeholder grid of 50 to 70 ft at base age 50 (header and stands.csv table).
- Species guide codes in trees.csv: SM, YB, AB, RM, WA, EH, WP, RS (8 codes; trees.csv table).
- Density-dependent mortality: MAX_SDI = 305.9, sourced to Solomon & Zhang (2000) as the TPA on the mixed-hardwood maximum line at QMD 10 in. Background loss 0.2%/yr below RD 0.55; rises linearly to 10%/yr at RD 1. Onset and rate are unsourced placeholders (densdep section).
- Establishment: seed supply 200 seeds/ac/yr; germination = 0.30 × L / (L + 0.20); 10% seedling survival; seedlings enter at 0.5 in DBH and 1.5 ft height (establish section).
- Pasture example (4 stands, 100 years, 4 threads): a grid stand starts at about 146 TPA, passes the density onset around year 50, and falls to about 87 TPA by year 100. A pasture start reaches about 322 TPA by year 100, just under the onset (densdep section, test results).
- Flat mortality test stand: trees per acre fell from 146 to 64 in 10 years and to 2 by year 50. The doc calls this implausible (Mortality section).
- Mortality per tree is about 8.4% per year for every tree in the test (derived from the document's statement of the formula output).
- Light-layer test stand (60 ft²/ac start, 50 years, SI 60): basal area 115 ft²/ac with light off, 104 ft²/ac with light on (light section).
- Light-layer year-0 result: mean relative light 0.80; 11% of trees below 0.5 relative light (light section).
- Light-layer parameters: crown depth 0.45 × height and crown radius 0.1 × DBH in cm (Beaudet et al. 2002); deciduous leaf-on placeholder 42% of the year; evergreen k = 0.75 (placeholder).

## Use in this project

This note is the reference for reading the ne-engine batch CSVs into the 3D viewer, including tree IDs, positions and the layout offsets. It also records which model options are placeholders, so the stand-level BA and TPA numbers from the test runs should not be read as calibrated results.

## Caveats

- All numbers in the Key facts section are model outputs or test runs of the placeholder engine, not field measurements. None is a hard-data observation, so `data_refs` is empty.
- The status line says light and mortality are off by default, but the file also documents `densdep`, `establish` and `pasture`, which are also off by default. The defaults are stated per option, not in one place.
- Mortality is marked "not trustworthy yet": MWT is set to 0 for all species and the MR form may be misread. Its output should not be used.
- Yellow birch crown widths are flagged as suspect; the file defers to a one-stand note that was not opened here.
- Germination, seed supply, survival, density onset and rates, and the light shade exponents are unsourced placeholders (only MAX_SDI is sourced).
- The pasture and grid figures (146, 87, 322 TPA) come from single runs and are not averaged across seeds.
- The 53 MB size and 0.4 s runtime are the author's reported values; they were not re-run for this note.
- Units are mixed: ft and ft² per acre for stand metrics, inches for DBH, feet for height and positions, and a 0 to 1 scale for relative light.

## Related

No related notes are linked; the slugs of other source notes were not verified in this pass. The file also refers to `tools/ne_constants.py` (MORTALITY and ESTABLISHMENT constants) and to Beaudet et al. 2002 for crown geometry, neither of which was read here.
