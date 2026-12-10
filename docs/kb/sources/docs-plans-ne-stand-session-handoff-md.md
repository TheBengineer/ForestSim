---
title: NE stand simulator session handoff (2026-12-07)
slug: docs-plans-ne-stand-session-handoff-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-stand-session-handoff.md
group: plans
kind: plan
status: read
tags: [handoff, ne-stand-simulator, density-dependent-mortality, seedling-establishment, crown-light, northeast-us, parameter-status]
data_refs: []
summary: Handoff for the NE stand simulator: engine state at commit 784831a, mortality and establishment models, placeholder table, crown-light gap, and open decisions.
---

# NE stand simulator session handoff (2026-12-07)

## What it is

Working handoff note written 2026-12-07 so a session on the Northeast stand simulator can close and restart from the file. It is an internal project document, not a published source. It describes the Rust engine (`tools/ne-engine`), its Python reference code, the parameter status table, prior-art links on crown and light models, the open decisions for the user, and the restart checklist. It supersedes `docs/plans/ne-crown-light-handoff.md` except for prior-art detail (that file was not read for this note).

## Key facts

- HEAD is `784831a` on branch `claude/ne-stand-generator-16171d` (pushed to origin). Section 1.
- `cargo test` reported 34 passing tests. The per-suite counts given are 7 lib, 9 establish, 9 light, 3 parity, 6 sphere, which sum to 34 (sum derived). Section 1 and 7. Not re-run for this note.
- Maximum SDI = 305.9, SDI exponent = 1.515, both marked sourced to Solomon & Zhang (2000), GTR NC-212. Section 2 and 3.
- Solomon & Zhang eq. [4]: ln(QMD) = 6.08 − 0.66 ln(TPA). Eq. [3]: ln(MV) = 10.86 − 1.43 ln(TPA). Section 3 (equations as quoted in the handoff, not re-read here).
- Self-thinning onset RD 0.55, rate 10%/yr at RD 1, background 0.2%/yr. All three are placeholders. Section 2 and 3.
- Flat mortality (kept for comparison only) is about 8.4%/yr for every tree. Section 2.
- Seed supply 200 seeds/ac/yr (placeholder). Local-seed weight 0.5, neighbour share 1/8 (choice). Section 2 and 3.
- Germination = 0.30 × L/(L + 0.20), with L the forest-floor light. Both constants are placeholders, with one curve for all species. Section 2.
- Forest-floor light proxy = exp(−0.55 × crown area / block area). Section 2.
- Seedling survival 10% per cycle; seedlings enter at 0.5 in DBH and 1.5 ft tall. Section 2 and 3.
- Each stand is one 10-acre block with a 660 ft side (660 ft is the square root of 435,600 sq ft, checked; derived). Grown in 10-year cycles. Section 2.
- Generator target basal area defaults to 65 ft²/ac, with a 60 to 80 ft²/ac grid. Species mix via q = 1.5 per 2-inch class (choice). Section 2.
- 200-year run committed at `docs/scenes/ne-pasture-200yr/`: 4 stands, logged every 10 years, `stands.csv` 4.9 KB, `trees.csv` 9.4 MB, 0 duplicate tree ids. Section 1.
- NRS-132 stocking target: 60 to 80 ft²/ac residual, at least 25 ft² in sawtimber. Section 3.
- Leak et al. "fully stocked" range given as 40 to 80%, cited second-hand from a 2020 Forests paper. Section 3.
- Holdaway crown-ratio equation moves crown ratio only about 6 points between basal area 0 and 65 ft²/ac. Section 4.
- Seedling density of up to about 68,000 sugar maple seedlings/ac under 60% canopy comes from a search snippet of a Vermont shelterwood study. Marked "verify before use." Section 3.
- Red oak (FVS group 25) is not in the current species set (8 species). The guide lists 12 species. Section 3 and 5.

## Use in this project

Explains how the simulator models density-dependent mortality, seedling establishment and light, and which parameters are sourced versus placeholder, so calibration work can target the right values. It also lists the decisions waiting on the user (status column for trees.csv, red oak, per-species germination, flat mortality).

## Caveats

- Snapshot as of 2026-12-07. The branch, HEAD and test counts may have moved since then. Not verified against the live repo for this note.
- The worktree path in section 1 is under `/home/ben/projects/BenSaver/.claude/worktrees/`, not under this ForestSim repo. Repo location should be confirmed before following the restart checklist.
- Solomon & Zhang values (305.9, 1.515, and the two equations) are taken from the handoff. They were not re-checked against the PDF in this pass.
- Placeholder values (onset, rate, background, seed supply, germination, survival, shade exponent, Hopkins index, site-index base) are not sourced. Section 3 marks them.
- Prior-art entries come from search snippets. HETEROFOR was not read (login-blocked). The SAMSARALIGHT attribution conflicts between sources and is unresolved.
- The 200-year run's trees.csv has no explicit status column. Deaths are inferred from missing tree_ids between logged years, so death year is only known to lie in a 10-year window.
- Shaded-tree and crown-ratio feedback from light is described as not built.
- Some mentions refer to peer sessions and their claims (viewer, screensaver suite, forest work moving to another repo). These are unverified in the note itself.
- The `data_refs` field is empty. This handoff does not cite any observation rows in `docs/research/stand-observations.csv`. The parameter registry `tools/tuning/registry.csv` is the closer match but is a file, not an id.
- The source file names `docs/plans/ne-crown-light-handoff.md` as a related document, which was not read for this note.

## Related

No linked notes confirmed for this pass.
