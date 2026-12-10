---
title: KaneEF S76 Work History
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-work-history-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Work_History.pdf
group: dump-supplement
kind: history
status: read
tags: [kane, thinning, inventory, herbicide, sugar-maple, rds-2016-0002, work-history]
data_refs: [kane-plot-metrics-derived]
summary: Kane S76 work history, one page: diameter inventory years, winter thinning years, per-plot % RD treatments, maple decline and herbicide years for Blocks 1-3.
---
# KaneEF S76 Work History

## What it is
A one-page activity schedule for the Kane Experimental Forest S76 thinning study, Blocks 1, 2 and 3. It lists diameter inventory years, thinning years, per-stand treatment levels (% RD), and other work (sugar maple decline inventory, herbicide treatments).

## Key facts
- Inventory years, Block 1 (p.1, table 1): 1972, 1974, 1976, 1977, 1982, 1987, 1988, 1992, 1998, 2003, 2010, 2012 (12 years).
- Inventory years, Block 2 (p.1, table 1): 1974, 1975, 1976, 1977, 1979, 1982, 1984, 1989, 1990, 1995, 2000, 2006, 2010, 2012 (14 years).
- Inventory years, Block 3 (p.1, table 1): 1975, 1976, 1977, 1979, 1980, 1982, 1985, 1989, 1990, 1995, 2000, 2006, 2010, 2012 (14 years).
- Thinnings (p.1, table 2): Block 1 winter 1972-1973, 1988-1989, 2011-2012. Block 2 winter 1974-1975, 1990-1991, 2011-2012. Block 3 winter 1975-1976, 1990-1991, 2011-2012.
- Block 1 treatments (p.1, % RD by plot/stand): 1/27=40, 2/28=70, 3/29=80, 4/30=100, 5/31=60, 6/32=50, 7/33=60, 8/34=70, 9/35=100, 10/36=30, 11/37=50.
- Block 2 treatments: 1/38=70, 2/39=100, 3/40=40, 4/41=60, 5/42=50, 6/43=60, 7/44=80, 8/45=50, 9/46=40, 10/47=100.
- Block 3 treatments (with structure label): 1/48=70 BELOW, 2/49=100 CONTROL, 3/50=70 ABOVE, 4/51=60 BELOW, 5/52=70 MIDDLE, 6/53=60 ABOVE, 7/54=60 MIDDLE, 8/55=60 BELOW, 9/56=60 ABOVE, 10/57=100 CONTROL, 11/58=70 MIDDLE.
- Footnote (p.1): all non-control stands were treated in the first and second thinning. Stands 36, 40, 42, 45, 46 were not treated in the third thinning. Starred plots: Block 1 plot 10; Block 2 plots 3, 5, 8, 9.
- Sugar maple decline inventory (p.1, other work table): Block 1 none taken; Block 2 1986; Block 3 1986.
- Herbicide treatments (p.1, other work table): Block 1 plots 7 and 11 only, 1985, with spot retreatment 1986. Blocks 2 and 3: no plots treated.

## Use in this project
- Gives the calendar for matching `kane-plot-metrics-derived` basal area and trees-per-acre values to thinning events (before or after the 1988-1991 and 2011-2012 thinnings).
- Gives the stand-to-plot mapping and the % RD target for each stand, which the Kane plot data needs in order to be read as treatment groups.
- Block 3 is the only block with a structure label (BELOW, MIDDLE, ABOVE, CONTROL), so it is the source for canopy-position groupings.

## Caveats
- Values are transcribed from a rendered table; the PDF has no separate text layer for the tables, so each value was read from the page image. Spot-check against the PDF before relying on any single cell.
- "% RD" is the label used on the page; the page does not define the reference density.
- Block 1 has two blank cells at the end of its inventory row, which were not counted.
- The page does not say whether thinning years are the winter start or the winter end year, so treat "Winter 1972-1973" as the winter spanning those two years.
- The page gives no data on what was removed in each thinning.

## Related
- [kane-plot-metrics-derived](../../research/sources/kane_plot_metrics_derived.csv) (derived basal area and trees per acre by plot and year)
- Sibling supplements in this folder: Maple Decline Report 1987, Herbicides Record 1985-1987, Decision Memo 1990 and 2011, Study Plan 1979 and 2015.
- Block data files: `docs-research-sources-rds-2016-0002-data-kaneef-s76-block1-diameter-data-csv`, `...-block2-...`, `...-block3-...`.
