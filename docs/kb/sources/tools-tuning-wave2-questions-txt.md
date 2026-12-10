---
title: Wave 2 implementation questions log
slug: tools-tuning-wave2-questions-txt
source_path: /home/ben/projects/ForestSim/tools/tuning/WAVE2_QUESTIONS.txt
group: tuning-doc
kind: notes
status: read
tags: [wave2, tuning, mortality, recruitment, sun-geometry, carbon-model, open-questions]
data_refs: []
summary: Wave-2 worker log of 46 numbered notes on mortality, allocation, harness, recruitment, sun/sky geometry and carbon/leaf code, listing placeholders and open PM decisions.
---

# Wave 2 implementation questions log

## What it is

An internal working log of the wave-2 build tasks for the ForestSim tuning and simulator code, written by the implementing agents. It has 46 tagged notes (tags `[wave2/mortality]`, `[wave2/alloc-lateral]`, `[wave2/harness]`, `[wave2/recruit]`, `[wave2/geom-directions]`, `[wave2/carbon-leaf]`). Each note records a design choice, a spec gap, a branch setup issue, or a decision that the PM or Opus must confirm. It is a decision and questions record, not a data source, and it contains no measured stand data.

## Key facts

- Branch base: the worktrees started at commit 2cc4eb6 and were reset to `beta` commit 4cb2e31 for the wave-2 branches (notes 1, 11, 13, 28, 36). Nothing was pushed.
- Mortality starvation hazard: lambda_starve = ln(1 + e^eta), with eta = a_sp + b·G + c·S (note 3). Size hazard: lambda_size = r_ref·(DBH/DBH_ref)^k (note 3).
- All MortalityParams defaults are placeholders marked [ph] (note 4).
- Crown width (note 7): FCW = a1 + a2·DBH + a3·DBH² + a4·CR + a5·HI, scaled by DBH/5 below 5 in. Sugar maple row: a1 4.9399, a2 1.0727, a3 0, a4 0.1096, a5 0.0493. This is the Bechtold 2003 form, not the Bechtold 2004 the task named.
- H:D placeholders (note 8): open 60, shade gain 20, bounds 40–90 for hardwoods and 40–110 for conifers, all [ph].
- Lateral lean parameters (note 10): phi 0.3, e_min 0.1 m/yr, theta_max 10°, all [ph]. Test tolerance (note 12): lean within 1e-3° after 1000 years, per-year movement below 1e-3 m.
- Run cache key (note 14): FNV-1a-64 of canonical parameter text plus seed, years and command id `ne-engine-batch-v1`.
- Root:leaf ratio registry range is 0.5–1.5 and is not yet wired in (note 9).
- Seedling height threshold for handover is 1.37 m (note 21). Light history is capped at HISTORY_YEARS = 5 (note 26).
- Summer sun strata (note 31): month × 20-minute bins, about 215 directions. This count is the author's estimate. Hourly bins would give about 70.
- Solar geometry (note 33): site latitude 44 N, spring solar altitude 45.6°, no equation-of-time correction. Sky uses 46 equal-area Fibonacci points (note 34).
- Carbon and leaf placeholders (note 37): alpha 0.6 g C/mol, amax 450 g C/m² leaf/yr, theta 0.7, maintenance 0.02 g C/g dry/yr, lma 80 g/m², root:leaf 1.0, construction cost 0.25, reserve cap 2.0·DBH² g C, branch:leaf 0.5, leaf lifespan 1.0 yr. Light-pass PAR is 600/2400/1200 mol with substep shares 0.2/0.6/0.2.
- Acceptance tolerance for direction weights (note 31): 0.1%. The author estimates a sin(alpha) × dt sampling rule would leave about 2% error.

## Use in this project

This log shows which parameters and spec gaps still need sourcing or PM sign-off. It answers the question "what is still a placeholder or an unresolved decision in the wave-2 modules" for mortality, crown and lean geometry, recruitment, sun/sky directions, and carbon/leaf. It does not supply any stand measurements.

## Caveats

- Every numeric value listed here is a code placeholder or an author's choice, not a fitted or measured value. Items marked [ph] must not be cited as calibrated parameters.
- Several notes conflict with or deviate from the spec (for example, the 2003 vs 2004 Bechtold reference, the seed-independence acceptance test, and the spring diffuse weighting). These are open questions, not resolved decisions.
- The sugar maple crown coefficients were copied from `tools/ne-engine/src/generator.rs`, and only that row was checked.
- Note 15 says the default engine batch does not yet run a seeded, fully flagged batch, and the engine binary is not built in that worktree.
- Note 16 says the engine manifest key is `params_hash` in CONTRACTS.md while the runner reads `hash`. This mismatch was unresolved when the log was written.
- Note 17 says the alpha engine hook in `doe/synthetic.py` is still a NotImplementedError stub.
- The log has no dates. It reflects the state of wave 2 at its writing and may be out of date.

## Related

None verified. Related notes for the registry, spec and contracts were not confirmed to exist under known slugs, so no links are given.
