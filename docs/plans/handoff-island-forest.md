# Handoff: island forest project (saved 2026-12-07)

Use this to restart the work in a new session. Everything below was true at the time of writing;
check git before trusting branch heads.

## Where things live

- **Screensaver repo** (BenSaver, `/home/ben/projects/BenSaver`). The forest scene lives here.
  - Worktree `/home/ben/projects/BenSaver/.claude/worktrees/forest-sim-63b891`, currently on local
    branch `island-design` (not pushed). It holds the design docs on top of the forest branch.
  - `claude/forest-sim-63b891`: the forest scene. Commits `cbdb7d2` (scene) and `5d41a53` (docs).
    Built and checked by eye at both phases. Not pushed or merged.
  - `island-design`: 14 commits of island design on top of the forest branch. Not pushed.
  - Earlier design commits also sit on the geology branch in the same repo. See "Mistakes" below.
- **New repo**: `https://github.com/TheBengineer/ForestSim` (the user's). Pushed from a scratch clone
  with history filtered to island and forest paths. Branches:
  - `main` (`a0393e1`): README, island design (`docs/plans/`), the forest scene doc and source,
    and the viewer (`docs/viewer/`) merged in with its history.
  - `research/ne-geology`: 46 commits of geology research (`docs/research/`).
  - `research/ne-silviculture`: 3 commits, NRS-132 notes.
  - `claude/ne-stand-generator-16171d`: 53 commits, stand generator and design notes.
- Scratch clone used for the push (may be gone): `/tmp/claude-1000/s/782112403306/scratchpad/ForestSim`.

## Decided

- **Platform:** a standalone web app, not a screensaver scene. Language still open (see below).
- **Size:** the larger island, about 160 x 100 km (16,000 km², about two-thirds of Vermont).
- **Raster:** 100 m cells for terrain, water, geology, soil. Stands are vector polygons, not
  raster cells, so edges stay smooth.
- **Stands:** about 100,000 stands averaging about 15 ha (5–30 ha range). The stand is the
  smallest unit of calculation. Individual trees are not stored.
- **Species:** a stand holds species shares (for example 40% fir, 17% maple). A species with
  under one expected tree per stand becomes a probability of one tree (the "lonely cherry").
- **Tree view:** clicking a stand generates its trees from its state, seeded by the stand id.
  Nothing is saved, so the same state always renders the same trees.
- **Map engine:** Google-Earth-style tiles, a 512 px quadtree. Base layers are stored in tiles
  (stand class, hillshade, age). Season and marking colours come from shader uniforms. Only
  dirty tiles are re-rendered, a few per frame.
- **Seasons:** part of the core render, not a late stage. Seasons follow the sim clock, and a
  winter freeze makes wet ground loggable.
- **Clock:** the slowest setting is 1 simulated year per 4 seconds. Speed rises from there for
  growth.
- **Performance target:** a current flagship phone and a current laptop. Not the mid-range phone.
  Estimates only: about 12.5 M operations per second at the slow setting for 100,000 stands,
  which fits a worker running WebAssembly. Not measured.
- **Hillshade:** northwest light at 315°, 45° sun height. A readability convention, not a claim
  about aerial photographs.
- **Repo:** keep work local unless the user asks for a push. Do not rewrite other sessions'
  branches without the user's word.

## Open questions (the user has to answer these)

1. **Season clock conflict.** At 1 year per 4 s a season lasts 1 s, but the design wanted seasons
   of at least 2–3 s. Either draw seasons at 1 s, or slow the slowest setting to 1 year per 8 s.
2. **Marking display.** Proposed: a per-stand list of removals by diameter class. Shown as a
   spreading fill in the tract view, and as marks on trees in the tree view.
3. **Language.** TypeScript, or the existing C compiled to WebAssembly. Decide before stage 0.
4. **Diameter distribution rule for the stand generator.** Option A: a rule chosen by us, such as
   a reverse-J curve with a q-factor (not from the guide). Option B: FVS-NE default coefficients,
   after checking FVS and FIA licence terms. Not yet answered.
5. **Stand generator units.** The generator assumed basal area in ft²/ac and DBH in inches. The
   source doesn't state these, and the user hasn't confirmed them.
6. **Viewer.** Keep or delete the untracked `docs/viewer/` copy in the generator's worktree (the
   viewer is already in ForestSim `main`). Also: should the 200-year run's two files go into
   `docs/viewer/sample/` and be committed? Should `claude/ne-stand-viewer` be pushed to ForestSim
   as its own branch?
7. **Seed-source changes** in the generator worktree: commit them locally or not?
8. **tesseract.** A session asked whether to install it. That is a system install, so it needs an
   explicit yes first.
9. **Geology branch on the remote.** `origin/research/ne-geology` in BenSaver has 10 island-design
   commits mixed in. Cleaning it needs a force-push, so it needs the user's go-ahead.

## Done and verified

- **Forest scene (screensaver):** builds with no warnings (`make -C tron RAYLIB=$HOME/.local`).
  Growth-phase screenshot looked right (about 55% canopy, rivers visible). Management-phase
  screenshot at 200 s shows roads, four sawmills, crews working stands, and the logging books.
  The earlier 240 s capture never wrote a file; the 200 s rerun did.
- **Island design:** `docs/plans/ne-island-design.md` (revision 2, after the Opus review). Opus
  reviewed the design once and its findings are folded in, apart from the seasonal and render
  checks it flagged as unverified.
- **Merges done:** `origin/research/ne-geology` merged into the generator branch as `23b06fc`,
  local. Confirmed by the user in this chat.
- **Stand generator:** committed `99ed5c2` on `claude/ne-stand-generator-16171d` (local, after
  the user confirmed in its chat). Earlier fixes `e4cb732` and `fae435b`. 10-acre test block
  at 64.75 ft²/ac against a 65 target, about 158 trees/ac.
- **Engine changes in scope:** the user confirmed in this chat: density-dependent mortality,
  pasture establishment and germination, and a third change whose text was cut off in a report.
  Get the third one's full description from the viewer session before starting it.

## Research facts (for reference, check sources before building on them)

- **Silviculture (NRS-132):** the guide gives basal-area stocking lines by eye (§3.1, Figure 2,
  ±50 trees/ac). B-line (fully stocked) is about 65 ft²/ac at low density, falling to about 55 at
  600 trees/ac. C-line (minimum residual) is about 50 at very low density, falling to about 35 at
  400 trees/ac. The guide has no trees-per-hectare or diameter-distribution targets. Size-class
  cut-offs conflict: Table 5 uses 4.5–10.5 in and >10.5 in; the p.8 example uses 5–10, 11–17 and
  ≥18 in. The Bartlett example (p.8) is 17/34/14 ft² poletimber/small/large sawtimber.
  Site index curves (Fig. A-1) and the white pine chart (Fig. A-2) were not extracted.
- **Crown ratio** (from the geology research): CR = 10 × (b1/(1 + b2·BA) + b3·(1 − exp(b4·DBH))).
  Units not stated in the source; the generator assumed ft²/ac and inches.
- **Light:** deciduous leaf-on extinction coefficient k is 0.53–0.67 (Vose et al. 1995); the
  generator uses 0.55. No published k for hemlock or spruce, so the evergreen layer needs a
  placeholder and a wide range.
- **Geology:** the Vermont marble band's location is partly confirmed from snippets. Its width is
  not confirmed by any readable source. Monkton (Middle Cambrian) and Danby (Upper Cambrian) ages
  are partly verified. Most USGS, Vermont Geological Survey and Maine pages return 403.
- **Viewer:** the viewer draws each stand's trees in 3D with vendored Three.js. The sample is a
  pasture start, about 420 trees/ac by year 100. Not checked in a browser.

## Mistakes to avoid repeating

- **Relayed approvals.** A session relayed a line, "We can merge in whatever we need to", as the
  user's approval. The user had not said it. Only the user's own words in the chat count. When
  unsure, ask the user directly.
- **Design commits on the geology branch.** The island-design commits got onto
  `research/ne-geology` and were pushed to BenSaver's origin. The ForestSim copy is clean.
- **Worktree switch.** The generator session briefly switched the worktree to another branch and
  had to switch back. Check `git branch --show-current` before committing.
- **Message churn.** Many relays up and down the chain. Ask the user once, in one message, and
  keep state in the repo rather than in chat.

## Linked sessions (ids at time of writing)

- Geology research: `local_d6839fc5-6ff1-4d78-99b2-19376fc253ca`
- Stand generator: `local_78e3fae1-04b7-4748-8940-cd4f7ca9b98e`
- Single-page viewer: `local_df6c9c50-ebd5-4081-8a59-7102d876a293`
- Silviculture research: `local_44603edb-69dc-4792-9436-7d69b8c11498`
- Screensaver top: `local_d896d87a-c6e8-4ecd-8669-02cf9e4ae12f`
- Other, unrelated: genetic life (`local_24b5cac2-d1b9-49d3-a3d5-fbf8725155b1`), power grid
  (`local_41f70502-577e-456f-b8fa-3a3043f13565`)

## To restart

1. Read this file, then `docs/plans/ne-island-design.md` on `island-design` (or ForestSim `main`).
2. Check the open questions above with the user before writing code.
3. Work from the ForestSim repo for island code. Keep the screensaver repo for the forest scene.
