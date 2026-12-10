---
title: KaneEF S76 Density Equations
slug: docs-research-sources-rds-2016-0002-supplements-kaneef-s76-density-equations-pdf
source_path: /home/ben/projects/ForestSim/docs/research/sources/RDS-2016-0002/Supplements/KaneEF_S76_Density_Equations.pdf
group: dump-supplement
kind: equation
status: read
tags: [kane, s76, thinning-study, stand-density, basal-area, equation, supplement, rds-2016-0002]
data_refs: [kane-plot-metrics-derived]
summary: One-page Kane S76 supplement giving stand density (percent) and per-tree area (percent of sq ft) equations by species group. No plot area printed.
---
# KaneEF S76 Density Equations

## What it is
A one-page supplement to RDS-2016-0002 titled "Kane Experimental Forest S76 (Thinning Study) - Stand Density Equations." It gives a linear stand density equation in percent, using tree counts and diameter sums for three species groups, and a per-group equation for tree area per square foot in percent, as a function of diameter.

## Key facts
Definitions: N_i is the number of trees in group i; sum D_i is the sum of diameters of all trees in group i; sum (D_i)^2 is the sum of squared diameters of all trees in group i.

- Stand density (percent) = -0.0027935 * N1 + 0.0058959 * sum D1 + 0.0047289 * sum (D1)^2
  - -0.0271420 * N2 + 0.0242570 * sum D2 + 0.0015225 * sum (D2)^2
  - +0.0033033 * N3 + 0.0204260 * sum D3 + 0.0006776 * sum (D3)^2
- Group 1 tree-area/sq.ft. (percent) = -0.51218 / (D1)^2 + 1.08099 / D1 + 0.86703
- Group 2 tree-area/sq.ft. (percent) = -4.97639 / (D2)^2 + 4.44744 / D2 + 0.27915
- Group 3 tree-area/sq.ft. (percent) = +0.60565 / (D3)^2 + 3.74504 / D3 + 0.12424
- Group 1: sugar maple, American beech, striped maple, and all oaks except Northern red oak.
- Group 2: red maple, Northern red oak, and all sample species not in groups 1 or 3.
- Group 3: black cherry, white ash, and yellow-poplar.

Constants were checked against the rendered page; all 15 coefficients match.

## Use in this project
- `kane-plot-metrics-derived` (basal area and trees per acre by plot and year) states that it assumes 0.6 acres measured per plot. This PDF does not state a plot area, so it neither confirms nor changes that assumption.
- The stand density equation gives a percent value from counts and diameter sums. Its units are not converted to per-acre values here, so it cannot be used to check per-acre figures without the plot area.

## Caveats
- No sampled area per plot is printed. The 0.6-acre figure must come from another source.
- The per-group "tree-area/sq.ft." equations are labelled in percent of a square foot, but the page does not say whether the quantity is basal area or crown area. Treat the label as the only evidence.
- Stand density is given in percent with no stated reference area, so its denominator is unknown.
- Diameter units (inches or cm) are not stated on the page.

## Related
- `docs/kb/README.md` and `docs/kb/INDEX.md` (entry `kane-plot-metrics-derived`, 0.6-acre assumption)
- `docs/research/sources/RDS-2016-0002/Supplements/` (other Kane S76 supplements)
