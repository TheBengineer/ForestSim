---
title: KaneEF S76 Study Plan 1979
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-study-plan-1979-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Study_Plan_1979.pdf
group: dump-supplement
kind: plan
status: partially-read
tags: [kane, allegheny-hardwoods, thinning, study-plan, plot-design, sampling-area, cherry-maple, rds-2016-0002]
data_refs: [kane-plot-metrics-derived]
summary: 1979 USFS study plan (Ernst, Warren PA) for Allegheny hardwood thinning: 2.0 ac plots, 0.6 ac measured, 0.1 ac subplots, blocks aged 50 to 95 years, 30-100% stocking.
---
# KaneEF S76 Study Plan 1979

## What it is
Study plan 4110-FS-NE-1152-76, "Thinning Study in Allegheny Hardwoods", by Richard L. Ernst, Research Forester, Northeastern Forestry Sciences Laboratory, Warren PA. Dated October 12, 1979 (PDF p. 2). It sets the design for thinning-density and thinning-structure plots in cherry-maple stands on the Allegheny Plateau. The aim is growth and mortality rates for individual trees and stands, to build managed yield tables. Source: `docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Study_Plan_1979.pdf` (43 PDF pages; printed pages are numbered 1-21 with Appendices A-E).

## Key facts
- Plot size: each plot is 2.0 acres. The interior 0.6 acre is the measured plot. The surrounding 1.4 acres is an isolation strip (printed p. 4, PDF p. 6; printed p. 17, PDF p. 19).
- Layout: a rectangle of 5 chains by 4 chains, with a one-chain strip around a 0.6 acre interior (printed p. 17). The 5x4 chain figure is 2.0 acres and the interior 3x2 chain figure is 0.6 acre; both are derived from the stated chain dimensions, not stated in the plan.
- Subplots: 0.1 acre subplots, one square chain each. Inventories and thinnings are done on subplots. The interior six 0.1 acre subplots make up the 0.6 acre measured area (printed pp. 17-18, PDF pp. 19-20).
- Sampling in the measured plot: every tree is recorded to 0.1 inch by species down to 0.5 inch DBH (printed p. 18). Residual trees over 0.5 inch are numbered and measured to 0.01 inch after thinning (printed p. 19).
- Stand age: study range 30-100 years (printed p. 4, PDF p. 6). Stand age is set from stand history, or from ring counts of at least 10 of the larger trees cut (printed p. 13, PDF p. 15). No per-stand age is given.
- Block ages and CAP share (Appendix C, printed C1-C3, PDF pp. 37-39): Block 1 about 50 years, 30-60% CAPs. Block 2 is the same class as Block 1. Block 3 is in the same age class and site. Block 4 about 80 years, 50-60% CAPs. Block 5 about 90-95 years, 55-65% CAPs.
- Density treatments as percent of A-level stocking (printed p. 10, PDF p. 12; Appendix C):
  - Block 1: 30, 40, 50, 60, 70, 80 and 100 (C1, PDF p. 37).
  - Block 3 residual: A-level, 60 or 70 (C3, PDF p. 39).
  - Block 4: 45, 60, 75 and 100, with four plots (C3).
  - Block 5: control at 100 and two thinned plots at 60 residual (C3).
- Control: every block has at least one A-level (100%) plot (printed p. 4).
- Structure treatments (Appendix B and C): thinning 1 (precommercial), 2 (combined), 3 (commercial) and thinning-harvest (CAP removal). Block 3 tests cuts from below, from above and from the middle (printed C2, PDF p. 38). Block 1 uses type 2 only; Block 2 is basically the same as Block 1.
- Plot counts (Table C1, printed C4, PDF p. 40): Blocks I (11 plots) and II (10 located); Block III (11); Block IV (4); Block V (3). Located blocks are listed as five; the plan targets 6 to 12 blocks (printed C1).
- Measurement schedule (printed pp. 19-20, PDF pp. 21-22): Blocks 1-3 are measured yearly for the first five years, then every 5 years. Other blocks are measured at 2 and 5 years, then every 5 years. Remeasures are in the dormant season.
- Dated schedule (Appendix D, printed D1, PDF p. 42):
  - Blocks 1-3 established and measured: "done" (by Oct 1979).
  - Survey Blocks 4-5: Spring 1979. Inventory Blocks 4-5: Spring 1979.
  - Mark Blocks 4-5: Summer 1979. Sale Blocks 4-5 (ANF): Winter 1979.
  - Tree measures Blocks 4-5 and 2-3: Spring 1980. Establishment report: Spring 1980.
  - Locate additional blocks: Summer 1980.
  - Remeasure Block 1: Fall 1982. Block 2: Fall 1984. Blocks 3-5: Fall 1985.
  - Progress report: Winter 1985.
- Thinning dates: the plan gives no actual thinning dates. The only thinning dates are the Appendix D marking and sale windows for Blocks 4-5 (1979).
- Initial basal area and stocking of the installed stands: not stated. Only design target stocking is given.

## Use in this project
- Confirms the sampled area per plot: 0.6 acre measured, inside a 2.0 acre plot. This is the assumption behind `kane-plot-metrics-derived` (basal area and trees per acre). A per-acre value should be scaled by 0.6, not 2.0.
- Gives the design stocking levels (30-100% of A-level) and block ages (50, about 80, 90-95). Use these as design targets. Do not use them as measured initial values.
- Gives the 1979-1985 schedule for remeasurement. Use it to check year labels in the Kane growth data.

## Caveats
- The text layer is OCR of scanned typescript. Values were checked against page images where marked. Corrected OCR errors include "2,0 acres" (read as 2.0) and "Fall 8Lf" (read as Fall 84).
- Status is partially-read: all pages were read from the text layer, and key pages were checked as images (PDF pp. 2, 6, 19-22, 37-42). Other pages were not checked visually.
- This is a plan, not a results report. Block descriptions are design intent. The 2015 plan describes three installed blocks (Block 1 = 11, Block 2 = 10, Block 3 = 11 plots), which matches Table C1 for Blocks I-III but not for Blocks IV-V. Check the installed design against the 2015 plan.
- The text says "remeasured yearly for five years" but Appendix D lists Block 1 remeasure in Fall 1982. These describe different things (yearly tree measures vs. remeasure milestones) and are not reconciled in the plan.
- The plan does not define A-level stocking numerically; it refers to the Roach (1977) Allegheny stocking guide.

## Related
- [Study plan 2015](./docs-research-sources-rds-2016-0002-supplements-kaneef-s76-study-plan-2015-pdf.md)
- [Decision memo 1990](./docs-research-sources-rds-2016-0002-supplements-kaneef-s76-decision-memo-1990-pdf.md)
- [Work history](./docs-research-sources-rds-2016-0002-supplements-kaneef-s76-work-history-pdf.md)
- `kane-plot-metrics-derived` (see `docs/kb/README.md`)
