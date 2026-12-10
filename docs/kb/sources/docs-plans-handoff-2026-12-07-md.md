---
title: ForestSim handoff, saved 2026-12-07
slug: docs-plans-handoff-2026-12-07-md
source_path: /home/ben/projects/ForestSim/docs/plans/handoff-2026-12-07.md
group: plans
kind: plan
status: read
tags: [forestsim, project-handoff, silviculture, light-model, stand-generator, prism-plot, island-design, git-history]
data_refs: [docs/research/nrs132-appendix-tables.csv, tools/tuning/registry.csv]
summary: Handoff for ForestSim as of 2026-12-07: branch heads, decided design choices, ten open questions, research caveats, and restart steps.
---

# ForestSim handoff, saved 2026-12-07

## What it is

A project handoff written by a previous session on 2026-12-07 for the ForestSim repo, a fictitious New England island with a forest rendered as a standalone web app. It lists the branch heads and what each holds, what was decided by the user in chat, ten open questions the user still has to answer, research facts with caveats, mistakes to avoid, a session map, and restart steps. It declares itself the document to read first and says it supersedes `docs/plans/handoff-island-forest.md` and `docs/research/ne-session-handoff.md`.

## Key facts

- Island size: about 160 × 100 km, or about 16,000 km² (16,000 km² is derived from 160 × 100 km). Source: "Decided", Size.
- Raster cell size: 100 m for terrain, water, geology and soil. Stands are vector polygons. Source: "Decided", Raster.
- Stand count and size: about 100,000 stands averaging about 15 ha (range 5 to 30 ha). Individual trees are never stored. Source: "Decided", Stands.
- Map tiles use a 512 px quadtree. Source: "Decided", Map engine.
- Slowest clock setting: 1 simulated year per 4 s. Source: "Decided", Clock; see open question 1.
- Performance figure: about 12.5 M ops/s at the slow setting for 100,000 stands. This is an estimate and was not measured. Source: "Decided", Performance target.
- Hillshade light: northwest at 315°, sun height 45°. Source: "Decided", Hillshade.
- NRS-132 basal-area stocking lines, in ft²/ac, read by eye (about ±5 to 10 ft²): B-line about 55 to 65, C-line about 35 to 50, A-line about 90 to 125. Source: "Research facts", Silviculture.
- NRS-132 managed residual target: 60 to 80 ft²/ac with at least 25 ft² of sawtimber. Source: "Research facts", Silviculture.
- Prism (10-factor) plot rule: a tree counts if DBH (in) ≥ 0.364 × distance (ft). Each counted tree adds 10 ft²/ac. Source: "Research facts", Prism plot.
- Deciduous light extinction k: 0.53 to 0.67 (Vose et al. 1995). The generator uses 0.55. Source: "Research facts", Light, deciduous.
- Light geometry (Beaudet et al. 2002): crown depth 0.45 × height, crown radius 0.1 × DBH, openness 10 to 20%, clear-sky transmission 0.65. Source: "Research facts", Light geometry.
- Leaf-on days (Harvard Forest HF003): sugar maple 153, red maple 134, yellow birch 138, beech 160, white ash 130, black cherry 148, red oak 154. Source: "Research facts", Leaf-on.
- Viewer pasture sample: about 420 trees/ac by year 100 in the 200-year run. Source: "Research facts", Viewer.
- Crown ratio (FVS-NE §4.3.1, Holdaway 1986): CR = 10 × (b1/(1 + b2·BA) + b3·(1 − exp(b4·DBH))). Source: "Research facts", Crown ratio. Formula only, no coefficients given.

## Use in this project

This is the top-level status and decision record for ForestSim. It answers which design choices are settled, which are still open, and where the stand-generator, viewer and silviculture research live. It is the first thing to read before restarting work on the project.

## Caveats

- Snapshot as of 2026-12-07. Branch heads and commit hashes in the table were stated at that time and must be rechecked with `git fetch --all` before use. The current git status reports the branch as `beta`, which is not in the handoff's branch table, so the repo has moved on since this was written.
- Commit hashes on `main` and the viewer branch changed when history was rewritten on 2026-12-07.
- Units are not confirmed. The generator assumes basal area in ft²/ac and DBH in inches. The crown-ratio source does not state its units. The handoff marks both as unverified.
- FVS-NE growth coefficients were text-extracted and are marked "check against the PDF before coding."
- The leaf-on day counts and the light-extinction values are cited from the handoff's sources and were not re-checked here.
- The "about 12.5 M ops/s" figure is an estimate, not a measurement.
- The viewer was not checked in a browser.
- The Vermont marble band width is not confirmed by any readable source. Most USGS and Vermont Geological Survey pages returned 403.
- Whether the deleted BenSaver worktrees held gitignored files was not verified.
- Open questions 1 to 10 are unanswered except question 10 (attribution, done). Several "approved" engine changes (question 9) are not verified against the user's own chat words.
- The data_refs above are the two hard-data files this note cites most directly. The handoff gives no CSV row ids.

## Related

No links to other notes are asserted here. Related files the handoff names are `docs/plans/ne-island-design.md`, `docs/plans/handoff-island-forest.md`, `docs/research/ne-session-handoff.md`, `docs/scenes/forest.md`, `docs/research/ne-northern-hardwood-silviculture.md`, and `tron/scene_forest.c`.
