---
title: BEF CMS Plans SizeOfOpeningStudyPlan Supplement 2006
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-plans-size-supplement-2006
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Plans_SizeOfOpeningStudyPlan_Supplement_2006.pdf
group: dump-supplement
kind: study-plan-supplement
status: partially-read
tags: [bartlett, size-of-opening, harvest-plan, hemlock, aspen, shelterwood, strip-cut, single-tree-selection, bef-cms, supplement]
data_refs: [bartlett-compartment-stand-metrics]
summary: 2006 corrected informal supplement to the 1997 Bartlett size-of-opening plan: harvest acreages, cord estimates, residual basal areas for C23, C27, Exp C2, E7, C44.
---
# BEF CMS Plans SizeOfOpeningStudyPlan Supplement 2006

## What it is
A 10-page PDF: "Softwood/Aspen Regeneration Studies on the Bartlett Experimental Forest (corrected version)", dated 11/15/06 (p. 1). It is an informal supplement to the Study Plan: Size-of-Opening Studies on the Bartlett Experimental Forest, dated 6/9/97, authored WL, MY. The approval line on p. 1 is blank. Pages 1-6 are text, p. 7 is the 1970 Bartlett compartment map, p. 8 is the Expansion Area map (Figure 2), and pp. 9-10 are subcompartment maps for C23 and C27.

## Key facts
- Date: study plan 6/9/97; supplement 11/15/06 (p. 1).
- Prior harvests: C23 and C27 first harvested in the 1950s; second harvest 1985 (p. 2). Post-cut tallies 1985, prism cruise 1992 (p. 4-5).
- Compartment areas (text): C23 = 42 ac; C27 = 64 ac (p. 2). Expansion C2 = 221 ac; E7 = 87 ac (p. 2). C44 patch area is part of an 180 ac block of C11, 18, 44, 45 (p. 4).
- C23 map (p. 9): Sub-Comp 1 = 21.0 ac (remove conifers); Sub-Comp 2 = 20.8 ac (remove hardwoods); total 41.8 ac.
- C27 map (p. 10): Sub-Comp 1 = 26.5 ac (remove conifers); Sub-Comp 2 = 24.8 ac (remove hardwoods); Sub-Comp 3 = 13.0 ac (remove hardwoods); scale note 64.3 ac.
- Single-tree/small-group selection: residual BA 70 ft2/ac in hardwoods to 120 ft2/ac in softwood/mixedwood; 30-60 ft2/ac in sawtimber (p. 3). Openings 1/10 to 1 ac (p. 2-3).
- Shelterwood (Exp C2): 40-acre-plus stand (p. 3); stands averaging up to 180 ft2/ac; first cut retains about 120 ft2/ac sawtimber hemlock/spruce; low-density option down to about 30 ft2/ac; about two further removals 5-10 years apart (p. 4).
- Prior shelterwood (1980s, Bartlett): residual BA 80-100 ft2/ac judged too open (p. 3).
- Strip harvest (E7): about 25 ac; harvest strips about 1/2 chain wide, leave strips about 2 chains wide; about four further entries about 20 years apart (p. 4).
- Aspen patches (C44): two or three patches of 2-4 ac, clearcut late fall; patch size up to 5 ac; about 20 ac harvested per 10 years on a 180 ac block, 80-year rotation (p. 4).
- Estimated cut (cords, p. 4): single-tree 750; shelterwood 500; strips 200; aspen 150; total 1600. The components sum to 1600.
- Regeneration checks: about 3 years after harvest, dominant milacre method (p. 5). 12-13 permanent cruise plots per compartment (p. 5).

## Use in this project
Source for harvest-unit acreages, subcompartment areas, and residual basal area targets (single-tree, shelterwood, strip) when calibrating ForestSim's Bartlett management scenarios. Compartment numbers match the `compartment` column in `docs/research/bartlett-compartment-stand-metrics.csv`, which covers C2, C7, C23, C27 and C44. Do not use the cord figures as stand volumes.

## Caveats
- Corrected informal supplement, approval line blank. Treat as planning intent, not a record of what was cut.
- Acreages differ between text and maps (C23: 42 vs 41.8; C27: 64 vs 64.3). The text values are planning round numbers.
- Map labels on pp. 8-10 were only partly legible in the scan; Figure 2 acreages were not transcribed.
- Cord figures are "conservatively estimated" with approximate conversion factors.
- Stocking and BA values are targets from the plan. Post-harvest stand values are not in this file.

## Related
- Source plan cited: Study Plan: Size-of-Opening Studies on the Bartlett Experimental Forest, 6/9/97 (not in this PDF).
- Data: `docs/research/bartlett-compartment-stand-metrics.csv` (compartment, year, BA, TPA).
- Literature cited in the PDF: Brissette 1996; Goerlich et al. 2001; Lancaster 1985; Sendak et al. 2003.
- Sibling supplement notes: `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-plans-work`, `...-bef-expansion-map-`.
