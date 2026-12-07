# Crown and light model: handoff before compaction

Status date: 2026-12-07. Branch `claude/ne-stand-generator-16171d`, HEAD `d846e0d`. Nothing pushed. This file is untracked until the user says to commit it.

## 1. Where the work stands

- Stand generator (Python and Rust) matches step-1 BA and TPA.
- Single-stand growth model (Python reference, Rust port) with parity tests (3, tolerance 1e-4).
- Batch runner: 1,000 stands in 3.8 s on 8 threads, deterministic. Per-tree log for 3D animation.
- Mortality: implemented, off by default. MWT=0 gives about 8.4%/yr for all trees, which is not trustworthy. PDF check still needed.
- Light: `Off`, `Flat` (Beer-Lambert on cover), `Sun` (shadows from solar altitude and azimuth, 36 samples, O(n²)), `Sphere` (ellipsoid crowns, chord-length extinction, BVH, torus wrap by 9 copies).
- Engine tests: 25 pass (7 lib, 9 light, 3 parity, 6 sphere).
- Not done: CPU sphere vs sun output comparison; sphere performance measurement; crown-ratio feedback from light (not built).
- Viewer sub-session `local_df6c9c50-ebd5-4081-8a59-7102d876a293` was still working. Its output is `docs/viewer/` (untracked). Check its branch and merge state before relying on it.

## 2. What the user asked for (current intent)

"Let's capture as much value of these as we can, and then build our own. Standing on the shoulders of giants."

So: borrow the best ideas from existing crown-light and growth models, cite them, then build our own model. Do not build a clone of any one of them.

Earlier, the user asked for:
- Pasture red oak (crown to the ground, spherical) vs forest red oak (high crown, bare trunk) to be representable.
- Crown ratio to respond to light over time: "as the forest grows, we can learn how much of the crown is getting sunlight, and that will determine how much of the crown grows."
- Check prior art before building the feedback loop.

## 3. Prior art (from web search, snippets only; full papers not yet read)

Confidence: the links were found in search. Licences and code availability are unverified for every item.

| Work | What it does | What we can borrow | Link |
|---|---|---|---|
| HETEROFOR + SAMSARALIGHT (Annals of Forest Science, s13595-021-01106-8) | Individual-tree growth model coupled to a 3D light library. Crowns as spheres, ellipsoids or cones. Ray-traced light. Argues crown plasticity lets trees optimise light interception. | Closest match. Light-driven crown plasticity is the idea we want. Read to see how crown change is linked to light. | https://annforsci.biomedcentral.com/articles/10.1007/s13595-021-01106-8 |
| ForSTEM (ScienceDirect S0304380025003448, 2025) | Spatially explicit individual model. Monte-Carlo ray tracer for leaf-level light. Tested against growth across a crown-dominance gradient. | Leaf-level light sampling. Validation against a dominance gradient, which we can copy. | https://www.sciencedirect.com/science/article/abs/pii/S0304380025003448 |
| CORONA | Asymmetric crown description with an efficient ray-tracing procedure, built for an individual-tree growth model. Older (about 15 years). | Asymmetric crown shape. Efficient ray procedure. | (not captured in this file; find the reference again) |
| SORTIE | Light via openness: probability a ray is intercepted, from crown geometry. Not a crown-growth feedback. | Openness as a cheap light index. Beaudet-style crown geometry parameters, which we already use. | https://pmc.ncbi.nlm.nih.gov/articles/PMC4785980 ; https://hal.inrae.fr/hal-03436069v1/document |
| ORGANON-based variant, "Crown Ratio Change" section (FVS overviews) | Crown change is statistical and competition-based. No light model. | Shows how a production model handles crown ratio change. This is the baseline we must beat or match. | https://www.fs.usda.gov/fmsc/ftp/fvs/docs/overviews/FVScs_Overview.pdf |
| GPU canopy radiative transfer (Utah model) | Canopy-scale light, not crown-level growth. | Possible GPU route for the ray step later (wgpu). | https://escholarship.org/content/qt6j52f2ws/qt6j52f2ws.pdf?t=oih8mr |

Read attempts (2026-12-07), both blocked, nothing from the papers is confirmed:
- Springer copy (s13595-021-01106-8): redirects to an identity-provider login. Not followed.
- HAL copy (hal-03436069v1): Anubis bot-protection block page. Not retried.
- Search indicates the HAL item is a SAMSARALIGHT light-module calibration paper (turbid medium vs porous envelope, Bayesian calibration). This conflicts with the SORTIE attribution in the table above. Resolve before citing either.
- Search found no source that covers crown plasticity in HETEROFOR. Section 5 is still our own design.
- Needed from the user: PDF or text of the Annals paper, or a copy of the HAL document.

Gaps found: no FVS extension sets crown ratio from light interception. No open tool found that combines GPU ray-traced crowns with a light-to-crown-growth feedback loop. This is the part where our model would be new, so it needs the most care.

## 4. Design state for the light model

- Crowns: ellipsoid. Base height = h(1−CR). Radius from crown width (FCW/2), or from Beaudet if no FCW. Half crown length from the crown geometry.
- Light for a tree = exp(−k · optical depth), with k per metre (deciduous 0.55/6 per m, evergreen 0.75/6 per m; leaf-on fraction 0.42; shade exponent per species).
- Pasture vs forest red oak: this should come from the geometry. Low crown base and wide radius in open grown stands; high base and narrow in closed stands. Current Holdaway equation moves CR by only about 6 points between BA 0 and 65 (SM at DBH 20: 55.9 vs 50.1), so it does not produce pasture oaks by itself.
- Not in SPECIES: red oak (FVS group 25). Open-grown crown ratio and crown width (Table 4.4.2) are unsourced.

## 5. Proposed feedback loop (not built, for discussion)

- Each cycle, compute relative light per tree from the sphere/BVH model.
- Crown ratio change = f(light), with a target CR that rises with light and a maximum rate of change per cycle. Trees in shade lose crown from the base up (lower crown dies back); trees in light keep or extend it.
- Start simple: CR_next = CR + rate · (L_target − L) bounded to [CR_min, CR_max], with rate and L_target as placeholders in `tools/ne_constants.py`.
- Check against HETEROFOR's approach before choosing the functional form.
- Validate by: open-grown oak should keep a low base; closed-canopy trees should lose lower crown. Use the batch runner to compare pasture and forest starts.

## 6. Open decisions for the user

1. Read the HETEROFOR paper in full before designing the feedback loop? (Asked; not answered.)
2. MWT per species.
3. Species set: 12 guide species vs 6–7 current. Red oak (group 25) needed for pasture/forest.
4. q = 1.5 per 2-in class as default, or a sigmoid.
5. Hopkins index and island location.
6. Site index mapping.
7. FVS licence check (is any FVS code reused? Assume no until checked).
8. GPU route (wgpu) later, not now.
9. Professor review of assumptions (user's idea; not started; do not contact him).

## 7. Verify against PDFs (not yet done)

- FVS-NE mortality scale (MR, 0.1).
- Growth tables 4.7.1.1 and 4.7.2.1.
- Yellow birch crown-width row (37101).
- Crown ratio BA and DBH units.
- Beaudet crown radius units.
- Open-grown crown ratio and crown width (Table 4.4.2).

## 8. Known problems and fixes already made

- Greedy BA fix-up distorted the reverse-J. Replaced by a 10-acre whole-tree block.
- Sun mode O(n²): early reject gave 23→20 s with identical output. The all-pairs loop is the real cost, which is why the BVH sphere path exists.
- Sphere test wrongly asserted (tau − tau_ev) ≈ 0. Corrected to assert tau_ev == 0.
- Viewer sub-session worktree lacked the engine; told it to merge `claude/ne-stand-generator-16171d` (user-approved path).

## 9. Linked sessions (ids as of this write)

- top: local_d896d87a-c6e8-4ecd-8669-02cf9e4ae12f (idle)
- genetic-life-scene-tuning: local_24b5cac2-d1b9-49d3-a3d5-fbf8725155b1 (idle)
- power-grid-growth-simulator: local_41f70502-577e-456f-b8fa-3a3043f13565 (idle)
- forest-growth-and-logging: local_ede78d42-64c1-43bf-b27f-05cc5a6dc969 (idle)
- single-page-viewer: local_df6c9c50-ebd5-4081-8a59-7102d876a293 (working)
- ne-silviculture-research: local_44603edb-69dc-4792-9436-7d69b8c11498 (idle)

## 10. Next steps, in order

1. Read the HETEROFOR/SAMSARALIGHT paper and the 2025 ForSTEM paper. Record what each does for crown change, not only light. Add any lessons to section 3.
2. Decide the feedback form (section 5) and write it into `docs/plans/ne-stand-simulator-design.md` as a dated section.
3. Measure sphere vs sun performance and output on the same 8 stands. Record the numbers here.
4. Get the viewer's output into the repo (after its session reports).
5. Only then implement the feedback loop, with tests: shaded trees lose lower crown; open-grown trees keep a low base.
