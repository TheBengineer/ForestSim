---
title: New England stand data vs simulator output
slug: docs-research-ne-stand-data-comparison-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-stand-data-comparison.md
group: research-md
kind: report
status: read
tags: [northern-hardwoods, new-england, stand-density, basal-area, simulator-validation, fia, comparison]
data_refs: [docs/research/published-stand-data.csv, docs/research/nrs132-appendix-tables.csv, docs/research/ne-site-index-curves.csv, docs/research/fia-species-dbh-northeast.csv, docs/research/nh-fs615-2020-product-output.csv]
summary: Compares the ForestSim default-stand run with NRS-132, NE-578, Bartlett and eight-state FIA data; simulated basal area and QMD run well above measured values.
---

# New England stand data vs simulator output

## What it is

Internal research memo (undated, project working document) comparing ForestSim's default northern hardwood stand output against published New England sources. The sources are Leak, Yamasaki and Holleran 2014 (USFS GTR NRS-132), Solomon and Leak 1986 (USFS Res. Pap. NE-578), a Bartlett 1993 stand record quoted in NRS-132, and measured USDA Forest Service FIA DataMart plots for eight northeastern states. It states its own status as partial, and it lists the sources searched, the sources used, and the gaps.

## Key facts

- Simulator run `ne-engine 120` (mortality off, light off, placeholder SI 60 ft): year 0 is 157 TPA and 53.4 ft²/ac, not age 0. Year 50 is 195.3 ft²/ac and year 30 is 130.6 ft²/ac. Simulator values, not measured. (Section "Simulator output used for comparison")
- NRS-132 Table 17, p.24 (model, SI 60, from SIMTIM): age 49 gives mean DBH 6.0 in and 1547 ft³; age 157 gives 14.0 in and 3102 ft³. No TPA, BA or height printed.
- NRS-132 p.8, Bartlett 1993 residual stocking after harvests in 1952, 1975 and 1992: total 65 ft²/ac (poletimber 17, small sawtimber 34, large sawtimber 14). Age and TPA not reported. Source cited as unpublished data on file at Durham, NH.
- NRS-132 p.8 and Fig. 2: management guide maximum residual BA about 130 ft²/ac for hardwoods and about 180 ft²/ac for mixed wood. Guidance, not measured.
- NRS-132 Fig. 2A (read by eye, approximate ±20 TPA and ±3 ft²/ac): upper stocking line about 123–125 ft²/ac at 100–160 TPA; point A at about 1,050 TPA and 92 ft²/ac.
- NE-578 Table 7 (model, no thinning, SI 60): residual BA 91 ft²/ac at 30 yr, 102 at 49, 110 at 87, 113 at 114, 119 at 230.
- Simulator BA exceeds NE-578 Table 7 at every listed age, by +40 ft²/ac at 30 yr and +329 at 114 yr (derived by us from the table and simulator interpolation).
- FIA NH, ages 51–70 (n = 377 conditions): median TPA 169, BA 86 ft²/ac, QMD 9.3 in, mean height 53 ft, sawtimber BA 41 ft²/ac. Derived by us as medians of latest-cycle conditions.
- FIA NH, ages 71–100 (n = 779 conditions): median TPA 180, BA 108 ft²/ac, QMD 10.3 in, mean height 56 ft, sawtimber BA 62 ft²/ac. Derived by us.
- FIA eight-state range, ages 51–70: TPA 120–174, BA 66–86, QMD 8.3–10.5 in, height 47–59 ft, sawtimber BA 22–45 ft²/ac. Derived by us; all forest types pooled, unweighted by CONDPROP.
- FIA eight-state range, ages 71–100: TPA 116–180, BA 80–108, QMD 9.1–11.5 in, height 50–64 ft, sawtimber BA 38–70 ft²/ac. Derived by us.
- FIA species shares (eight states pooled, trees 5 in and up, 3.65 million TPA summed; derived by us): live TPA led by red maple 17.4%, sugar maple 8.7%, balsam fir 7.8%, eastern hemlock 6.9%, American beech 5.9%.
- FIA cut share (STATUSCD 3, one remeasurement interval, derived by us): cut TPA as a percent of live TPA is highest for white oak 5.5%, yellow-poplar 4.9%, bigtooth aspen 4.8% and black cherry 4.2%. Lowest are balsam fir 0.4% and paper birch 0.6%.
- Site index curves (NRS-132 Fig. A-1, digitized, derived by us): beech, red maple, white ash and red spruce read at age 50 and 90, with age-50 readings within about 1 ft of their labels. White pine values are uncertain (linear correction, slope 0.87).
- NRS-132 Table A-2 (p.38): basal area 0.545 ft² at 10 in, consistent with 0.005454 × DBH², the constant the engine uses.
- NH FS-615 (2020): total roundwood 76,161 MCF (p.1 text). White pine is about 45,000 MCF, read by eye from an unlabelled bar (derived by us). Ownership: private 76.6%, Forest Service 12.8%, other public 10.6%.
- Maine 2024 stumpage (page-image read, `maine-stumpage-2024.csv`): firewood $27 per cord (664 reports); sawlog red oak $293, sugar maple $251 and white pine $208 per MBF.

## Use in this project

Answers whether the simulator's default stand (basal area, QMD, height, TPA) matches measured New England stands at similar ages. Its main result is that simulated basal area, QMD, height and sawtimber BA sit above every measured FIA state range at ages 60 and 90, while TPA falls inside the measured range. It also gives the species-removal pattern used to judge harvest realism and the site-index curves used for future height work.

## Caveats

- Mixed units: BA in ft²/ac, QMD in inches, height in ft, mixed-state FIA values rounded.
- The simulator's year is treated as stand age. The run starts at 53 ft²/ac, not at age 0, so age comparisons are an assumption.
- Simulator run has mortality off. Its SDI passes its own maximum (about 568 vs 305.9 at year 120, per the note), so late-year values are not a credible trajectory.
- NRS-132 Table 17 and NE-578 are model output (SIMTIM), not measured. Model-to-model differences are not validation against measured stands.
- The Bartlett 1993 value (65 ft²/ac) has no age or TPA, so its comparison is weak.
- FIA values are medians of conditions in age classes, all forest types pooled, not weighted by CONDPROP, and stand age is the field estimate. Height compares trees 5 in and up with the simulator's all-tree mean.
- Figure values from NRS-132 Fig. 2A and FS-615 bar charts were read by eye and are approximate.
- Several cited items were not opened: Leak & Gove 2008, Leak 1996, Hubbard Brook 1974, NE-36 (scanned, no text layer), NE-RP-241 and NE-RP-683 (scanned). Holleran's rules of thumb are an expert statement relayed by the user, not measured data.
- The note refers to a "CSV" without naming it; the published-value CSV is taken to be `docs/research/published-stand-data.csv`. The Maine stumpage CSV is not in the hard-data list.

## Related

No links included: none of the related notes' slugs was verified.
