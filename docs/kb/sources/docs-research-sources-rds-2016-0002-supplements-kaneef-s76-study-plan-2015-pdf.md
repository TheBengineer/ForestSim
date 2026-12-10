---
title: KaneEF S76 Study Plan 2015
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-study-plan-2015-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Study_Plan_2015.pdf
group: dump-supplement
kind: plan
status: read
tags: [kane, allegheny-hardwoods, thinning, third-thinning, plot-design, sampling-area, study-plan, rds-2016-0002]
data_refs: [kane-plot-metrics-derived]
summary: Study 76 Supplement II plan (2015). Plots 0.6 ac measured (six 0.1 ac subplots), ~2.0 ac with buffer; stands from 1922-23 harvest; third thinning near age 90.
---
# KaneEF S76 Study Plan 2015

## What it is
Study 76 Supplement II, "Thinning Study for Allegheny Hardwoods": a study plan and establishment report by Susan L. Stout (Research Forester). It tests whether older stands (about age 90, after two earlier thinnings) respond to a third thinning as younger stands did. Source: `docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Study_Plan_2015.pdf` (13 pages, all read).

## Key facts
- Plot size (p. 2, Sec. 4): plots "generally 2.0 acres" = a 0.6 ac measurement plot inside a 1-chain-wide isolation strip (buffer), "generally 1.4 acres" for the buffer.
- Subplots (p. 3, Sec. 4): each treatment plot has six 0.1 ac measurement subplots in the interior (6 x 0.1 = 0.6 ac). Subplot dimensions are not given.
- Table 2 note (p. 6): 31 "0.6-acre treatment plots"; buffers "most were one chain wide and totaled 1.4 acres".
- Stand origin (p. 2, Sec. 4): each stand came from a nearly complete harvest in 1922-23. Age at the third thinning is "about age 90" (p. 1, Sec. 2). Age is derived, not stated per stand.
- Blocks (p. 3): three blocks, established in the 1970s, in three separate stands on Kane Experimental Forest. Treatment plots per block: Block 1 = 11, Block 2 = 10, Block 3 = 11.
- Treatment levels (Table 1, p. 3): residual relative density 40, 50, 60, 70, 80 plus Control (100). Structural treatments Below, Middle and Above (stands 48-58, Block 3 only) at 60 or 70 residual RD.
- Treatment timing (Sec. 10, p. 9): Block 1 full overstory inventory winter 2010; Blocks 2-3 winter 2011. Commercial sale harvest winter 2011 (Blocks 1-2 and Block 3 thin-from-above). Middle and below thinnings felled in place winter 2011. Post-treatment tally Jan-Feb 2013. Memo to record 3 Mar 2013.
- Measurement schedule (Sec. 6, p. 8): crew of three, about two months every fifth year. Minimum two measurements, at year 5 and year 10. Each full measurement is about $24,000 salary, $1,600 transport, $400 supplies. Data entry about $4,000 per cycle.
- Measurement method (Sec. 5, p. 7): dbh to 0.01 in with a diameter tape. Target accuracy: nearest 0.1 in, 95% of the time. Ingrowth tagging begins at 1.0 in dbh.
- Residual RD check (Table 3, p. 11-12): 2013 values, e.g. stand 27 target 40 measured 37; stand 58 target 70 measured 81; stand 36 (untreated) 77.

## Use in this project
- Confirms the 0.6 ac measured area per plot that `kane-plot-metrics-derived` assumes (six 0.1 ac subplots). Use this file as the citation for that assumption.
- Gives the per-plot treatment and stand mapping (Table 2) for linking Kane stand numbers to treatment levels.
- Gives the treatment history (2011 harvest, 2013 post-treatment tally) and the planned 5- and 10-year remeasurement schedule.

## Caveats
- Table 1 caption says the treatments were done "in 2011". Table 2 column says "Treated in 2012?". Establishment text (Sec. 10) supports 2011.
- Table 1 lists stand 24 under 80 residual RD. Table 2 has no stand 24 and lists stand 44 as 80. Probably a typo for 44.
- Table 2 caption says 31 treatment plots. The rows list 32 plots (Blocks 11 + 10 + 11). The text also says 11, 10, 11 plots.
- Table 3 residual column holds Yes/No flags for stands 40-46, not densities. Stand 36 shows "No (77)".
- Ingrowth tag threshold: plan says brass tag at 3.0 in dbh (Sec. 5). Establishment report says 2.5 in (Sec. 10). Not reconciled.
- Buffer prism plots: text lists three locations but says four plots total. Not clear how many per side.
- Subplot radius and shape are not given. The "0.6 ac" figure is from the text, not from measured plot dimensions.
- Stand age is inferred (1922-23 origin + 2011-12 treatments). Plan says "about 90".
- Stand 36 is a 30% target that was not thinned.

## Related
- `docs/kb/README.md` and `docs/kb/INDEX.md`: entry `kane-plot-metrics-derived` (0.6 ac per plot assumption).
- `docs-research-sources-rds-2016-0002-supplements-kaneef-s76-density-equations-pdf` (same plot-area assumption, not confirmed there).
- `docs-research-sources-rds-2016-0002-supplements-kaneef-s76-decision-memo-2011-pdf` and `...-work-history-pdf` (treatment dates).
- `docs-research-sources-rds-2016-0002-data-kaneef-s76-block1-diameter-data-csv` and blocks 2-3 data files.
