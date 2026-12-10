---
title: Wave 3 decisions, C3 ruling and review
slug: tools-tuning-wave3-decisions-md
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE3_DECISIONS.md
group: tuning-doc
kind: plan
status: read
tags: [light-model, c1-voxel, c2-fragment, c3-sky-reduction, seedling-contract, decision-log, simulator-wiring, deciduous-spring]
data_refs: [tools/tuning/registry.csv]
summary: Opus decision log for wave 3 of the light-engine and simulator work, covering units, ray and voxel settings, C3 pass criteria, must-fix items W1 to W7 and the seedling contract change.
---

# Wave 3 decisions, C3 ruling and review

## What it is

An internal decision record written by an Opus review pass, titled "Wave 3 decisions, C3 ruling and review". It answers the numbered questions in WAVE3_QUESTIONS.txt (Q1 to Q48, plus Part 2 and Part 3 items) for the ForestSim light engines (R0, C1 voxel, C2 fragment, C3 sky-reduction wrapper) and the annual simulator loop in `sim.rs`. It has no citation or publisher beyond the file itself. It records the ruling that C3 stays an optional wrapper outside production, lists the must-fix items W1 to W7 before wave 4, and specifies a seedling data-contract change in `state.rs`.

## Key facts

- Light outputs `absorbed`, `entering` and `transmitted` are absolute mol PAR per pass, per tree-cell (and per block for `transmitted`). The energy identity is Σ absorbed + transmitted = incident (mol m⁻²) × area (m²). (Settled first, lines 7–11)
- Default voxel size for C1 is 0.5 m (registry row `voxel_m`). Default ray spacing is 0.25 m (registry row `light_ray_m`). Both are recorded in the manifest resolution field. (Settled first, line 24)
- Floor grid is 1 m (`sim.rs:63`, `LIGHT_CELL_M = 1`), separate from the ray grid under W3. (W3, line 114)
- Block side for the C2 and C1 integer-multiple rule is 64 m, with ray spacing h = `ray_m`. (Q22, line 57)
- C1 `SUBSAMPLES` is 4. It goes to 6 only if the T18 per-crown p95 fails at 0.5 m. (Q23, line 58)
- Relative tolerances accepted: 1e-9 for energy and carbon, 1e-12 for rebin. (Q5, line 40)
- Crown radius must be less than block side / 2 in all engines. (Settled first, line 28–29; Q29)
- Sky reduction (C3) gives 31–38% sparse error at 15 of 46 directions. (Part 2, line 92)
- Summer at one third of strata gives 5.3–6.2% error, which misses the 5% target even without the control variate. (Part 2, line 93)
- Full sky uses 46 directions. (Part 2, line 97)
- C3 adoption pass criteria: per-crown median ≤ 2%, p95 ≤ 10%, sparse RMSE ≤ 5%, 10-year bias ≤ 1%, and at least 25% saving of a year's light time. (Part 2, lines 100–101)
- Seed input in the registry is per m² per year, range 0.247 to 24.7, log scale. (Q34, line 69)
- `stem_fraction` is hard-coded at 0.6 in `sim.rs` and is a tuned unknown; it must move to the registry. (W7, line 120)
- Ω for clumping is 0.8 × the `clump_multiplier` registry value. (Q35, line 70)
- Demo crown base is 0.3 or 0.4 × H, a fixture at `sim.rs:698`. (Should fix, line 126)
- The annual loop before this wave ran only on `OpenSky`, because `light_model()` returned an error for R0, C1, C2 and C3. (W1, line 107)
- Deciduous spring absorption is zeroed after the fact at `sim.rs:461`, which breaks the identity. (W2, line 111)
- Seedling heights must be finite, ≥ 0 and < 1.37 m. A seedling is handed over individually at 1.37 m. (Seedling contract, lines 157–163)
- Derived numbers: none. Every figure above is stated in the source, not computed by this note.

## Use in this project

This note records which light-engine configuration and which simulator wiring were decided for wave 3. It answers questions about unit conventions, default ray and voxel settings, the C3 go or no-go rule, and the seedling state change. The registry rows it names are the tuning inputs to check against `tools/tuning/registry.csv`.

## Caveats

- Decisions and plans, not measurements. Most "Accept" rulings have no numbers attached, and the C3 numbers come from internal tests that the source says were never run against R0 or T13 (line 95).
- The source does not say whether W1 to W7 or the seedling change have since been implemented. Check the code and CONTRACTS.md before relying on the status.
- The file refers to WAVE1 and WAVE2 questions, WAVE3_QUESTIONS.txt, CONTRACTS.md, PLAN_V4 and SPEC sections. None of these were read for this note, so the question numbers are unresolved here.
- Several targets (for example the 5% and 10% thresholds) are stated as project criteria, not as verified physical limits.
- Demo values (LAD, sapwood fraction, crown base) are fixtures, not site data.
- Plain text file, UTF-8, with no OCR or scan issues.

## Related

No other notes are linked. The source's neighbouring documents (WAVE3_QUESTIONS.txt, CONTRACTS.md, PLAN_V4) have no confirmed slug in this knowledge base yet.
