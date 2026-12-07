# ForestSim

A forest simulation for a fictitious island off the northeastern United States. The island's
terrain follows a west-to-east cross-section of real northeastern geology: the New York craton,
the Green Mountains with their marble band, the Connecticut valley, New Hampshire granite and the
Maine coast. Northern hardwood forest grows on it, is marked and harvested following the USDA
silviculture guide, and its logs go by road to mills.

## Status

Design and research stage. The simulation code is being written; no island scene runs yet.

## Single-page stand viewer

[docs/viewer/index.html](docs/viewer/index.html) is a single-page viewer for the stand generator's
batch CSV output (`docs/viewer/sample/`). It draws the trees of each stand in 3D with the vendored
Three.js in `docs/viewer/vendor/`.

To open it, serve the viewer folder over HTTP, since a `file://` page can't load the CSVs:

```bash
cd docs/viewer
python3 -m http.server 8000
```

Then open http://localhost:8000.

## Documents

- `docs/plans/ne-island-design.md`: the island design (platform, scale, rendering, seasons,
  performance, decisions still open). Start here.
- `docs/plans/handoff-island-forest.md`: the handoff for restarting work, with open questions.
- `docs/plans/ne-island-forest.md`: the earlier stage plan. Superseded where it differs from the design.
- `docs/scenes/forest.md`: the first forest scene, which ran in the BenSaver screensaver project.

## Branches

- `main`: the island design, the handoff, and the viewer.
- `research/ne-geology`: geology research (`docs/research/`).
- `research/ne-silviculture`: the NRS-132 silviculture notes.
- `claude/ne-stand-generator-16171d`: the stand generator, its design notes and tools.
- `claude/ne-stand-viewer`: the viewer's own branch.
- `island-design`: the island design, as its own branch.
