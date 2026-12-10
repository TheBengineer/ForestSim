---
title: Wave 1 decisions and contract review
slug: tools-tuning-wave1-decisions-md
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE1_DECISIONS.md
group: tuning-doc
kind: notes
status: read
tags: [tuning, parameter-registry, decisions, light-model, contract-review, species, simulator]
data_refs: [tools/tuning/registry.csv]
summary: Wave 1 tuning decisions answering 42 numbered questions (registry, light, output, RNG, DOE) plus a contract review with five must-fix items before wave 2.
---

# Wave 1 decisions and contract review

## What it is

An internal decisions log for the ForestSim tuning project, written under the label "Opus" and dated to no particular day in the file. It answers the 42 questions in WAVE1_QUESTIONS.txt (not read for this note) in a table of decision, reason, affected files and whether the user must be consulted, then reviews the simulator's code contracts. Part 1 is the decision table; Part 2 lists five changes that must land before wave 2 and four that should follow. Its own statement is that no question needs the user.

## Key facts

- 42 questions answered; all 42 marked "no" for needs user (Part 1, lines 7–50, and line 52).
- Q2: fertility range 0.75–1.25, tagged `[ph]` (placeholder) (line 10).
- Q4: `c_br` is derived as branch_leaf_ratio × LMA × construction_cost; new parameter `branch_leaf_ratio` = 0.5 `[ph]`, fixed (line 12).
- Q5: `lateral_phi` kept as the tuned unknown, range 0–1, prior 0.3; `lateral_plasticity` deleted. The count of tuned unknowns stays 11 (line 13).
- Q6: seed storage accepted in SI units, 0.247–24.7 seeds m⁻² yr⁻¹, log scale, prior 2.47 (line 14). The source gives the SI range directly and does not state its original units or conversion.
- Q8: θ_max set to 0–30° (line 16).
- Q12: E1 accepted at 5,000–15,000 with σ 5,000 (line 20).
- Q19: sawtimber defined per species using the FIA definition: hardwoods ≥ 11.0 in DBH, softwoods ≥ 9.0 in. Alpha's 10.5 in came from NRS-132 Table 5 (line 27).
- Q20: white pine modelled as an ellipsoid with 3×4 cells and evergreen foliage present in spring (line 28).
- Q22: default block side 64 m, not 60; about 1 acre. Divides exactly into 1, 0.5 and 0.25 m grids (line 30). The "about 1 acre" figure is derived by us: 64 m × 64 m ≈ 4,096 m² ≈ 1.01 acres.
- Q28: `nugget_floor` set to σ²_process / n_rep from T07 (line 36).
- Q29: K is about 30 in practice (line 37).
- Q33: S1 = 1 cell per crown; S2 = 3×4 (line 41).
- Q40: cost estimate about 1 s per simulated year, described as rough; beta R0 costs more than alpha's sphere tracer (line 48).
- Q41: Li–Ji (11) reported as the effective target count; flagged as tight for 11 unknowns (line 49).
- Q42: raw CSVs under 1 MB committed to `tools/tuning/out/phase0/` (line 50).
- Contract item 3 adds `growth_history_years` = 5 `[ph]` as a numerical config row (line 65).
- Contract item 5 sets the required stand output column additions: `tpa_all_ac`, `seedlings_ac`, `stand_id`, `seed`, `ba_all_ft2_ac`, `qmd_all_in` (lines 70–72).

## Use in this project

This is the decision record for how the tuning registry, light model, output columns and DOE are configured before wave 2. It answers "what was decided and why" for each parameter or contract, and it points each decision at the file it changes. The parameter entries in the registry (`tools/tuning/registry.csv`) are the main downstream use.

## Caveats

- Decisions are stated, not verified. This note did not check that the referenced files, line numbers (for example `light/mod.rs:160–163`, `state.rs:214`, `output.rs:31–44`) or code identifiers still match the repository.
- The questions themselves (WAVE1_QUESTIONS.txt) were not read, so the question wording is known only from the decision text.
- Several decisions are one-word "Accept" entries with no stated reason (for example Q14, Q26, Q27, Q34, Q35, Q37), so their rationale is not recorded here.
- Values marked `[ph]` are placeholders, not sourced numbers. Q3 explicitly keeps some registry rows as `ph` until task T30b fills them from sources.
- Q4's `branch_leaf_ratio` = 0.5 is a placeholder with "no source found" (line 12).
- Q12's σ 5,000 is an "R8 default" per the source, not a measured value.
- Q20 and Q41 contain the source's own flags (white pine shape choice; identifiability tightness). These are the source's judgments, not verified results.
- Q6 changes the meaning of "effective" seed storage to exclude light-driven survival, since light survival is now modelled separately.
- The "about 1 s/yr" runtime and "K about 30" figures are rough estimates from the source, not benchmarks.
- No numbers in this note were invented. Derived figures are marked as derived.

## Related

No related notes are linked. The notes for WAVE1_QUESTIONS.txt and `tools/tuning/registry.csv` do not exist in the KB as far as this note checked, so no links were added.
