---
title: Simulated Yields for Managed Northern Hardwood Stands (NE-578)
slug: home-ben-projects-kairon-research-pdfs-govpub-a13-purl-gpo38112-pdf
source_path: /home/ben/projects/Kairon/research/PDFs/GOVPUB-A13-PURL-gpo38112.pdf
group: dump-pdf
kind: paper
status: partially-read
tags: [northern-hardwoods, sugar-maple, yellow-birch, thinning, yield-table, simtim, growth-model, basal-area, new-england]
data_refs: [ne578_030, ne578_049, ne578_067, ne578_087, ne578_114]
summary: USDA Forest Service Res. Pap. NE-578 (Solomon and Leak, 1986) gives SIMTIM-simulated board-foot and cubic-foot yields for managed northern hardwoods at 3 site indexes and 5 thinning regimes.
---

# Simulated Yields for Managed Northern Hardwood Stands (NE-578)

## What it is
Solomon, Dale S. and Leak, William B. 1986. *Simulated Yields for Managed Northern Hardwood Stands.* USDA Forest Service, Northeastern Forest Experiment Station, Research Paper NE-578, 24 p. Broomall, PA. Scanned 28-page PDF (Acrobat paper capture, 2006 creation).
The paper documents the SIMTIM growth model (modified for species-specific growth rates, a new stocking chart, and species/quality-based values) and reports simulated gross board-foot and cubic-foot yields. It covers no thinning plus four thinning regimes (quality-line, 7-inch, 9-inch, A-line) at site indexes 50, 60 and 70 (sugar maple base age 50), out to 18 inches quadratic mean diameter (QMD).

## Key facts
- Model inputs: site index 40 to 80; trees per acre 25 to 1,500; basal area 20 to 130 ft2/ac; QMD 4 to 20 in; age; thinning and harvest thresholds ("The Model" and "Thinning options" sections).
- Run start for all yield tables: QMD 4.0 in, 91 ft2/ac basal area; ages 25, 30, 35 for site index 70, 60, 50 respectively (Thinning options section).
- Table 2 (ft3/ac, total cubic volume at 14 in QMD, no thinning): 2,595 (SI 50); 3,102 (SI 60). SI 70 cubic values not recovered from text layer.
- Table 2 (bf/ac, total at 14 in QMD, no thinning): 10,959 (SI 50); 13,048 (SI 60); 15,079 (SI 70).
- Table 2 (bf/ac, total at 14 in QMD, quality-line thinning, begin QMD 5.2): 12,098 (SI 50); 14,082 (SI 60); 16,789 (SI 70). Derived check: thinned plus residual sums match these totals.
- Table 3 (years to 14 in QMD, MAI of board feet and cubic feet, no thinning): SI 50 = 236 yr, 46.4 bf, 11.0 cf; SI 60 = 157 yr, 83.1 bf, 19.8 cf; SI 70 = 102 yr, 147.8 bf, 35.1 cf.
- Table 3 (quality-line thinning): SI 50 = 124 yr, 97.6 bf, 31.2 cf; SI 60 = 95 yr, 148.2 bf, 48.6 cf; SI 70 = 77 yr, 218.0 bf, 70.2 cf.
- Table 3 (A-line thinning): SI 50 = 181 yr, 66.5 bf, 18.6 cf; SI 60 = 119 yr, 118.5 bf, 33.6 cf; SI 70 = 88 yr, 185.7 bf, 52.4 cf.
- Table 4 culmination age (board-foot MAI), no thinning: about 120 yr (SI 50), 114 yr (SI 60), 102 yr (SI 70). Cubic-foot culmination under no thinning is under 59, 49 and 41 yr respectively.
- Text, Results: thinning raised cubic yield to 14 in QMD by about 30 to 50 percent and board-foot yield by no more than 12 to 14 percent.
- Table 5 (% of bf, high-value species, SI 50, no thinning): 18% (grade I 11%, grade II 7%). Quality-line thinning shows 12% high-value on SI 50 and 83% on SI 60.
- Table 21 (example output, SI 60, quality-line): stand starts at 1,050 trees/ac, 91.00 ft2/ac, age 30, 15% sawtimber. Final harvest at 18 in QMD: 2,084.4 ft3 and 8,760.5 bf from the harvest (Table 10 row 18 agrees: 8,760 bf and 2,085 ft3).
- Table 21 total yield (all thinnings and harvest, derived sum of species bf columns): 17,723 bf, matching the printed 17,723.145 bf total. Printed cubic total: 5,478.480 ft3.
- Growth equations (Model section): accretion (ft2/ac/yr) = 2.153 + 0.005 ln(BA) - 0.0076 (SAW); ingrowth = 3.200 - 0.643 ln(BA) - 0.0012 (SAW). Fit R2 0.73 (accretion) and 0.97 (ingrowth), SE of mean 0.0187 and 0.0138.
- Mortality factor MF ranges from -2.5 (BA of 60 ft2 or less) to 2.0 (BA of 100 ft2 or more); random exponent X between 1 and 1.5.
- Conclusion: optimum rotations for intensive thinning are about 80 to 90 yr (cubic) and 90 to 125 yr (board foot) on sites 70 to 50.

## Use in this project
Provides the SIMTIM-based managed yield benchmarks (basal area, board-foot and cubic-foot volume by age and thinning regime) for northern hardwoods at SI 50, 60 and 70, and the growth and mortality equations used to check or tune the simulator. Also supports stocking-chart logic (A, B, C and quality lines) for thinning rules.

## Caveats
- All yields are model simulations (SIMTIM), not field measurements. The CSV rows derived from this paper are marked `model` for that reason.
- Scanned paper-capture PDF with OCR errors. Many table cells are garbled or missing in the text layer: Table 1 (species percentages) and Tables 6, 8, 16, 17, 19 and 20 are largely unreadable in text form. Table 2 has no SI 70 cubic values in the text layer. Table 5 has no SI 70 columns in the text layer. Table 4 values for SI 70 quality-line board feet (227.3) differ from the Table 3 value (218.0); the two tables may use different bases.
- Several growth-equation minus signs and decimals in Table 21 (e.g., "244. 164" basal area) are OCR-garbled. The "ingrowth" sign before 0.0012 is ambiguous in the scan.
- Site index is sugar maple site index at breast-height age 50. Ages are stand ages, not measured ages of any plot.
- Derived values (the summed totals and cross-table checks noted above) were calculated by reading the text layer and are not printed in the paper.
- The paper states no warranty of program accuracy for uses other than those reported.
- Printed page numbers were not reliably recovered; references are to table numbers and section headings.

## Related
No other source notes were confirmed to exist for links. Related hard-data rows: `docs/research/stand-observations.csv` rows ne578_030, ne578_049, ne578_067, ne578_087 and ne578_114 (unthinned SI 60 residual basal area by age, from Table 7, matching the printed values of 91, 102, 107, 110 and 113 ft2 at ages 30, 49, 67, 87 and 114).
