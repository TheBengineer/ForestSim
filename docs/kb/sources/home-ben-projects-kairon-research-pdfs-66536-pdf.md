---
title: Eight decades of compositional change in a managed northern hardwood landscape (Ducey et al. 2023)
slug: home-ben-projects-kairon-research-pdfs-66536-pdf
source_path: /home/ben/projects/Kairon/research/PDFs/66536.pdf
group: dump-pdf
kind: paper
status: read
tags: [northern-hardwoods, bartlett-experimental-forest, new-hampshire, species-composition, basal-area, eastern-hemlock, permanent-plots, succession, silviculture]
data_refs: [docs/kb/data/extracted-records.csv, docs/research/bartlett-compartment-stand-metrics.csv]
summary: Ducey et al. 2023: percent basal area by species and size class, 1931-2017, on 422 permanent plots at Bartlett Experimental Forest, NH, split by management.
---

# Eight decades of compositional change in a managed northern hardwood landscape (Ducey et al. 2023)

## What it is

Ducey, M.J., Fraser, O.L., Yamasaki, M., Belair, E.P., and Leak, W.B. 2023. *Forest Ecosystems* 10: 100121 (13 pp.), doi:10.1016/j.fecs.2023.100121, published by KeAi/Elsevier, open access. The paper reports change in species proportion of basal area and size-class structure across five inventories (1931-32 to 2015-17) on 422 remeasured permanent plots on the Bartlett Experimental Forest in the White Mountains of New Hampshire. It splits plots by managed vs unmanaged status, elevation class, and land type, and updates the 1996 and 2010 analyses by Leak and Smith and Leak and Yamasaki.

## Key facts

- Plot network: 444 plots laid out 1931-32 on a grid of about 100 m x 200 m; 422 remeasured in all five inventory years (1931-32, 1939, 1991-92, 2002-03, 2015-17). Source: Sec. 2.2, p. 3; Table 2 caption, p. 4.
- Plot size: nearly all 0.10 ha (0.25 ac); six plots are 0.04 ha (0.10 ac). Source: Sec. 2.2, p. 3.
- Plot counts by management and land type (Table 2, p. 4): managed 188 deciduous + 95 coniferous; unmanaged 64 deciduous + 75 coniferous. Totals printed as 422.
- Plot counts by elevation class (Table 2, p. 4): I 200-350 m = 220; II 350-500 m = 117; III 500-650 m = 65; IV 650-820 m = 20.
- Managed plot total 283 and unmanaged total 139 (derived by summing Table 2 cells).
- Study area: 1,042 ha forested plus 10 ha roads (1,052 ha) at plot establishment; elevation 200-820 m. Source: Sec. 2.1, p. 2.
- Treatment areas (Table 1, p. 3): selection/partial cutting 364 ha (35%, 1951-2015); group selection 98 ha (9%, 1937-2015); clearcut/large patches/strips 60 ha (6%, 1934-2015); shelterwood 56 ha (5%, 1984-2015); unmanaged or uncommitted 219 ha (20%, 1890-2015); reserved 246 ha (24%, 1890-2015).
- Tree tally used for all inventories: trees at or above 12.54 cm DBH (4.94 in). Earlier inventories tallied stems from 3.81 cm (1.5 in). Source: Sec. 2.2, p. 3.
- Size classes (Sec. 2.6, p. 4): pole 12.7-26.7 cm DBH; sawtimber 26.8-44.4 cm; large sawtimber 44.5 cm and larger.
- Printed (Sec. 3, p. 6): paper birch, aspen, and yellow birch together fell from 25.7% to 10.4% of basal area on managed plots (1931-32 to 2015-17), and from 32.3% to 12.4% on unmanaged plots.
- Printed (Sec. 3, p. 6): eastern hemlock rose from 7.9% to 25.1% of basal area on managed plots and from 9.7% to 29.1% on unmanaged plots.
- Derived from the two hemlock figures above: hemlock gain of about +17.2 percentage points (managed) and +19.4 points (unmanaged).
- Table 3, p. 5 (managed, percent BA by size class, 1931 -> 2017): eastern hemlock pole 3.41 -> 8.35; sawtimber 3.78 -> 9.94; large 0.75 -> 6.86. Beech pole 10.58 -> 9.11; sawtimber 15.07 -> 12.63; large 7.12 -> 5.78.
- Table 4, p. 5 (unmanaged, percent BA by size class, 1931 -> 2017): eastern hemlock pole 4.45 -> 7.83; sawtimber 4.74 -> 11.53; large 0.46 -> 9.77.
- Table 5, p. 7 (managed, elevation class I, 200-350 m): eastern hemlock 1931 -> 2017 was 8.5 -> 20.9% of BA on deciduous land types and 13.9 -> 34.8% on coniferous land types.

## Use in this project

Provides a long, plot-based record of species basal-area shares by size class for northern hardwoods with a clear management contrast (managed vs unmanaged), useful for checking composition-by-age trends and the response of hemlock, beech, and birches in the simulator's northern hardwood setting. The printed percentages are the hard data; the derived plot counts and point changes are our arithmetic.

## Caveats

- Values in Tables 3-6 are percent of plot basal area by species and size class. They are not basal area per acre, trees per acre, or stand age. The "All" column in Tables 3 and 4 holds only significance flags (*), not totals. The hemlock rows of Tables 3 and 4 are per-size-class values; no all-size total is printed for them.
- Stand ages are not measured. The text gives only qualitative ages: most low-elevation stands are "less than 130 years old," and some residual trees exceed 200 years (Sec. 2.1, p. 3).
- Land type is an assumed late-successional classification from a 1982 habitat map. Of 51 plots near map boundaries, 28 were reassigned by photo interpretation, and 14 unmanaged plots were reassigned to managed (Sec. 2.4-2.5, pp. 3-4).
- Elevation class IV is labelled 650-820 m in Table 2 but 650-800 m in the Table 6 header. Elevation classes were collapsed from a 1-m LiDAR DEM (Sec. 2.3, p. 3).
- Statistical results (zero-inflated beta GLMMs, p < 0.05 flags) are model outputs and are not reproduced here as numbers.
- Values were read from the PDF text layer (pdftotext -layout), not checked against page images. Wide Tables 5 and 6 could have column-alignment errors. Hemlock values were spot-checked against the text.
- Summed plot counts and percentage-point changes are derived by us, not printed in the paper.
- Data are archived by USFS RDS-2017-0036-2 (doi:10.2737/RDS-2017-0036-2). This note did not access that archive.

## Related

- Hard data from this paper's extraction: `docs/kb/data/extracted-records.csv` (66536.pdf rows with verdicts).
- Related Bartlett compartment metrics derived from the same RDS-2017-0036 inventory: `docs/research/bartlett-compartment-stand-metrics.csv`.
