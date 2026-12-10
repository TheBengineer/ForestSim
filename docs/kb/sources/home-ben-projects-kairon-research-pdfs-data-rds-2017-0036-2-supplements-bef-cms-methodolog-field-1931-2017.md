---
title: BEF CMS Field Methods 1931-2017
slug: home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog-field-1931-2017
source_path: /home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Methodology_Field_1931-2017.pdf
group: dump-supplement
kind: methods
status: read
tags: [supplement, field-protocol, plot-size, dbh-classes, tally-rules, bef, inventory-methods, dump-supplement]
data_refs: [bartlett-compartment-stand-metrics, stand-observations]
summary: BEF field protocols 1931-2017: 0.25-ac square plots (104.4 ft), 2017 expansion 58.9-ft radius circles, 1.5-in tally minimum, 1-in DBH classes, reconciliation rules. Some inconsistencies.
---

# BEF CMS Field Methods 1931-2017

## What it is

A 13-page field protocol for the Bartlett Experimental Forest compartment study, prepared by Ethan Belair (last updated April 2022). It has three parts: the 1931-2003 inventory protocol (pp. 1-3), the 2015-17 UNH protocol with plot re-establishment (pp. 4-8), and the 2017 expansion-compartment protocol with circular plots (pp. 9-13). It describes methods only. It gives no measured stand values.

Supplement file: `/home/ben/projects/Kairon/research/PDFs/data/RDS-2017-0036-2/Supplements/BEF_CMS_Methodology_Field_1931-2017.pdf`. All 13 pages were read. Numbers were checked against the rendered pages and the PDF text layer.

## Key facts

Plot design, 1931-2003 (p. 1)
- Network of "nearly 500" permanent fixed-area plots, "0.25 acre or approximately 0.1 hectare" (p. 1).
- Majority of plots are 0.25 acre squares, 104.4 ft a side. Several are 0.1 acre squares, "66.6 feet on a side" (p. 1). See Caveats: 66.6 ft does not match 0.1 acre.
- Grid spacing is given as "5 chain (333 feet or 100 meters) by 10 chain (666 feet or 200 meters)" (p. 1). Page 6 gives 330 ft (5 chains) for corner spacing. See Caveats.
- Full inventories (>400 plots): 1931-32, 1939-1940, 1991-92, 2001-2003. Partial inventories: 1946, 1950-1958, 1960 (p. 1).
- 1931 bearing method: staff compass, "true north, set at 16 W declination"; pacing; taping (p. 1). Figure 2 on p. 2 says "Declination is 15 W". See Caveats.
- All cruise plots were GPS-located in 1998 with a Trimble Pro XRS 12-channel receiver, differentially corrected (p. 1).
- Corners are 1 m white painted cedar stakes (p. 1).

Tally rules, 1931-2003 (pp. 2-3)
- "All stems >= 1.5 inches (3.8cm) at DBH were tallied in each inventory." Stems count if more than half their base is inside the plot (p. 2).
- Stems are counted by species in 1-inch DBH classes. The class midpoint defines the class, e.g. the 2-inch class is 1.5 to 2.4 in, and the 3-inch class is 2.5 to 3.4 in (p. 2).
- Individual stems are not followed between inventories (p. 2).
- 1991-2 extension: recently harvested stumps were recorded with a "C" in place of the dot tally, with species and diameter estimated (p. 2).
- 2001-03 height subsample: "random tree list" of 40 prototypes. Size classes: sapling 1.5-4.9 in, pole 5.0-8.9 in, small sawtimber 9.0-14.9 in, large sawtimber 15.0 in and up (p. 2).

Reconciliation rules, 1991-92 to 2001-03 (p. 3)
- Most species: a stem may grow through at most 2 size classes (e.g. 5 in to 7 in, not 8 in). White pine: at most 3 classes (p. 3).
- A stem >5 in in 1991-92 cannot disappear in 2001-03 without a mortality or error explanation (p. 3).
- A stem >5 in cannot appear in 2001-03 without verification (p. 3).
- Verification used a Shell/Perl program, TreeTAP (p. 3).
- The text also says the 2000-2003 data were field reconciled "to assure all stems with a DBH > 4.5 had been accounted for" (p. 3). This uses 4.5 in, while the rules use 5 in.

2015-17 protocol (pp. 4-8)
- Done by UNH staff. Re-visits plots that were dropped from the 1991-2 and 2001-03 inventories (p. 4).
- Corner plots: 20 BAF prism. Select "in" trees ">= 4.5" and inside the boundary. Record species (USFS code), DBH to 0.1 in, total height to 0.1 ft, magnetic bearing to the nearest degree, and distance to pith to 0.1 ft (p. 5).
- Seedlings: woody vegetation from 60 cm tall to just below breast height, by species (p. 6).
- Saplings by diameter class: Class 0 is 0-0.5 in, Class 1 is 0.5-1.5 in (p. 6).
- Overstory tally: DBH "> 4.5" with more than half the base inside the plot. Classes use midpoints: DBH 5 is >= 4.5 and < 5.5 in, and class 18 is 17.5 to 18.4 in (p. 6).
- Growth rule: 2 size classes between periods, e.g. 5 in to 7 in (p. 7).
- Verification rules: trees >5 in in 2001-03 cannot disappear in 2015-16. Trees "> 7" cannot simply appear in 2015-16 and must be verified (p. 7). The appearance threshold is 7 in here, versus 5 in in 2001-03.
- Gear: chaining pin with a 7.45 ft rope (p. 4).
- Re-establishment: corners are 104.4 ft apart. Primary corner is 330 ft (5 chains) from the old primary corner (p. 8). Corner markers are magnets 6 in below ground, white end up (p. 5). Non-primary corners get PVC stakes, pink flagging, and 2 "x" scribes (p. 8).
- Height trees: DBH:distance ratio is checked against BAF 20 (p. 7).

2017 expansion compartment plots (pp. 9-13)
- Plot shape is a fixed-area circle with radius 58.9 ft, set with the DME angle function (p. 10). Original-compartment plots are still squares (p. 10).
- Trees are in if their pith is within 58.9 ft of plot centre (p. 10).
- Height trees: scan from plot centre with a 20 BAF prism, select "in" trees >= 4.5 in DBH. This implies all trees >30.3 in DBH within the plot are sampled as height trees (p. 10).
- Microplots: 20 ft from plot centre on N, E, S and W azimuths (p. 11).
- Sapling classes: Class 0 is 0-0.5 in, up to Class 4 at 3.5-4.5 in (p. 11).
- Chaining pin rope: 3.72 ft for the expansion protocol (p. 9). This differs from 7.45 ft in the 2015-17 corner protocol (p. 4).
- Overstory tally: DBH > 4.5 in with estimated pith location within 58.9 ft of plot centre (p. 12).
- Photos: 12 horizontal photos at 30-degree steps from 0 to 330 degrees, plus a vertical photo at each microplot (p. 11).
- Plot centre is recorded with a Trimble GeoExplorer, logging 80 points (p. 13).

## Use in this project

- Plot-size reference: the 0.25 acre (104.4 ft) square applies to the original grid. The 2017 expansion plots use a 58.9 ft radius circle, which has about the same area: pi x 58.9^2 = 10,898 sq ft, or 0.250 acre. Check which design a given plot came from before comparing plot-level counts or basal area across years.
- Minimum DBH and class definitions: DBH classes are 1-inch midpoint classes. The minimum tallied DBH is 1.5 in in the 1991-92 and 2001-03 protocols. This document does not state the minimum for 1931-40, 1946-60 or 1991-2 in separate detail.
- Tally rules: half-base-inside rule for trees. Dots for live trees and "x" for dead trees. "C" for harvested stumps in 1991-92. Pith-distance rule for expansion plots.
- Comparison across years: the growth-through rule (2 classes, 3 for white pine) and the appearance rules (5 in or 7 in) constrain what a stand comparison should accept as a real change.
- Related data: `bartlett-compartment-stand-metrics` and `stand-observations`. Verify plot-design and threshold columns against this document before use.

## Caveats

- Internal conflict on the 0.1 acre plot. The document gives 66.6 ft per side. A square of 0.1 acre (4,356 sq ft) is 66.0 ft per side. 66.6 ft gives about 0.102 acre.
- Internal conflict on grid spacing. The text gives 5 chains as 333 ft and 10 chains as 666 ft. Five chains is 330 ft and ten chains is 660 ft, as stated on pp. 8 and 10 ("330'", "660'").
- Internal conflict on declination. The text says 16 degrees W (p. 1). Figure 2 says 15 degrees W (p. 2).
- The minimum-DBH threshold changes within the document: 1.5 in for tally, 4.5 in for overstory and reconciliation, 5 in and 7 in for appearance rules. Use the rule that matches each inventory year.
- The text says "2000-2003 inventory" on p. 3. Elsewhere it is 2001-03. Treat as a typo.
- The 1931 methods are described only in general terms. No plot-level sampling details are given for 1931-40, 1946-60, or the 1991-92 inventory beyond the harvested-stump rule.
- The 30.3 in threshold for trees sampled as height trees (p. 10), and the 58.9 ft radius (p. 10), are stated values. They were not re-derived from the BAF 20 geometry.
- Rope lengths differ: 7.45 ft (corner plots) and 3.72 ft (expansion). The protocol does not give the microplot area in square feet.
- The document is dated April 2022. It does not say whether the 2001-03 and 2015-16 values were later revised.

## Related

- Supplement catalogue (separate file, not this document): `home-ben-projects-kairon-research-pdfs-data-rds-2017-0036-2-supplements-bef-cms-methodolog.md` describes `BEF_CMS_Methodology_Monumentation.pdf`. It was not read and was left in place.
- Other supplements in the same folder, catalogued in `sources/` by file name.
- Data: `docs/research/bartlett-compartment-stand-metrics.csv`, `docs/research/stand-observations.csv`.
