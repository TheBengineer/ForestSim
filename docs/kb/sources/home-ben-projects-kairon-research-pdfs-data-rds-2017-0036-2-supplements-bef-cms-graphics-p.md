---
title: BEF CMS Graphics PlotLayouts
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-graphics-p
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Graphics_PlotLayouts.pdf
group: dump-supplement
kind: graphic-supplement
status: read
tags: [bartlett, permanent-sample-plot, plot-layout, subplot, tally-limits, diameter-class, expansion-plots, supplement]
data_refs: [bartlett-compartment-stand-metrics]
summary: Five-page 2017 PowerPoint graphic of Bartlett PSP grid cells and plot layouts for 1931-2003, 2015-current and 2017-current expansion plots, with tally limits.
---
# BEF CMS Graphics PlotLayouts

## What it is

A five-page PowerPoint-exported graphic (PDF created 9 Oct 2017, title "Permanent Sample Plot System at the Bartlett Experimental Forest"). It shows the irregular cruise-line grid, the original plot layouts (1931 to 2003 and 2015 to current), and the expansion grid and plot (2017 to current). "Current" means as of 2017. Pages 1 to 5 were read from text and rendered images. Page 1 and page 4 are maps; their only numbers are the grid dimensions.

## Key facts

- Grid cells are 330 ft by 660 ft, which is 5 by 10 chains (p. 1, p. 4). The 330 ft and 660 ft sides are the only grid dimensions stated.
- PSPs sit at the intersections of the primary (east-west) and secondary (north-south) cruise lines. Naming: letters south to north, numbers west to east (p. 1). Expansion lines south of "A" are lettered in reversing alphabetical order with a lowercase "e" prefix; the line immediately south of "A" is "eA" (p. 4).
- Plot layout 1931 to 2003: one 1/4-acre square plot, 104.4 ft by 104.4 ft; "All trees >= 1.5 inches DBH, by 1-inch diameter class" (p. 2). No subplots shown.
- Plot layout 2015 to current: same 104.4 ft square; "All trees >= 4.5 inches DBH, by 1-inch diameter class" (p. 3).
- 2015 milacre regeneration plots: quarter-circles at each plot corner, "within 7.45 feet of plot corner, inside plot boundary" (p. 3). Seedlings "≥ 24 inches tall"; saplings "≥ 4.5 feet tall, ≤ 4.5 inches DBH" (p. 3).
- 2015 corner point sample: "BAF 20 Prism sample of all trees within plot boundaries >= 4.5 inches DBH" (p. 3). Photos: vertical and horizontal (p. 3).
- Expansion plot 2017 to current: round 1/4-acre plot with radius 58.9 ft (p. 5). "All trees >= 4.5 inches DBH, by 1-inch diameter class" (p. 5).
- Expansion centre point: "BAF 20 Prism sample of all trees >= 4.5 inches DBH (including those outside plot)" (p. 5). Panoramic digital photo series (p. 5).
- Expansion satellite plots: four, offset 20 ft from centre (the 20 ft dimension is labelled on the north arm only, p. 5). Each has "All seedlings >= 24 inches tall" and "All saplings >= 4.5 feet tall, <= 4.5 inches DBH" within 3.72 ft of satellite centre. Vertical digital photos (p. 5).
- Derived by us, not stated on the sheets: 104.4 ft square = 10,899 sq ft (quarter acre = 10,890 sq ft). Circle of radius 58.9 ft = 10,899 sq ft (about 0.250 acre). Satellite circle of radius 3.72 ft = 43.5 sq ft (about 1/1000 acre). Four 7.45 ft corner quarter-circles = 174.4 sq ft (about 0.004 acre).
- Tree tally limits: lower bound 1.5 in DBH (1931 to 2003) and 4.5 in DBH (2015 onward and expansion). No upper limit stated. Diameter class width: 1 inch throughout.

## Use in this project

- Sets the tally thresholds for the Bartlett data. Trees 1.5 to 4.5 in are in the 1931 to 2003 plots but not the later ones. Any pre-2003 versus post-2015 comparison needs this threshold change.
- The `ba_all` and `tpa_all` versus `ba_5in` and `tpa_5in` columns in `docs/research/bartlett-compartment-stand-metrics.csv` (untracked file) cannot be checked against this graphic. The graphic gives no 5-inch class. Check the CSV build notes before relying on those labels.
- Plot area and shape (quarter-acre square in the original layout, quarter-acre circle in the expansion) matter if a model compares per-acre values across plot types.

## Caveats

- Graphic only. It gives no protocol text, no measurement rules (for example, height or DBH methods) and no growth or mortality rules.
- The 104.4 ft square is a rounded side. Exact plot area is not stated.
- The 2015 layout label reads "Plot Layout (2015 - current)", so "current" reflects the 2017 file date.
- The satellite offset (20 ft) is labelled on one arm of the diagram. Treat the other three arms as inferred from the drawing.
- Milacre and satellite areas are derived from radii. The sheets do not state them.

## Related

- `docs/research/bartlett-compartment-stand-metrics.csv`: per-compartment BA and TPA by year (1931 onward), which uses this plot system.
- Other supplements in `/home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/`: not checked for overlapping plot values.
