---
title: Literature and web search records (Dec 2026)
slug: literature-search-2026-12
source_path: workflow journals wf_14808344-3c7 (age search) and wf_19da292e-1b3 (thinning and young-stand sweep)
group: literature-search
kind: report
status: read
tags: [literature, search, new-england, young-stands, thinning, sawtimber, verification]
data_refs: [stand-observations, extracted-records, bartlett-compartment-stand-metrics, kane-plot-metrics-derived]
summary: Two search passes for New England stand data by age and thinning response: what was verified, what failed, and where the data are.
---

# Literature and web search records (Dec 2026)

## What it is
Two background searches run by workflow. The first (wf_14808344-3c7) looked for basal area and trees per acre by stand age, from pasture to mature forest, in New England and then the East Coast. The second (wf_19da292e-1b3) looked for thinning and sawtimber response, young-stand regeneration, and downloadable datasets. Each candidate was checked by a separate verifier.

## Key facts
- Pass 1: 71 candidate records. 62 verified, almost all Keeton et al. 2011 Table 1 plots (Maine, New Hampshire, New York) plus Raymer et al. 2013 and Orwig 2009 (Massachusetts).
- Pass 1: no verified measured basal area or trees per acre for New England stands younger than about 60 years.
- Pass 1 failures: Spurr 1956 transitional and old-field stands (no ages printed); Nash et al. 2024 (publisher blocked; only a preprint was readable); NE-360 Allegheny (scanned).
- Pass 2: the Kane (RDS-2016-0002), HF037, HF029 and Bartlett (RDS-2017-0036) datasets were confirmed as open downloads with tree-level or plot-level basal area.
- Pass 2: the Hannah 1991 seedling figure (68,000 per acre under 60% canopy) is in the record. The 12,300 per hectare threshold attributed to Gottesman & Keeton 2017 is not, so it was dropped.
- Pass 2: the Bartlett 2003 "141 to 74 ft2/ac" pre/post claim was verified in the PDF (residual 74; controls 141).

## Use in this project
Explains why the observation file has the rows it has, and which leads are still open. The open lead for 0 to 30 year stands is Nash et al. 2024 (EDI data package doi 10.6073/pasta/bd190341e6c15c02815966083f75ffbb, not reached).

## Caveats
- Search records are not sources. Each row in the observation file cites the paper it came from, and status says whether it was checked.
- A search snippet that gave a number was not treated as verified until the PDF was read.

## Related
- Observation rows: `docs/research/stand-observations.csv` (status column).
- Verified extraction records: `docs/kb/data/extracted-records.csv`.
