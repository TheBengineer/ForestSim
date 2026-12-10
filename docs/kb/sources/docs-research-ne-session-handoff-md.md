---
title: New England forest sim handoff note
slug: docs-research-ne-session-handoff-md
source_path: /home/ben/projects/ForestSim/docs/research/ne-session-handoff.md
group: research-md
kind: notes
status: read
tags: [new-england, forest-simulation, fvs-ne, light-model, stand-generator, handoff, git-state, sugar-maple, hemlock]
data_refs: []
summary: Session handoff for the New England forest sim covering goals, branch heads, settled parameters, open questions, and rules for the next session.
---

# New England forest sim handoff note

## What it is

An internal handoff note written to resume the New England-style forest simulation work in a new session. It was checked against git on 2026-12-07 and says which items are verified and which came from session reports. It covers the pipeline goal, decisions the user made in chat, branch heads, sourced parameters (crown ratio, growth, crown width, stocking, prism plot, light, phenology), open items, and a session map. The author is an earlier Claude session; no publisher or citation applies.

## Key facts

- Crown ratio equation from FVS-NE §4.3.1 (Holdaway 1986): CR = 10 × (b1/(1 + b2·BA) + b3·(1 − exp(b4·DBH))). BA units not stated in source; generator assumes ft²/ac and DBH in inches (unverified).
- Growth: POTBAG = B1·SI·(1 − exp(−B2·DBH))·0.7; GMOD = exp(−B3·BAL); ABAG = POTBAG·GMOD (FVS-NE §4.7, Tables 4.7.1.1 and 4.7.2.1; text-extracted, not checked against PDF).
- Stocking, B-line (fully stocked, hardwood): about 55–65 ft²/ac, read by eye (±5–10 ft²).
- Stocking, C-line (minimum): 35–50 ft²/ac; A-line (upper bound): 90–125 ft²/ac, both read by eye.
- Managed residual target: 60–80 ft²/ac with at least 25 ft² sawtimber.
- Prism plot (10-factor): a tree counts if DBH (in) ≥ 0.364 × distance (ft); each counted tree adds 10 ft²/ac.
- Per-tree basal area under a 10° fist method: about 333 ft²/ac per tree (derived in the note; the note calls the method wrong for stocking). A 2° thumb is about 13 ft²/ac per tree (derived).
- Deciduous light extinction k = 0.53–0.67 for mature hardwood canopy (Vose et al. 1995); default 0.55. Seasonal k range 0.45–1.6 (Saitoh et al. 2012).
- Beaudet et al. 2002 geometry: crown depth = 0.45 × height; crown radius = 0.1 × DBH; openness 10–20%; GLI over 1 May–15 Sep; beam fraction 0.5; clear-sky transmission 0.65.
- UVM leaf-out DOY about 137 for sugar maple.
- Harvard Forest HF003 leaf-on proxies (days): sugar maple 153, red maple 134, yellow birch 138, beech 160, white ash 130, black cherry 148, red oak 154.
- Branch heads: research/ne-geology db15278; claude/ne-stand-generator-16171d 784831a (with 22c54c6 pushed); claude/ne-stand-viewer d8d11c4; island-design 4150e56 (remote not checked).
- Viewer-reported 200-year pasture sample: about 420 trees/ac by year 100 on engine 99ed5c2 (unverified).
- Diameter-distribution default proposed as reverse-J with q = 1.5, scaled to the basal-area target (a choice, not sourced; not confirmed by the user).
- Total of 111 lines in source; the note lists 13 key facts as a bullet list above.

## Use in this project

Serves as the entry point for resuming work: it records which parameters are sourced versus placeholder (crown ratio, growth, stocking, light, phenology) and which git states and approvals still need confirmation before any push, merge, or repository move. It does not supply new stand measurements.

## Caveats

- Several items are marked unverified in the source: crown-ratio units, the viewer's 200-year sample, the generator and viewer push history, the island-design remote, and whether the user confirmed the engine scope changes.
- Stocking lines are read by eye from a chart (±5–10 ft²) and the source says they are unverified against the figure.
- Growth and crown-width tables are text-extracted and need checking against the PDF before coding.
- The shade-response and evergreen light extinction values have no numeric source; the note proposes placeholders (for example k 0.5–1.0 for evergreens) and a diameter-distribution default that is a choice, not a source.
- The note says the 10° fist method is wrong for stocking; the 333 ft²/ac per-tree figure is a derived value from the note, not a measured one.
- Branch and commit facts were checked on 2026-12-07 and may be stale.

## Related

- [New England geology index](../sources/docs-research-ne-geology-index-md.md)
