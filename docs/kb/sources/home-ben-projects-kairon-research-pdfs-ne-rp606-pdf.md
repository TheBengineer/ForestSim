---
title: SIMSAP and SIMTIM User's Guide (NE-606)
slug: home-ben-projects-kairon-research-pdfs-ne-rp606-pdf
source_path: /home/ben/projects/Kairon/research/PDFs/ne_rp606.pdf
group: dump-pdf
kind: code-doc
status: read
tags: [northern-hardwoods, growth-model, simsap, simtim, sugar-maple, thinning, stocking, yield-table, even-aged]
data_refs: []
summary: USDA NE-606 user's guide (1987) for the SIMSAP and SIMTIM northern hardwood stand models, covering sapling mortality, stocking-based thinning, input ranges, and sample runs.
---

# SIMSAP and SIMTIM User's Guide (NE-606)

## What it is

Solomon, Dale S.; Hosmer, Richard A. 1987. *User's guide for the northern hardwood stand models: SIMSAP and SIMTIM*. Research Paper NE-606. Broomall, PA: USDA Forest Service, Northeastern Forest Experiment Station. Printed as 13 pages (the scanned PDF has 17 pages). It documents two FORTRAN 77 programs that simulate even-aged northern hardwood stands: SIMSAP for the sapling phase after regeneration, and SIMTIM for the poletimber-sawtimber-harvest phase. It covers the menus and input fields, the stocking-chart logic, the growth and mortality equations, the thinning options, and the output format.

## Key facts

- Sapling start: a 1.0-inch QMD stand with mean 4,922 trees/ac and SD 779 trees, drawn at random (subroutine SAPST). Section "Stem Numbers and Quality"; numbers as read from OCR, see Caveats.
- Mortality rate r: 0.5685 for all species together. For commercial stems the average is 3,466/ac, with r = 0.4428 at that level (Solomon 1977a). Section "Mortality".
- No mortality is expected at 400 or fewer stems (5-inch mean diameter). Section "Mortality".
- Years to end of sapling phase (MAIN program), weeded / unweeded: SI 50 = 44 / 59; SI 60 = 38 / 50; SI 70 = 33 / 44; SI 80 = 29 / 40. Section "Sapling MAIN Program".
- Stocking lines (Figure 1, "Stand Growth"): A line trees/ac = e^(9.491 − 1.786 ln QMD); B line trees/ac = e^(9.082 − 1.887 ln QMD). Derived by us from these equations: at QMD 10 in, A ≈ 217 and B ≈ 114 trees/ac.
- Accretion (ft²/ac/yr) = 2.153 + 0.005 ln(BA) − 0.0076 (SAW). Ingrowth = 3.200 − 0.643 ln(BA) − 0.0012 (SAW). R² = 0.73 and 0.97; standard errors of the mean 0.0187 and 0.0138. Section "Stand Growth".
- Growth-equation fit data: residual BA 20 to 100 ft²/ac, stand ages 20 to 80 years, sawtimber 0 to 60%. Same section.
- Mortality factor MF runs from −2.5 to 2.0. Random exponent X is between 1 and 1.5. Section "Stand Growth" (mortality equation).
- SIMTIM input ranges: trees/ac 25 to 1,500; BA 20 to 130 ft²/ac; QMD 4.0 to 16.0 in; site index 40 to 80 (sugar maple at base age 50). Section "SIMTIM Application".
- Thinning level option: 5 to 40 ft²/ac above the B line. Quality-line thinning goes to 80 ft²/ac for QMD of 6 in or less, then to the B line. Section "Thinning and Harvesting Options" and option (7) table.
- Table 1 (species, % of trees by product class, veneer / sawlog / bulk): beech 5 / 8 / 87; yellow birch 4–10 / 11–19 / 71–85; sugar maple 3–5 / 12–27 / 68–85; red maple 14 / 18 / 68; paper birch 7–38 / 25–28 / 34–68; white ash 30 / 16 / 54.
- Sample SIMSAP run (Table 3): SI 60, weeding at 2.5 in. At end of sapling stage: 769.1 trees/ac, 85.8 ft²/ac BA, 4.5 in avg DBH, 38.0 years. Weeding cut 747.3 trees/ac.
- Sample SIMTIM run (Table 4): SI 60, start 1,050 trees/ac, BA 91.0 ft²/ac, QMD 4.0 in, age 30. Thinning begins 30 ft²/ac above B line; first thinning at age 45 removed 147.2 trees and 24.1 ft²/ac BA.
- Sample harvest (Table 4): at age 122, QMD 18.0 in, 49.2 trees/ac, BA 87.8 ft²/ac. Total harvest including thinnings: 253.4 ft²/ac BA, 5,677.9 ft³/ac, 18,308.0 board ft/ac.
- Paper birch and aspen: simulated mortality starts at age 80 and removes 5% of the initial amount per year (subroutine PBMORT). Section "Paper Birch - Aspen Mortality".

## Use in this project

This is the reference specification for the SIMSAP/SIMTIM northern hardwood growth model. It answers how sapling-stage mortality, stocking-chart position, thinning rules, and volume conversion are meant to work. It can also serve as a check for a reimplementation, using the Table 3 and Table 4 sample runs as test cases.

## Caveats

- Scanned in 2006 with Adobe Paper Capture and OCR. Several characters are garbled: "SlMTlM" for SIMTIM, "lFT3" and "Fr3" for FT3, "-60square feet", "ODC. 181.65" and the "0/o" percent signs. Numbers were read from OCR and should be checked against the scan before use. The 4,922 / 779 initial-stand values and the 0.5685 and 0.4428 coefficients are the most important to verify.
- The 1.0-inch initial-stand numbers and the r coefficients are model inputs, not measured stand data. The sample runs are simulation outputs from one random seed (987654321).
- Sample-run internal mismatch: end-of-sapling trees are 769.1/ac, but the weeding line gives "Number left = 1541.9". Not reconciled in the paper.
- Paper birch and aspen timing is inconsistent in the text: mortality starts at age 80 (PBMORT section), the removal-priority option says "after age 70", and another passage says "between 80 and 100". Treat the age as uncertain.
- The MF range says "−2.5 for stands with basal area of −60 square feet or less". A negative BA is impossible, so this is probably OCR error for +60. Unverified.
- Board-foot rule (Doyle, Scribner, or International) is not stated. Volume conversion depends on QMD and site index, per Leak 1980.
- Ages are model years from the sapling-stage start, not measured stand ages. Site index is sugar maple at base age 50.
- Page numbers are not printed in the extracted text, so locations are given by section and table name.
- Status is read, but the figures (Figures 1 and 2) are graphical and were not digitized.

## Related

No other note in docs/kb/sources is confirmed to cover this paper's subject, so no links are given. The paper cites these works, which are not in this dump: Solomon and Leak 1986 (NE-578, simulated yields for managed northern hardwoods); Leak, Solomon and DeBald 1987 (NE-RP-603, silvicultural guide); Marquis 1969 (NE-139, thinning in young northern hardwoods); and Leak 1980 (NE-296, economic analysis).
