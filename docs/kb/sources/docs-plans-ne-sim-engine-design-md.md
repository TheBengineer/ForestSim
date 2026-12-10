---
title: Parallel stand engine and 3D viewer design
slug: docs-plans-ne-sim-engine-design-md
source_path: /home/ben/projects/ForestSim/docs/plans/ne-sim-engine-design.md
group: plans
kind: design
status: read
tags: [stand-simulation, engine-design, c-kernel, webassembly, parallel-batch, 3d-viewer, northeast-forest]
data_refs: []
summary: Design proposal (not built) for a C kernel that runs many stands in parallel, matches the Python reference simulator, and exports results to a 3D viewer.
---

# Parallel stand engine and 3D viewer design

## What it is

An internal project design document in the ForestSim repository, marked "Status: proposal, not built." It has no author or date line in the file. It describes a plan to extend the single-stand Python reference simulator (tools/ne_stand_sim.py) into a faster engine: a C kernel that runs many stands in parallel, compiles to WebAssembly for the browser, and feeds a three.js 3D view. It covers goals, the language choice, data layout, parallelism, the kernel input and output contract, the export format for the viewer, five milestones, and five open decisions. It contains no measured stand data and no growth numbers; it does not set the simulator's science, which it defers to tools/ne_constants.py.

## Key facts

- Status is "proposal, not built" (header, line 3).
- Reference-parity milestone: C kernel must match ne_stand_sim.py within 0.1% on basal area and within 0.01 inch on DBH per tree (Milestones, item 1, line 51).
- Stand unit is a fixed-size block; the design names the 10-acre block the generator makes as the default candidate, or a smaller unit (Data layout line 28; Open decisions item 2, line 60).
- The parallel unit of work is one stand block; cycles within a stand run in order and are not parallel (Parallelism, lines 33-35).
- Light layer and 3 x 3 tile coupling are described as needing a separate neighbour pass, added later (Key observation, line 14).
- Per-cycle export contents: trees per acre, basal area by species, mean height, saw BA, plus tree positions with species, DBH, height and crown radius at chosen years (Kernel contract line 40; Rendering lines 45).
- Five milestones: reference parity, batch run with timing and memory report, export and viewer, light layer and mortality (once constants are sourced), shorthand models for the browser (Milestones, lines 51-55).
- Five open decisions: language (C or Rust), stand unit, viewer (standalone web page or existing Tron-style renderer), target hardware, browser delivery (WebAssembly or shorthand JavaScript only) (Open decisions, lines 59-63).
- Language recommendation is C, with Python as orchestration and reference oracle; Rust named as the alternative (Language, lines 18-23).
- Constants for the kernel are to be generated as tables from ne_constants.py, so a constant change is a regenerate and rebuild (Data layout line 29).
- Light and mortality constants are blocked on open items in the constants file (Milestones item 4, line 54).
- The document contains no numeric stand values (no ages, plot counts, basal area or trees per acre measurements). Count of milestones and decisions above is counted from the file, not derived.

## Use in this project

Defines how the stand simulator will be re-implemented and validated (Python as oracle, C kernel within stated tolerances) and what the 3D viewer must read. It answers "how will the engine be built and checked" rather than any site or stand question.

## Caveats

- Proposal only. Nothing described here is implemented in this document; check the repository state before relying on any milestone as done.
- Tolerances (0.1% basal area, 0.01 in DBH) are targets written in the design, not measured results.
- Only the design document was read. The referenced files tools/ne_stand_sim.py and tools/ne_constants.py were not opened for this note, so the actual constants and equations are not verified here.
- Units are as written in the document (inches for DBH, acres for the block); the document does not state units for the tree export fields.
- No data_refs apply: the document cites no hard-data rows.

## Related

None verified. The simulator reference and constants files it names are at tools/ne_stand_sim.py and tools/ne_constants.py (not notes in this knowledge base).
