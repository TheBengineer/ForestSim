---
title: Compartment Experiments Field Manual (Bartlett, May 1954)
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog-fieldmanual-1954
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Methodology_FieldManual_1954.pdf
group: dump-supplement
kind: field-manual
status: partially-read
tags: [bartlett, compartment-experiment, field-manual, cruise-plots, dbh-classes, tally-method, sawtimber, dump-supplement]
data_refs: [bartlett-compartment-stand-metrics, stand-observations]
summary: 1954 Bartlett compartment-experiment field manual: quarter-acre cruise plots, 2-inch dbh classes, 5.0-inch inventory and saw-timber minimums, 33% CV sample sizing.
---
# Compartment Experiments Field Manual (Bartlett, May 1954)

## What it is
Forest Service field manual (Northeastern Forest Experiment Station, Bartlett Experimental Forest, White Pine-Hardwood Research Center), dated May 1954, 23 PDF pages. It gives field procedure for the Bartlett compartment experiments: cruise layout, inventories, dbh classes, marking, quality sampling, and volume-table sampling. Source file: `/home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Methodology_FieldManual_1954.pdf`.

Page references below are printed page numbers. PDF page = printed page + 2.

## Key facts
- Working plan approved by Director Marquis July 17, 1951; revised record-keeping instructions mimeographed March 1954 (printed p. 1).
- Forest has 48 compartments, 27 in the compartment studies, totalling 1,324 of 2,600 acres (printed p. 2).
- Cruise lines are 10 chains apart, painted yellow. North-south lines are numbered, east-west lines lettered (printed p. 2).
- Cruise plots are one-quarter-acre squares located at 5-chain intervals along cruise lines. Plots are numbered by line, then by the line they intersect (printed p. 2).
- Each plot side is 158 links, boundaries run in cardinal directions (printed p. 3).
- Dbh is measured at 4.5 ft above the highest ground level. Trees forking below dbh count as two trees, measured at 3.5 ft (printed p. 5).
- Dbh classes are 2-inch, to a 6-inch minimum. The 6-inch class is 5.00 to 6.99 in. Border trees go to the lower class (printed p. 4).
- Footnote, p. 4: with 1-inch classes the 5-inch class is 4.50 to 5.50. With 0.1-inch classes the 5.0 class is 4.95 to 5.05.
- Measurement minimum is stated as "1.6 inches and larger, by 1-inch classes" (printed p. 4). Conflicts with the 5.0-inch figure on printed p. 6 (see Caveats).
- Initial inventory covers all live trees within measurement limits, tallied by species and dbh class. Dead trees 5.0 in and larger are blazed with three notches (printed p. 6).
- Saw-timber: hardwood 11.0 in dbh and larger, softwood 9.0 in and larger (printed p. 9).
- Quality is on 16-foot butt logs. Each log takes the highest-value product that can be cut from half or more of its volume. Best 8, 10, or 12 ft graded depending on specs (printed p. 9).
- Quality sample size: assumed CV 33%, allowable error 5 (% per average-tree product value, symbol smudged), about 25 samples per species-diameter class (printed p. 9).
- Marked trees get red-paint spots on two sides of the butt and the stump. Girdled trees get an X on both sides (printed p. 7).
- Logging waste: minimum merchantable length is two feet (printed p. 7).
- Species recognized (printed p. 5): beech, yellow birch, sugar maple, red maple, paper birch, white ash, red spruce, hemlock. Balsam fir and aspen when present. Black ash is tallied with white ash. Other: basswood, elm, ironwood, pin cherry, red oak, striped maple.
- Volume tables: cubic-foot tables for old-growth compartments, aim of 25 samples per diameter class in each of eight species. Built per Bickford memo of April 24, 1951 (printed p. 15).
- Derived, not stated in source: 10-chain line spacing times 5-chain plot spacing is 50 square chains, so each plot represents 5 acres (0.25 acre sampled, about 5%). Average study compartment is about 49 acres (1,324 / 27).

## Use in this project
- Plot geometry for Bartlett compartment data: quarter-acre plots, 158-link side (about 104 ft). Use when interpreting `bartlett-compartment-stand-metrics` plot records.
- Dbh bin convention for tallies: 2-inch classes with a 6-inch minimum, so the 5.00 to 6.99 in bin maps to the 6-inch class. Check any tally against this before using it.
- Merchantability thresholds (hardwood 11.0 in, softwood 9.0 in) for saw-timber filters.
- Species names and grouping in `stand-observations`; the 1954 list is short and uses common names.

## Caveats
- The PDF is a scan with heavy OCR noise. Numbers were checked against rendered page images for printed pp. 1-7, 9 and 15. Printed p. 8 and pp. 10-14 and 16-20 were read from OCR only.
- Minimum tally diameter conflict: printed p. 4 says 1.6 inches; printed p. 6 says 5.0 inches for measuring "every tree in the stand". The 1.6 value is legible in the image. Treat the minimum as unresolved.
- The 33% CV and allowable error are from the image; the error symbol is smudged.
- No tree volume, taper, or yield equations are printed. Volume tables themselves are not in the manual.
- Procedures are described as changing since 1950. Treat as a 1950s protocol, not current Bartlett practice.
- The 5-acre-per-plot and per-compartment figures are my arithmetic, not stated in the source.

## Related
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-codes-spec` (species codes, same supplement set)
- `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog` (existing catalogue note; it describes `BEF_CMS_Methodology_Monumentation.pdf`, not this file)
- `BEF_CMS_Methodology_Field_1931-2017.pdf`, `BEF_CMS_Plans_WorkingPlan_1951.pdf`, `BEF_CMS_Graphics_PlotLayouts.pdf` (same folder, not read)
