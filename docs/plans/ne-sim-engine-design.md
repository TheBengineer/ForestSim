# Parallel stand engine and 3D viewer: design

Status: proposal, not built. Extends the single-stand Python reference ([tools/ne_stand_sim.py](../../tools/ne_stand_sim.py)) into a fast engine that runs many stands in parallel, compiles to the browser, and feeds a 3D view. The Python code stays as the reference the fast engine must match.

## Goals

1. Run large areas of land, with many stands, in parallel.
2. Turn the assumptions in [tools/ne_constants.py](../../tools/ne_constants.py) into a compiled kernel, so a test run is a rebuild, not a re-read of notes.
3. Export the results to a 3D view.
4. Produce the shorthand (rule-based) models that run in the browser at scale (the plan's step 4).

## Key observation

Stands are independent. Within one stand, a tree's growth depends on stand-level values (basal area, BAL, RELHT's top-40 mean), so the per-stand reductions are the only coupling. That makes the workload embarrassingly parallel across stands, and close to it within a stand. The light layer (step 2 onward) and the 3 × 3 tile (step 3) couple trees across space; they need a separate neighbour pass, added later.

## Language

Recommendation: **C kernel**, with Python for orchestration and reference checks.

- C compiles to native code for batch runs and to WebAssembly for the browser, with one source. Go's WebAssembly output is much larger and slower to start, so it fits the browser target poorly.
- The repo already has C (the Tron scenes), so the build is not new to this project.
- Python stays the reference implementation and the test oracle. The C kernel must reproduce the Python one-stand run to a tolerance; that is the first milestone.
- Rust is a reasonable alternative with the same Wasm story and stronger safety; C was chosen here because the code is small and the project already builds C.

## Data layout

- Structure of arrays: one array per tree field (species, DBH, height, CR, crown width, age), so the kernel streams memory.
- Stands are fixed-size blocks: the 10-acre block the generator makes, or a smaller unit chosen later. Each block is one unit of parallel work.
- Species and constants are compiled in as tables generated from `ne_constants.py`, so a constant change is a regenerate-and-rebuild.

## Parallelism

- **Across stands:** one work unit per stand block; a thread pool (or one process per core) runs blocks independently. This scales to the island's cells.
- **Within a stand:** the per-stand reductions (basal area, BAL, top-40 mean height) are done once per cycle, then trees are updated in a loop that vectorises.
- **Across cycles:** not parallel; each stand's cycles run in order.

## Kernel contract

- Input: a stand block (trees, site index, cycle count, flags for light and mortality) and the compiled constants.
- Output: per-cycle summaries (trees per acre, basal area by species, mean height, saw BA) and the final tree list.
- Determinism: the same input and seed give the same output on every platform. Test this, because it is what makes the Python oracle useful.

## Rendering and the 3D view

- The engine writes a compact export per run: per-cycle summaries, and tree positions with species, DBH, height and crown radius at chosen years.
- The viewer reads the export. A web viewer (three.js) can draw crowns as spheres or cones coloured by species, over a terrain patch from the island's geology grid.
- The same export feeds the 2D views in the plan (plan view, stratum profile, time series, leaf-on overlay).

## Milestones

1. **Reference parity:** C kernel reproduces `ne_stand_sim.py` for the one-stand run, within 0.1% on basal area and within 0.01 in on DBH per tree. (Tests the C implementation against the Python oracle.)
2. **Batch:** run many stands in parallel, with a timing and memory report for N stands on this machine.
3. **Export and viewer:** export the one-stand run; render it in 3D.
4. **Light layer and mortality** added to the kernel once their constants are sourced (the open items in the constants file).
5. **Shorthand models:** fit per-cell rules from batch output, for the browser.

## Open decisions

1. **Language:** C (recommended) or Rust.
2. **Stand unit:** the 10-acre block the generator makes, or a smaller unit.
3. **Viewer:** a standalone web page, or the existing Tron-style renderer in the repo.
4. **Target hardware:** the island design plan's performance target decides how far the batch size goes.
5. **Browser delivery:** WebAssembly build of the kernel, or only the shorthand models in JavaScript.

## Not decided here

The simulator's science (growth equations, light, mortality) is governed by the constants file and its open items. This design changes how the simulator runs, not what it assumes.
