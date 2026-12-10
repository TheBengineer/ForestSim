---
title: Tuning brief: light-first New England stand model
slug: tools-tuning-brief-md
source_path: /home/ben/projects/ForestSim/tools/tuning/BRIEF.md
group: tuning-doc
kind: design
status: read
tags: [new-england, light-model, self-thinning, carbon-balance, sun-sweep, ray-tracing, parameter-tuning]
data_refs: [docs/research/stand-observations.csv, docs/research/nrs132-appendix-tables.csv, docs/research/fia-species-dbh-northeast.csv, docs/research/ne-site-index-curves.csv, tools/tuning/registry.csv]
summary: Project design brief for a light-first New England stand model: its physics, sun-sampling decisions, convergence tests, data bands for grading, and tuning plan.
---

# Tuning brief: light-first New England stand model

## What it is

An internal design brief for the ForestSim light-first stand model, written as a running log of decisions, reviews and experiments (the file has several dated "rounds" and "superseded" notes). It states the physical premise (light is the limiting resource, root competition is not modelled), the proposed carbon-balance structure, the sun-sampling and diffuse-light methods, the data bands used for grading, and the parameter sourcing rules. It cites Kobe et al. (1995), Canham et al. (1994), Burns and Honkala (silvics), and the Leak, Yamasaki and Holleran (2014) northern-hardwood guide, but the brief itself is not a literature source. It has no author or date line in the file.

## Key facts

- New England latitude range used for the premise: about 41° to 47.5° N (section "Things we may have missed").
- Site latitude fixed at 44° N in the clump test setup (section "Sun approximation test, five-tree clump").
- Representative direct-beam sun altitude: 60° (section "Sun geometry for the fast light model"; the brief attributes it to the viewer brief as SUMMER_SUN_ALT_DEG = 60).
- Derived: path length through a layer is 1 / sin(60°) = 1.155 times its thickness (section "Sun geometry for the fast light model").
- Derived: a layer at height h shifts its shadow by h / tan(60°) = 0.577 h along the sun azimuth (same section).
- Current model sun azimuths: −45°, 0° and +45° from south (same section).
- Deciduous crown extinction value gives about 58% transmission through a 6 m crown, judged far too low; Canham et al. (1994) reported a few percent under single crowns (section "Review findings").
- Northern hardwood leaf area index "commonly reported near 5 to 7"; used as an output check range of 4 to 7, not a cap (sections "Things we may have missed" and "Corrections").
- Seed supply placeholder: 1,400 seeds per acre per year (section "Things we may have missed").
- Professor's seedling description: 4–6 in in years 1–2; 1–2 ft/yr for about 10 years; 7 ft and 0.5 in when shaded at 10 years; 15 ft and 2 in in full sun (section "Data we have for grading").
- Expert statements: about 10,000 trees per acre at 10 years, most 0.5 in DBH; typical DBH 4 in at 20 years (same section).
- Current shade DBH miss: 1.05 in against a 0.5 in target (section "Review findings").
- Clump test (five ellipsoid crowns, K = 0.5, one placement), shadow IoU for SE + SW passes at solar-noon altitude: 0.45 equinox, 0.36 summer; single solar-noon pass: 0.23 and 0.21 (section "Sun approximation test"). Totals were within about 3% of the 5-minute sweep reference for all approximations (derived from brief statement).
- Hemlock cone clump: SE + SW IoU 0.47 equinox, 0.33 summer; single solar-noon 0.22 (section "Hemlock crowns are cones").
- Cone clump azimuth check: ±45° gives 0.33 at the solstice against 0.34 at ±60° (section "Two-pass sun approximation").
- Ray-direction convergence: about 200 stratified sun directions per year give under 5% sparse-light error; random sampling needs about 512; reference was 1,246 directions (section "Ray-direction convergence result (beta)").
- Diffuse sky: 46 Fibonacci sky directions give about 3% error overall and 4% on sparse-light cells (same section).
- Estimate, not measured: a 2 m hole through about 10 m of canopy accepts sun directions within about ±6° (about 0.2 rad), implying 100 to 300 directions per year (section "Summer pass needs many more directions"; marked "to test").
- Diffuse share assumed at 0.3, range 0.1 to 0.5; this makes eleven tuned unknowns against a cap of ten (section "Blocker decisions accepted").

## Use in this project

This brief is the controlling design note for how the light model is built and graded: it sets the sun-sampling method (two-pass SE + SW for spring, stratified jittered sweep for summer), the convergence targets, the data bands used as targets, and which parameters are fixed, sourced or tuned. Use it to answer which light and growth parameters are allowed to be fitted and which must come from literature.

## Caveats

- The brief is a decision log with superseded items. Read the latest "decided" or "accepted" section for the current rule. Several earlier statements (checkerboard transmission, fixed 60° sun, LAI as a cap, FVS-NE as growth source, 24–48 sun strata) are marked superseded in the text.
- Many numbers are tests on one synthetic stand, one season, or one clump placement (K = 0.5, ellipsoids or cones only, no diffuse light). The brief itself says to re-test on real stem maps.
- Convergence errors are measured against the brief's own 1,246-direction reference, not against ground truth.
- The 58% and "few percent" extinction values are flagged in the brief as needing checking against the source before use. Not verified here.
- The 1–2 ft/yr and 15 ft / 2 in seedling figures and the expert statements come from verbal descriptions as recorded in the brief, not from a document read in this pass.
- The NRS-132 citation (Leak, Yamasaki and Holleran 2014) is confirmed by the brief as a Northeast guide; the brief says the Indiana attribution by one reviewer was not checked directly.
- The 1.155 and 0.577 factors and the 1 / 2 m hole direction count (100–300) are derived or estimates, marked as such above.
- The "registry.csv" tuning table was not read in full in this pass (only its first rows were checked); parameter values in this note come from the brief text alone.
- Several referenced documents (SPEC_BETA, PLAN_V4, BLOCKERS_OPUS.md, DRAINAGE_DRAFT.md, experiments/clump5.py) were not opened.
- No dates appear in the file, so the note has no publication date.

## Related

No links added: the slugs of related notes were not verified in this pass.
