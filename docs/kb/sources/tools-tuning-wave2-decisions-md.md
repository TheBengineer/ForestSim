---
title: Wave 2 tuning decisions and module review
slug: tools-tuning-wave2-decisions-md
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE2_DECISIONS.md
group: tuning-doc
kind: notes
status: read
tags: [forest-simulator, tuning, light-model, mortality, recruitment, carbon-allocation, hemlock]
data_refs: []
summary: Opus decision log for ForestSim tuning wave 2: answers 46 numbered questions and lists must-fix module items M1 to M8 for the light, carbon, mortality and recruitment code.
---

# Wave 2 tuning decisions and module review

## What it is

An internal decision log for the ForestSim tuning effort, written by "Opus" with no date or publisher in the file. Part 1 gives a decision for each of 46 numbered questions from WAVE2_QUESTIONS.txt (not read here), with reasons, affected files and whether the user must decide (none do). Part 2 is a code review of the light, geometry, carbon, mortality and recruitment modules, listing must-fix items before wave 3 and T26, plus should-fix and sound-as-built notes.

## Key facts

- Q2: the registry value is an annual probability of 0.3 to 1.5 %/yr; T26 converts it once with `prob_to_rate` (Part 1, Q2).
- Q40 and M6: `c_br = branch_leaf_ratio × LMA × carbon_fraction × (1 + construction_cost)`, replacing the earlier WAVE1 formula (carbon.rs:115–117).
- M7: mortality uses a fixed 1,000 g C reserve and NPP reference (mortality.rs:122–135). Proposed replacement is G = mean(NPP / maintenance) and S = 1 − reserve / `reserve_cap_g_c(dbh)`.
- M7: keep the softplus intercept `a_sp` at or below −5 so the added floor stays below λ_bg.
- M1: the per-pass PAR conversion constants are 600, 2400 and 1200 (`par_mol_per_fse_m2`), applied in carbon.rs:47 and 91 on top of the direction-weight scale (directions.rs:125–131, 174).
- M1: months are weighted equally with one mid-month day each (directions.rs:112–119).
- Q31: light bins are month × 20-minute, about 215 bins in total, with exact bin integrals and a target closure of 0.1%.
- Q32: spring light period runs from 21 March to leaf-out (`leaf_on_doy`).
- Q30: spring carries the full daily global light with no (1 − f_d) factor; f_d applies to leaf-on only (directions.rs:128, 141).
- Q41: decision light is an exponential moving average stored in `lagged_light`, L ← 0.5·L_new + 0.5·L, with α a `[ph]` placeholder.
- Q15: for alpha, seed k maps to stand ids 4k to 4k+3.
- Q24: new RNG streams `SeedlingSurvival = 7` and `Handover = 8`, keyed by stable seedling id.
- Q17: the phase-5 hook maps the 4 group scores to shape (n, 4) for alpha, and switches to beta after T26.
- Q10: lean is measured from crown-centre height z_c = (H + H_cb) / 2, not H.
- Q42: a tree with zero leaf area dies that year (cause: starvation); no epicormic growth in v1.
- M5: maintenance is the only cost charged in run_substep (carbon.rs:148–166); the fix adds leaf turnover LA × `foliage_build_g_c_per_m2` / lifespan plus fine-root turnover.
- Count: 8 must-fix items (M1 to M8) and 5 should-fix items; the file lists 9 sound-as-built areas.

## Use in this project

Records the agreed unit conventions, state contract changes (per-seedling ids, handover, RNG streams) and mortality and light formulas that the simulator tuning and the T26 annual loop depend on. It answers "why is this formula this way" for light, carbon, mortality and recruitment.

## Caveats

- Decisions and code line numbers are as written by the reviewer and were not checked against the current source.
- Many parameters are marked `[ph]` (placeholder), pending registry rows in T30b. Those values are not sourced in this file.
- WAVE2_QUESTIONS.txt, WAVE1 questions Q4, Q6, Q23, PLAN_V4 §6.5, SPEC §2.4 and CONTRACTS.md are referenced but were not read.
- The file contains no measured stand data. Its numbers are model constants and conventions, not observations, so no data_refs are linked.
- Some items refer to the "beta" and "alpha" builds and to waves 1 to 3 without dates.

## Related

- None linked. Other note slugs were not checked, so no links are given.
