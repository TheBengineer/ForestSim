---
title: Crown and light model handoff (before compaction)
slug: docs-plans-ne-crown-light-handoff-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-crown-light-handoff.md
group: plans
kind: plan
status: read
tags: [red-oak, crown-ratio, light-model, ray-tracing, growth-model, handoff, northeast-us]
data_refs: []
summary: Session handoff for the ForSim crown and light model: current status, prior-art shortlist, light-driven crown-ratio feedback design, open decisions, and next steps.
---

# Crown and light model handoff (before compaction)

## What it is

An internal project handoff note dated 2026-12-07 for the ForestSim Northeast stand simulator, written before a context compaction. It records the state of the Python reference and Rust port of the stand generator and growth model, the light modes (Off, Flat, Sun, Sphere), and a shortlist of prior art on light-driven crown change (HETEROFOR/SAMSARALIGHT, ForSTEM, CORONA, SORTIE, FVS ORGANON-based crown ratio change). It also lists the design of a not-yet-built crown-ratio feedback loop, open decisions for the user, and the PDF checks still pending. It is a working plan, not a published source, and the file is untracked in git.

## Key facts

- Stand generator matches step-1 basal area (BA) and trees per acre (TPA) in both Python and Rust (section 1).
- Growth-model parity tests: 3 tests with tolerance 1e-4 (section 1).
- Batch runner: 1,000 stands in 3.8 s on 8 threads, deterministic (section 1).
- Engine tests: 25 pass, split 7 lib, 9 light, 3 parity, 6 sphere (section 1).
- Mortality is implemented but off by default. With MWT=0 it gives about 8.4% per year for all trees, which the note calls not trustworthy (section 1).
- Light modes: Off, Flat (Beer-Lambert on cover), Sun (shadows from solar altitude and azimuth, 36 samples, O(n²)), Sphere (ellipsoid crowns, chord-length extinction, BVH, torus wrap by 9 copies) (section 1).
- Sun-mode early reject took runtime from 23 s to 20 s with identical output (section 8).
- Light extinction per tree: exp(−k · optical depth), with k = 0.55/6 per m for deciduous and 0.75/6 per m for evergreen; leaf-on fraction 0.42 (section 4). The "/6" is written in the source and is not explained there.
- Holdaway equation crown ratio (CR) at DBH 20 in: 55.9 at BA 0 and 50.1 at BA 65, a change of about 6 points (derived: 55.9 − 50.1 = 5.8) (section 4).
- Ellipsoid crown base height = h(1−CR); radius from FCW/2 or from Beaudet if FCW is missing (section 4).
- Proposed crown-ratio update: CR_next = CR + rate · (L_target − L), bounded to [CR_min, CR_max]. Rate and L_target are placeholders in `tools/ne_constants.py` (section 5).
- Red oak is FVS group 25, not in the SPECIES table. Open-grown crown ratio and crown width (Table 4.4.2) are unsourced (sections 4 and 7).
- Sphere vs sun comparison and sphere performance measurements are not yet done (section 1).
- Viewer sub-session `local_df6c9c50-ebd5-4081-8a59-7102d876a293` was still working at the time of writing (section 1).
- Twelve guide species are under consideration versus 6 to 7 currently implemented (section 6, decision 3).
- Pending PDF checks include FVS-NE mortality scale (MR, 0.1), growth tables 4.7.1.1 and 4.7.2.1, yellow birch crown-width row 37101, and Beaudet crown radius units (section 7).

## Use in this project

This note is the design and status record for the light-driven crown-ratio feedback loop: which prior art to borrow from, how crown ratio should respond to light (pasture vs forest red oak), and what must be validated before the loop is built. It answers "what is built, what is planned, and what is still unverified" for the crown and light model.

## Caveats

- Prior-art claims come from web search snippets only. The full papers were not read. Two read attempts were blocked (Springer redirect to login; HAL Anubis block page). Licences and code availability are unverified for every item.
- The source conflicts with itself on attribution: the table assigns HAL item hal-03436069v1 to SORTIE, but search suggests it is a SAMSARALIGHT calibration paper. The note says to resolve this before citing either.
- No source found covers crown plasticity in HETEROFOR; section 5 is the authors' own design, not a published method.
- The 6-point Holdaway change is described in the source as too small to produce pasture oaks; this is a model output, not a measurement.
- Units for the light extinction coefficient ("per metre", "/6") are as written; the basis for the divisor is not stated in this file.
- Model vs measured: all numbers here are model or test outputs; no field measurements are cited.
- Status date is 2026-12-07 and the sessions list is a snapshot; session states may have changed.

## Related

No related notes are linked. Slugs for the design document (`docs/plans/ne-stand-simulator-design.md`) and the other sessions were not verified against existing KB files.
