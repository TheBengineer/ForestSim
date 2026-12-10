---
title: Blockers for SPEC_BETA: Opus proposals
slug: tools-tuning-blockers-opus-md
source_path: /home/ben/projects/ForestSim/tools/tuning/BLOCKERS_OPUS.md
group: tuning-doc
kind: plan
status: read
tags: [forest-simulator, light-model, crown-geometry, hemlock, northern-hardwoods, sampling-design, tuning-parameters]
data_refs: []
summary: Opus proposals for 12 SPEC_BETA blockers covering crown geometry, cell light sampling, fertility, and pass thresholds, with placeholders marked [ph].
---

# Blockers for SPEC_BETA: Opus proposals

## What it is

An internal planning document (no author, date, or publisher given in the file) listing 12 open design blockers for the SPEC_BETA light and growth model, each with a proposed resolution and a status of SOLVED, PARTIAL, or PASS TO USER. It covers deciduous and hemlock crown shape, the cell layout used for light, leaf-economics carry-over, lateral crown growth, fertility, root uptake, sampling-direction counts, spring light passes, and an analytic cone intersection. It refers to PLAN_V4 and the spec, which are not in the knowledge base. No measured stand data are in the file.

## Key facts

- Directions per year: about 250 (locked summer sweep about 200, plus 46 sky directions, plus 2 spring passes). Source: "Note first," line 5. The sum is as stated in the file.
- PLAN_V4 §6.1 assumes 3 directions per year. The file calls per-year light cost about 80× that assumption (line 5). Derived: 250 / 3 ≈ 83.
- Sky set of 46 directions adds about 18% to a year's light (line 78). Derived: 46 / 250 ≈ 18%.
- Cell layout: 3 concentric shells × 4 vertical slices = 12 cells per crown; hemlock (cone) uses 1 shell × 4 slices (lines 18–21).
- Shell scale factors λ = 0.693, 0.874, 1, the cube roots of 1/3, 2/3, 1, giving equal-volume shells (line 19). Values rounded here; derived from the stated formula.
- Extinction per cell k_c = G · Ω · LAD_c, with G = 0.5 and clumping multiplier Ω fitted in 0.7–1.3 (line 11).
- Pass threshold per crown (reduced sampling vs reference): median |E_i − E_ref| / E_ref ≤ 2%; 95th percentile ≤ 10% (lines 70–71).
- Consequence test: sign of NPP differs from reference for ≤ 1% of trees, and ≤ 2% of suppressed trees (line 72).
- Bias: mean signed error per crown ≤ 1%, averaged over 10 jittered years; stand total within 1% (lines 73–74).
- Lateral growth parameters, all placeholders [ph]: φ = 0.3; e_min = 0.1 m/yr; θ_max = 10° (lines 46–48).
- Fertility working range F = 0.75–1.25 [ph until read], replacing an unsourced 0.5–1.2 (lines 56–57).
- Diffuse share assumed at 0.3; proposed replacement is the NSRDB growing-season diffuse fraction at 44° N [ph] (line 81).
- Diffuse-component error estimated at about 3× the 3.2% sky error on combined light, roughly 10% (line 80). Derived: 3 × 3.2% ≈ 10%.
- Reference design for direction tests: sun every 3rd day, May–September, 10-minute steps (about 4,000 directions); 512 sky directions; 0.5 m grid (line 86).
- Spring third-pass triggers (21 March sweep, 5-minute steps): sparse-cell relative RMSE > 10%, or survival outcomes differ for > 5% of seedling positions; both thresholds [ph] (lines 95–99).
- Closed-canopy floor-light bias trigger at LAI ≥ 4: B > +15% [ph], or change of more than 5 percentage points in modelled seedling survival (lines 103–104).
- Shadow length: a 25 m tree at 5° solar altitude casts about 290 m (line 91). Derived check: 25 / tan 5° ≈ 286 m.

## Use in this project

Lists the open modelling decisions and their proposed tests for the SPEC_BETA light, sampling, and fertility design. It answers which sampling density (directions per year) and which pass thresholds to use, and which parameters still need sources. It is a proposal, not a record of decisions made.

## Caveats

- Many parameters are placeholders marked [ph] with no source (φ, e_min, θ_max, F range, L_h, branch:leaf ratio, diffuse share, trigger thresholds). Treat them as unverified.
- Several items are marked SOLVED on the basis of "numerical configuration" or test design, not cited data (for example §7, §10). Those thresholds are the author's choices.
- The file itself notes a contradiction in the spec (§4 height-growth rule gives zero sideways growth at maximum height), and a recommendation to drop the root-uptake saturation term (§6) that is marked PASS TO USER, not decided.
- Sources named for future reading (Bechtold 2004, Canham et al. 1994, Muth & Bazzaz 2002, Purves et al. 2007, Reich et al. 1997, Ollinger et al. 2002, NSRDB, Harvard Forest mapped plots) are not verified here. The Harvard Forest plot source is marked "to confirm." Canham per-species values are listed as still to be read.
- Numbers such as 250 directions/yr, 80×, 18%, and 290 m are either stated in the file or derived as marked above; none come from new measurements.
- No hard observation IDs from the stand-observation or research CSVs are cited in this file, so data_refs is empty.
- The file is scoped to SPEC_BETA and refers to a spec and PLAN_V4 that were not read in this pass.

## Related

No other notes were linked. The file references PLAN_V4, SPEC_BETA, and `clump5.py`, `clump_cone.py`, but no corresponding KB notes were verified for this pass.
