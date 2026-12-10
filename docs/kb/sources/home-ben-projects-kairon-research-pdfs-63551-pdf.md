---
title: Draper et al. 2021 - Six decades of partial cutting at Argonne EF
slug: home-ben-projects-kairon-research-pdfs-63551-pdf
source_path: /home/ben/projects/Kairon/research/PDFs/63551.pdf
group: dump-pdf
kind: paper
status: read
tags: [sugar maple, northern hardwoods, partial cutting, single-tree selection, Argonne Wisconsin, managed forest value, tree grade, long-term study]
data_refs: [argonne_draper2021_pre_1951, argonne_draper2021_sts14_1951, argonne_draper2021_sts17_1951, argonne_draper2021_sts21_1951]
summary: Draper, Kern and Froese 2021 - 65-year Argonne Experimental Forest cutting methods study comparing growth, mortality, grade and managed forest value across partial cutting treatments.
---

# Draper et al. 2021 - Six decades of partial cutting at Argonne EF

## What it is

Draper, M.C., Kern, C.C., and Froese, R.E. 2021. "Growth, yield, and financial return through six decades of various management approaches in a second-growth northern hardwood forest." *Forest Ecology and Management* 499: 119633, Elsevier. DOI 10.1016/j.foreco.2021.119633. The paper reports the 65-year Cutting Methods Study at the Argonne Experimental Forest, Forest County, Wisconsin. It compares three single-tree selection residual levels, an 18 cm diameter-limit cut, crop tree release, and a control on growth, ingrowth, mortality, removals, stand grade and financial return (managed forest value).

## Key facts

- Pre-treatment stand (1951): basal area just over 21 m2/ha in trees over 11.4 cm dbh; sugar maple 57%, basswood 10%, hemlock 9%, yellow birch 8%, white ash 6%. Stand primarily 45 years old (forest-wide, Sect. 2.1, p. 3). The 91.5 ft2/ac value is derived (21 x 4.356), a floor since the paper prints "just over 21".
- Site index 19-21 m at base age 50 (Sect. 2.1, p. 3).
- Design: randomized complete block, three 16.2-ha blocks, treatments randomly assigned to 1.01 ha units; nine treatments in the design, six analysed (Sect. 2.2, p. 4).
- Selection residual targets: STS14 14 m2/ha, STS17 17 m2/ha, STS21 21 m2/ha (Sect. 2.2, p. 5). Derived in ft2/ac: 61.0, 74.1, 91.5.
- Selection entries on a 10-year cycle in winters 1952, 1962, 1972, 1982, 1992, 2002, 2012 (Sect. 2.2, p. 5).
- DL18: cut only in 1952 and 1992, all trees 20 cm and larger at 30.5 cm stump height (about 18 cm dbh), no residual trees above the limit (Sect. 2.2, p. 5).
- Crop tree release: 25-50 crop trees selected per 1.01 ha unit; residual basal area 14 (1952), 17 (1972), 17 (1982), 19 (2002), 21 (2012) m2/ha (Sect. 2.2, p. 5).
- Permanent plots: five 0.04 ha plots per treatment unit per block; dbh typically every 5 years from 1952; butt-log grade in 1972, 1982, 1992, 2002, 2016 (Sect. 2.3, p. 5).
- Table 3 (m2/ha/yr, study-period averages): mortality DL18 0.078, crop tree 0.100, STS14 0.026, STS17 0.068, STS21 0.072, control 0.263; ingrowth DL18 0.132, STS14 0.093, control 0.020.
- Table 5 managed forest value at 4% discount, 2018 dollars per ha: STS14 6059, STS17 5289, STS21 4125, crop tree 2623, DL18 1812 (control not in table). At 2%: 13287, 11599, 9046, 5941, 5703.
- Table 5 periodic return ($/ha): STS14 2910, STS17 2532, STS21 1981, crop tree 1744, DL18 6889. Mean treatment interval (years): 10, 10, 10, 13, 40.
- Table 2 mean plot dbh (cm), 1951 / 1952 / 2016: DL18 19.8 / 14.8 / 22.6; crop tree 19.7 / 18.7 / 29.0; STS14 19.9 / 19.0 / 24.6; STS17 21.5 / 20.9 / 27.7; STS21 21.3 / 20.9 / 29.7; control 20.3 / 20.3 / 35.8.
- Table 4 mean merchantable height (4.88 m logs, trees over 24 cm), 1972 to 2016: DL18 1.29 to 0.72; crop tree 1.42 to 1.61; STS14 1.52 to 1.76; STS17 1.64 to 1.73; STS21 1.57 to 1.60; control 1.47 to 1.22.
- Table 6 mean plot grade (Hanks 1976 scale, lower is better; 4 is below grade), trees over 24 cm, 1972 to 2016: DL18 3.33 to 3.20; crop tree 2.82 to 2.13; STS14 2.54 to 1.69; STS17 2.62 to 1.89; STS21 2.54 to 2.14; control 3.04 to 2.61.
- Table 1 diameter-increment model (n = 824 trees): intercept 6.1374; treatment slope terms DL18 -12.04, crop tree -43.45, control -36.42, STS14 -14.64, STS17 -14.13, STS21 -17.97. Conditional R reported as 0.375 (footnote).
- Authors' stated result: STS14 gave the highest financial return and grade 1 volume; STS14 and STS17 best balance growth, ingrowth and quality; DL18 ranked last on quality and growth metrics (Sect. 3.2, Sect. 4, pp. 8-10).

## Use in this project

Provides long-term, measured stand data (basal area by treatment and time, mortality, ingrowth, grade, dbh) for northern hardwoods under selection and diameter-limit silviculture, useful for checking selection-system growth and mortality parameters and for setting Argonne-like starting stands (about 45 years old, 21 m2/ha, sugar maple dominated) in the simulator.

## Caveats

- Text was extracted from a clean, born-digital PDF with pdftotext -layout; two-column tables were read by hand. Values in Tables 2 to 6 were checked against the extracted layout but should be re-checked against the PDF if used in a model fit.
- Table 6 caption gives grade standard errors as "cm", which is a units error; grades are unitless.
- Table 1 footnote reports "Conditional R" = 0.375; the paper does not say whether this is R-squared.
- Stand age 45 is forest-wide in 1951, not per treatment. Treatment-level ages are not printed.
- Basal area is in trees over 11.4 cm dbh. Volumes use Gevorkiantz and Olsen (1955) tables and are cubic metres after Winn et al. (2020) conversion. Grades are Hanks (1976) butt-log grades.
- Financial values are relative only (no cost factors); lumber-only, 2018 dollars, with lumber prices from the Hardwood Market Report (personal communication) plus Luppold et al. (2001). Sustainable structure is assumed reached in 1972.
- Model-based values (Table 1 diameter increment, Figs. 1-5 stocking and grade distributions) are model outputs, not direct measurements.
- The ft2/ac conversions (x 4.356) and the 0.04 ha to acre figures are derived by this note, not printed in the paper.
- Medium-intensity diameter-limit (around 41 cm) results cited from Draper and Froese 2021 are not in this paper.

## Related

No other source notes are linked yet. Related hard-data rows in `docs/research/stand-observations.csv`: `argonne_draper2021_pre_1951`, `argonne_draper2021_sts14_1951`, `argonne_draper2021_sts17_1951`, `argonne_draper2021_sts21_1951`. Companion Argonne records in the same file (`argonne_tarpey2008_nh_res14`, `argonne_tarpey2008_nh_res17`, `argonne_tarpey2008_nh_res20`) come from Tarpey et al. 2008.
