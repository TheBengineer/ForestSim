# NE stand viewer: handoff notes

Use this file to resume the work in a new session. Start from the worktree below and read this file first.

## Where things are

- Worktree: `/home/ben/projects/BenSaver/.claude/worktrees/practical-ptolemy-3e232d`
- Branch: `claude/ne-stand-viewer`, tracking `origin/claude/ne-stand-viewer` (in sync at `d8d11c4`)
- Viewer: `docs/viewer/index.html` (about 1,275 lines, one file, no build step)
- Vendored three.js r158: `docs/viewer/vendor/three.min.js` (MIT licence in `three.LICENSE.txt`). Its deprecation `console.warn` line was stripped and the wrapper repaired, so do not re-vendor without repeating that.
- Sample run (100 years → replaced by 200 years): `docs/viewer/sample/stands.csv` (84 stand-year rows) and `trees.csv` (182,000 tree rows). No duplicate (stand, year, tree_id) keys.
- Engine: `tools/ne-engine/` (Rust, merged from `99ed5c2`). Batch invocation: `batch N years threads stands.csv trees.csv flags`. Flags include `densdep`, `pasture`, `establish`, `sun`, `wrap`.
- Pull request: not opened. The push link is https://github.com/TheBengineer/BenSaver/pull/new/claude/ne-stand-viewer

## Commit history on this branch

- `df47b34` single-page HTML viewer for the batch CSVs
- `b0da28c` deciduous trees drawn as oblate spheroids
- `8859f54` collapsible file picker, closable placeholder notice, 100-year sample
- `1a4723d` summer and fall foliage colour modes
- `5bc62a1` experimental realistic look (shadows, sky, fog, foliage shader)
- `52dca1b` realistic look: leaf-cluster normal bumps, stronger sun
- `99ed5c2` engine: density-dependent mortality, pasture start, seedling establishment (merged as `56c9a14`)
- `ae06cf7` realistic look uses procedural L-system tree prototypes
- `6955d68` pasture-start sample; timeline starts at year 0
- `f2575cd` do not draw seedlings before their first logged year
- `d8d11c4` 200-year sample from the density-dependent engine

## Design decisions to keep

- Crown radius comes from `crown_width_ft / 2`; height comes from `height_ft`.
- Trees are InstancedMesh. Conifers and unknown species are cones. Deciduous species are oblate spheroids (`DECIDUOUS` map: SM, YB, AB, RM, WA).
- Year interpolation: `bracket(Y, t)` finds the logged years on either side. Position, height, crown ratio, crown width and `rel_light` are lerped with NaN handling. Snap mode uses the nearest logged state and is always labelled as such.
- A tree present at Y and absent at Y+10 is dead, with the death year in (Y, Y+10]. Peer format: this is how the generator session defines mortality.
- A seedling is a tree whose tree_id first appears at a logged year. It is not drawn before that year (fixed in `f2575cd`).
- Tree indexing: slot = stand base offset + tree_id; `rowOf[yearIndex * slots + slot]`.
- Timeline is the union of stand years and tree years. Slider starts at 0 for the pasture sample.
- Stocking lines: A 125→90 over 0–1000 TPA, B 65→55 over 0–600, C 50→35 over 0–400; dashed beyond each range.
- Realistic look: MeshStandardMaterial with `onBeforeCompile`, PCF shadows, ACES tone mapping, hemisphere, sun and fill lights, canvas sky gradient, fog, procedural ground, and L-system prototypes (bark cylinders and leaf icosahedrons, normalised to height 1).
- Placeholders still shown as labelled placeholders: light, mortality (the engine now provides mortality, so check whether this label should change), and site index.

## Open items

1. Load the 200-year sample in the browser and check it. It has not been viewed yet. Check frame rate and GPU memory at full size (about 146k slots, several instanced meshes per prototype).
2. Realism is not solved. Crowns are still stylised: no leaf or branch textures, no alpha-cut foliage, no real ambient occlusion. Keep tuning if the user asks.
3. The L-system prototypes are not fitted to the crown ratio in the CSV.
4. Decide whether the mortality placeholder notice should now say that mortality comes from the engine.
5. The 100-year flat-mortality sample was implausible: trees fell to zero per acre by about year 90. The density-dependent 200-year run is the current sample. Confirm the numbers look plausible (the user observed that about 90% of trees die before about 50 years).
6. Optional: a PR to `main`.

## Engine and peer session

- The generator session reported its engine commit as `22c54c6` on `claude/ne-stand-generator-16171d`. The worktree `ne-stand-generator-16171d` currently has `784831a` checked out, so confirm the ref before relying on it.
- That worktree holds leftover untracked copies of `docs/viewer/` from earlier. Clean them up only if the user asks. Do not write to that worktree from this session; a hook blocks it.
- Do not merge `research/ne-geology`.
- Do not push to ForestSim or BenSaver except when the user asks directly. (The branch push on this session was requested by the user.)

## Rules for working here

- The engine must not change. The viewer is the only thing to edit.
- Commit only when asked. The user asked for "commit and push" on 2026-12-07, and that is done for this branch.
- Use `git stash push -u -m "<tag>"` only with a unique tag. Never run bare `git stash` or `git stash pop`, because the stash stack is shared.
- Port conflicts happen on 8765 and 8781–8788. Use another port (such as 8795) for `http.server`. Stop servers by PID, not with `pkill -f`.

## How to test

- Serve `docs/viewer/` with `python3 -m http.server <port>` from the worktree root, then open `http://localhost:<port>/docs/viewer/`.
- Syntax check: extract the script and run `new Function(...)`.
- In the browser pane, call `tabs_select` and take a screenshot before reading labels. Background tabs stall requestAnimationFrame.
