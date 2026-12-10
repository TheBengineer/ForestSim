---
title: KaneEF S76 Maps
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-maps-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Maps.pdf
group: dump-supplement
kind: map
status: read
tags: [kane, s76, thinning-study, plot-layout, subplot, block-map, stand-number, rds-2016-0002]
data_refs: [kane-plot-metrics-derived]
summary: Four-page Kane S76 map set: an overview of Blocks 1-3 and per-block plot maps with plot numbers, stand numbers and leave-percent treatments. No plot or subplot area printed.
---
# KaneEF S76 Maps

## What it is
Four-page scanned map set (no text layer, read visually) for the Kane Experimental Forest Thinning Study 76, Elk County, Jones Township, PA. Page 1 is a USGS-style overview of Blocks 1, 2 and 3 with a scale bar. Pages 2-4 are "Individual Tree Measurement Map" sheets, one per block, with plot outlines, plot numbers, stand numbers and a treatment table or handwritten treatment labels.

## Key facts
- Page 1: Blocks 1, 2, 3 located on the Kane EF; subplot clusters drawn as 3x2 grids numbered 1-6 (top row 1 2 3, bottom row 6 5 4). Legend: "Plot, subplot, buffer boundaries"; "Block number" (circled); "Subplot number". Scale bar: 1 mile and 1 km.
- Block 1 (page 2): plots 1-11, stand numbers 27-37. Treatments: P1 40%, P2 70%, P3 80%, P4 control, P5 60%, P6 50%, P7 60%, P8 70%, P9 control, P10 30%, P11 50%.
- Block 2 (page 3): plots 1-10, stand numbers 38-47. Treatments: P1 70%, P2 control, P3 40%, P4 60%, P5 50%, P6 60%, P7 80%, P8 50%, P9 40%, P10 control. Corner markers (A1, A5, A9 ... K14, J19, I-4, B8) are drawn along plot edges.
- Block 3 (page 4): plots 1-11, stand numbers 48-58 (plot n = stand 47+n). Leave-percent labels: P1 70% from below; P2 control (uncut, 97% leave); P3 70% from above; P4 52-58% from below; P5 67% from middle; P6 58% from above; P7 60% from middle; P8 60% from below; P9 58% from above; P10 control (uncut, 100% leave); P11 71.5% from middle.
- Block 1 and 2 plots are shown as rectangles of different shape; Block 3 plots are drawn as rotated rectangles with a Telephone R/W and Seven Mile Road as reference lines.
- No plot dimension, subplot dimension, acreage or area label appears on any page.

## Use in this project
- Plot-to-stand mapping: use the stand numbers (27-58) and the plot-to-stand rule above when joining these maps to the Kane block data files.
- Treatment labels (percent residual or control) can be checked against the Kane block additional-info notes.
- Plot layout (6 subplots per plot) is useful for describing sampling geometry. It does not give area.
- Do not use these maps to set the sampled area per plot. `kane-plot-metrics-derived` assumes 0.6 ac measured per plot, which is not stated here.

## Caveats
- Values were read visually from scanned, partly handwritten images. Treatment percentages and stand numbers for Block 1 and Block 2 were read from typed or clear tables. Block 3 leave percentages were read from handwriting and are less certain: P4 (52 vs 58), P9 (58), P11 (71.5), and P2 (97) are uncertain.
- Overview subplot numbers are small at page scale. The 3x2 layout was confirmed at 300 dpi on one cluster only.
- Block 2 maps show corner coordinates (A1, K14 and similar) that were not interpreted.
- No scale bar on the block sheets, so no area can be derived from them.

## Related
- `docs/kb/sources/docs-research-sources-rds-2016-0002-supplements-kaneef-s76-density-equations-pdf.md` (notes that no plot area is printed).
- `docs/kb/sources/docs-research-sources-rds-2016-0002-data-kaneef-s76-block1-additional-info-csv.md`, `...-block2-...`, `...-block3-...` (block data notes).
- `docs/research/sources/kane_plot_metrics_derived.csv` (via `kane-plot-metrics-derived`, which assumes 0.6 ac per plot).
