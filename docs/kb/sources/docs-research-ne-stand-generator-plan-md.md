---
title: Stand generator and tiled light test plan
slug: docs-research-ne-stand-generator-plan-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-stand-generator-plan.md
group: research-md
kind: plan
status: read
tags: [forest-simulation, stand-generator, fvs-ne, light-layer, northern-hardwoods, stocking, crown-width, prism-plot]
data_refs: []
summary: Plan for an FVS-NE stand generator and 3 by 3 tiled light test, with generator inputs, stocking targets, prism rules, and the light parameters still blocking the single-stand step.
---

# Stand generator and tiled light test plan

## What it is

A project planning note in the ForestSim research folder, marked "plan, not started." It lays out a four-step sequence: a stand generator, a single-stand FVS-NE run with a light layer, a 3 × 3 wrap-around tiled test of that light layer, and then simplified per-cell rules for the island simulation. It also records generator inputs copied from the FVS-NE Northeast Variant Overview (height-diameter, crown ratio, crown width), stocking targets from USDA guide gtr_nrs132 and the silviculture note, a virtual 10-factor prism plot rule, and light parameters from Beaudet et al. (2002) and from search snippets. The file has no author or date line.

## Key facts

- Step 1 (stand generator) needs no light parameters and can start now; steps 2 onward are blocked on light-layer parameters (lines 7, 20).
- Residual target for marking: 60–80 ft²/ac, with at least 25 ft² in sawtimber (up to 50–60), USDA gtr_nrs132 p. 9 (line 113).
- Good or excellent sites: 50–60 ft² residual sawtimber with 80 ft² total is feasible, USDA gtr_nrs132 p. 5 (line 92).
- Hardwood B-line (fully stocked): about 65 ft²/ac at low density, falling to about 55 ft²/ac at about 600 trees/ac, silviculture note §3.1, read by eye (line 111).
- Hardwood C-line (minimum residual): about 50 ft²/ac at very low density to about 35 ft²/ac at about 400 trees/ac (line 110).
- Hardwood A-line (upper bound): about 125 ft²/ac at very low density to about 90 ft²/ac at about 1,000 trees/ac (line 112).
- Mixed-wood chart runs about 50–60 ft²/ac above the hardwood chart, silviculture note p. 23 (line 115).
- 10-factor prism: a tree counts if DBH (in) ≥ 0.364 × distance (ft); each counted tree adds 10 ft²/ac (lines 124–125). Limiting distance = 2.75 × DBH (ft) is derived from the 0.364 rule (derived).
- Sugar maple (SM, BM), Curtis-Arney: P2 209.8555, P3 2.9528, P4 −0.3679, Dbw 0.2 ft, FVS-NE sec. 4.1, Table 4.1.1 (lines 54, 50–51).
- Sugar maple crown width, equation 31801: a1 4.9399, a2 1.0727, a4 0.1096, a5 0.0493, bound FCW < 54, FVS-NE sec. 4.4, Table 4.4.1 (line 80).
- Crown-width source 01 form: FCW = a1 + a2·DBH + a3·DBH² + a4·CR + a5·HI for DBH > 5 in; scaled by DBH/5 below 5 in (lines 141–142; derived reading of the FVS-NE text).
- Regeneration crown ratio: CR = 0.89722 − 0.0000461·PCCF + RAN, bounded 0.2 < CR < 0.9, FVS-NE sec. 4.3.3.1 (line 68).
- Sugar maple and yellow birch crown-ratio row (groups 13, 14): 4.180, 0.0025, 1.410, −0.5120, FVS-NE Table 4.3.1.1 (line 161).
- Beaudet et al. (2002) SORTIE geometry: crown depth = 0.45 × height (m); crown radius = 0.1 × DBH; crown openness 20% base, 10% for validation (lines 189–191).
- Beaudet light settings: growing season 1 May to 15 September; beam fraction 0.5; clear-sky transmission 0.65; 18 altitude × 36 azimuth grid (line 192).
- Extinction coefficient k for leaf-on deciduous canopy: 0.53–0.67 from four southern Appalachian hardwood canopies (Vose et al. 1995); default 0.55 (line 203).
- Proposed diameter distribution default: reverse-J with q = 1.5, from Leak et al. 1987 (about 30 ft² poletimber, 20 ft² small sawtimber, 20 ft² of trees ≥ 16 in, USDA p. 5). This is a proposed choice, not a sourced value (lines 178–181).

## Use in this project

Sets the stocking and size inputs for the stand generator (species set, stems per hectare, crown and height equations), and defines the virtual prism plot used to check generated stands against the guide's A/B/C lines. It also lists which light parameters (extinction, shade response, evergreen k) must be sourced before the single-stand model can run.

## Caveats

- Stocking-chart values (A/B/C lines, mixed-wood offset) were read from a figure by eye; the plan itself treats them as ±5–10 ft²/ac and ±50 trees/ac.
- The FVS-NE values come from a text extract. The plan notes that some multi-coefficient columns are misaligned, so crown-width coefficients must be checked against the PDF before coding.
- Crown-width equation forms and the source-01 reading are derived from the FVS-NE text; the plan itself flags them as needing a check.
- Extinction values for deciduous canopy come from abstracts or snippets, not full papers. The Japanese range (k about 0.45 to 1.6, Saitoh et al. 2012) is a snippet value.
- No numeric shade-response curves were found; the plan only gives a qualitative ranking. Evergreen extinction is open (no source found).
- Beaudet et al. (2002) gives crown geometry and openness only, not shade response.
- The diameter-distribution default is a choice, not a sourced number.
- The plan is marked not started and is a plan, not results; no measured data are in this file.
- The plan refers to a "previous commit's notes" for field use and to other files (ne-forest-response-model.md, ne-site-class-design.md, docs/scenes/) that were not read for this note.

## Related

None verified. The plan cites ne-forest-response-model.md and ne-site-class-design.md, but their KB slugs were not confirmed, so no links are given.
