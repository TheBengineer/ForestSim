---
title: KaneEF S76 Maple Decline Report 1987
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-maple-decline-report-1987-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Maple_Decline_Report_1987.pdf
group: dump-supplement
kind: progress-report
status: read
tags: [kane-experimental-forest, sugar-maple, maple-decline, mortality, stem-counts, rds-2016-0002, supplement]
data_refs: [kane-plot-metrics-derived]
summary: 1987 USFS progress report on sugar maple decline and mortality in Kane Study 76 Blocks II (10 plots) and III (11 plots), data from Sept 1986.
---
# KaneEF S76 Maple Decline Report 1987
## What it is
USDA Forest Service progress report 4110-FS-NE-4152-76, dated February 12, 1987, "Blocks II and III, Maple Decline Survey," by James C. Redding, Northeastern Forest Experiment Station, Warren, PA. Approved 3/10/87 by the project leader. Covers Study 76 in the Kane Experimental Forest. Source: `docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Maple_Decline_Report_1987.pdf` (12 pages: cover, 9 text/table pages, literature cited).

## Key facts
- Field data collected September 1986. Block II diameter remeasured 1985; Block III remeasured 1986 (p. 2, "Problem").
- Block II: 10 plots, relative density varied (residual RD 40% to 100%), structure and species held as constant as possible (p. 4, Fig. 1; p. 3).
- Block III: 11 plots, relative density and stand structure both altered; residual RD 0% to 100% (p. 6, Fig. 2; p. 5).
- Study trees were rated 0 (none), 1 (slight), 2 (moderate), 3 (severe, near death) for decline. Sapling class (<4.51 in dbh) is excluded from summaries (p. 2).
- Block II, sugar maple poles and sawtimber, all plots (p. 4, Fig. 1, top row): 549 trees counted; category 0 sums to 462 (derived from the table, not printed); mortality 18 new + 9 old = 27 dead.
- Block II plot 2 (uncut control, RD 100%, std 39): 53 trees, 21 (40%) in categories 1-3; 8 new + 2 old = 10 dead. Text: 8 pole trees died in the 0.6-acre plot since 1985 and 6 more likely (p. 5).
- Block II plot 4 (std 41, RD 60%): 118 trees, 4 dead (3 new, 1 old). Plot 9 (std 46, RD 40%): 59 trees, 5 dead.
- Block III, sugar maple poles and sawtimber, all plots (p. 6, Fig. 2, top row): 813 trees counted; mortality 18 new + 170 old = 188 dead.
- Block III plot 3 (std 50, RD 70%): 106 trees, 62 (58%) in category 3; 45 dead (6 new, 39 old).
- Block III plot 6 (std 53, RD 60%): 82 trees, 54 (66%) in category 3; 46 dead (2 new, 44 old).
- Block III plot 10 (std 57, RD 0%): 103 trees, 16 dead (1 new, 15 old), 12 category 3.
- Block III plot 2 (std 49, RD 100%): 89 trees, 45 dead (2 new, 43 old).
- Text: commercial-size mortality reached 60% in some plots; Block III "expected to reach 50% to 60%" (p. 1, p. 5). Actual mortality above 1/3 of pole and larger sugar maple on some sites (p. 8).
- Recommended reassessment in 1987, then every 2 to 4 years (p. 10).
- Literature cited: Mader et al. 1969 (nitrogen, MA Bull. 582); Houston 1973; Castello et al. 1985; USFS 1964 LS-10 (Skilling); Brandt 1963 (p. 11).

## Use in this project
- Gives an observed mortality baseline by plot for the Kane Block II and III stands, which the simulator's plot data can be checked against. The derived basal-area and trees-per-acre file (`kane-plot-metrics-derived`) shares these plots and the 0.6-acre measurement plot assumption.
- Flags that maple mortality may "severely limit the usefulness of these plots in our growth simulator" (p. 10), so the plot data need a mortality check before use.
- Supplies a decline-rating scale (0-3) if the model ever needs a crown-condition input.
- Relative density values per plot give a stocking gradient for the Kane plots.

## Caveats
- All values in this note were read visually from 110-dpi renders of the page images. The PDF has no text layer. Digits, especially 1, 7, and 8 in the figures, may be misread. Re-check against the source before using any number as a model input.
- Figures 1 and 2 have two rows per plot. The report does not label the second row. The top row matches the text (plot 2 40% decline), so the top row is treated as the sugar maple pole and sawtimber count. The second row is not used here.
- "New" and "Old" mortality are not defined in the report. Text says the dead trees died since the last overstory tally (within 2 years) or from no apparent cause. Known-cause deaths were listed on tally sheets and are excluded.
- Decline counts are subjective visual ratings. The report calls the data "subjective as it is."
- The residual RD for Block III plot 10 (0%) is read from the image and is unusual for a thinned plot. Confirm.
- Block II category 0 total (462) and the Block III totals (813 trees, 188 dead) are sums I computed from the read values, not printed in the report.
- Signature block name on the approval page is partly illegible; not recorded.
- Sapling-class trees are excluded from all summaries, so counts are for trees at or above 4.51 in dbh.

## Related
- `kane-plot-metrics-derived` (derived plot basal area and trees per acre for the same Kane plots).
- Sibling Kane supplement notes in `docs/kb/sources/` (study plan, density equations, decision memos, maps).
- KB notes for the Kane Block 1-3 diameter data and additional-info files (`docs-research-sources-rds-2016-0002-data-kaneef-s76-block*`).
