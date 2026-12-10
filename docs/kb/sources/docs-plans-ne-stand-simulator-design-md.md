---
title: Single-stand simulator design (step 2)
slug: docs-plans-ne-stand-simulator-design-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-stand-simulator-design.md
group: plans
kind: design
status: read
tags: [stand-simulator, fvs-ne, diameter-growth, mortality, light-layer, northeast-us, design]
data_refs: []
summary: Design plan for growing one generated Northeast stand forward in 10-year cycles with FVS-NE equations, marking which constants are sourced and which are placeholders.
---

# Single-stand simulator design (step 2)

## What it is

Internal design document in the ForestSim repo, marked "design, not built." It has no author, date, or version line. It describes a single-stand growth simulator that takes a generated stand, grows it in 10-year cycles using FVS-NE equations (Carmean height curves, Holdaway crown ratio, diameter growth with BAL modifier), and writes per-tree and per-acre values for each year. It also lists an optional light layer, scope limits, units checks, open decisions, and blockers. The source is 67 lines and was read in full.

## Key facts

- Growth cycle length is 10 years (section "One 10-year cycle").
- Relative height uses the mean height of the 40 largest trees (step 2, RELHT).
- Diameter growth: POTBAG = B1 · SI · (1 − exp(−B2 · DBH)) · 0.7; GMOD = exp(−B3 · BAL); growth bounded above at 0.5 (step 3). The 0.7 factor appears in the text as written.
- Small-tree blend: trees under 5 in DBH blend to a small-tree model over 1.5–5.0 in. Not implemented (step 3).
- Height growth multiplier: PHMOD = [1 − (1 − GMOD)(1 − RELHT)] × 0.8 (step 4).
- Crown ratio change is capped at 1 percentage point per year (step 5), using Holdaway eq. 4.3.1.1.
- Mortality: MORT = MR × (1 − MWT) × 0.1, with MR = 0.84525 − 0.01074·RELHT + 0.0000002·RELHT³ (step 6). Coefficients are as printed in the design text.
- Deciduous extinction coefficient k = 0.55 in leaf-on months, range 0.53–0.67 (Light layer section). Sourced, per the document.
- Evergreen k is a placeholder with range 0.5–1.0 (Light layer section).
- Placeholder site index SI = 60 (Open decisions 5; Units and checks).
- Check case: an 8-in sugar maple at SI 60 gives about 0.15 in/yr (Units and checks). This value is the author's calculation, not a measured result.
- Tree-level test range: about 0.05–0.3 in/yr diameter growth for a free-growing tree (Units and checks).
- First-pass species set: the guide's 12, or 6–7 in the later plan (Open decisions 2). Undecided.
- Generator default q = 1.5 to confirm (Open decisions 3).
- Hopkins index for the island is fixed at 0 for now (Open decisions 4).
- Yellow birch crown-width row (table row 37101) looks misaligned (Blockers).
- Growth coefficients are from a text extract; Tables 4.7.1.1 and 4.7.2.1 are to be verified against the PDF (Blockers).
- Scope excludes ingrowth, harvest, site-class inputs, and the 3 × 3 tile (Scope).

## Use in this project

This is the build plan for the first single-stand growth run: which FVS-NE equations to implement, which constants are blocked, and which tests must pass in year 0 and after each cycle. It answers "what has to be sourced before the simulator can run," and it names the open decisions the user has to make (MWT versus light multiplier, species list, site index mapping, FVS-NE licence).

## Caveats

- Status is design only. Nothing is implemented, and the document says constants are not locked.
- Units are inferred, not confirmed: ABAG is taken as ft² per year, and BA in ft²/ac with DBH in inches for crown ratio. The document asks for a check against the PDF before relying on them.
- The SI 60 value is a placeholder and drives all growth numbers in the example; site index mapping is undecided.
- MWT is not extracted, so mortality is blocked until it is sourced. The document also notes that using both MWT and a light multiplier would double-count shade.
- Growth coefficients are from a text extract, not checked against the source table.
- The source names Carmean, Holdaway, and Beaudet et al. 2002, and FVS-NE, but gives no full citations. Those citations are not verified here.
- Licence for copying FVS-NE coefficients into the repo is an open question.
- No numbers in this note come from a dataset in the hard-data list. data_refs is empty because the source does not cite any observation id.

## Related

- [Single-stand generator plan (step 2 research)](../sources/docs-research-ne-stand-generator-plan-md.md)
- [tools/tuning/registry.csv (simulator parameters and sources)](../sources/tools-tuning-registry-csv.md)
