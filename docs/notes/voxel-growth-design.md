# Voxel growth: design (draft for review)

Status: proposal, not started. Owner decisions are listed at the end.

## Diagnosis

The current crown is a fixed geometry: a shell-and-slice grid of cells (`CrownCells`, `n_shell × n_slice`)
set by crown radius and height. Leaves are placed in those cells at handover and kept or dropped by a
carbon payback per cell (`leaf.rs`). Two consequences:

- The shell is a built-in shape, not a result of light. The crown centre is kept because the cell's
  leaf area was fixed when the tree was made, not because it earns its keep.
- A tree's crown is a sphere that grows with its radius. Its leaf area in the outer shell is a fixed
  fraction of the sphere, so a larger tree has more shell and less light per unit crown diameter.

The render (`c1` voxel panel, `docs/notes` figure) shows the result: a ring of absorption with a dimmer
centre. That is the shape of the geometry, not of the light.

## Principle

A tree is a set of voxels it owns. Leaves exist only where the voxel receives light. Nothing else sets
the shape.

1. **Growth goes where light is.** Each year the tree may extend into free voxels adjacent to its
   own, chosen by the light they would receive (unblocked light scores higher). Growth is paid for by
   carbon, as now.
2. **Leaves follow light.** A voxel keeps leaf area while its absorbed light pays for it (the existing
   payback rule, applied per voxel instead of per fixed cell). A voxel that is shaded loses its leaves;
   a voxel that becomes lit again regrows them.
3. **Inner voxels recover.** When an outer neighbour dies, or a limb is removed, the voxels it shaded
   get light and produce leaves again. This follows from 2 with no extra rule.
4. **No fixed shell.** Shells, slices and the sphere-based crown radius are removed from the light
   model. A crown's size is whatever its voxels cover.

## Cost of reach (agreed direction, not yet built)

Growth into a new voxel costs carbon plus a reach cost. The reach cost has two parts.

- **Height (vertical).** Use the species height asymptote. Carmean's height curve
  (`HT = b6 + b1·SI^b2·(1 − exp(b3·A))^(b4·SI^b5)`, FVS-NE Table 4.7.2.1) tends to `b6 + b1·SI^b2`
  as age grows. Its marginal cost per metre of height is `k_h · Δh / (H_max(SI) − h)`, which rises
  without bound near the limit. Source for the curves: `docs/research/ne-site-index-curves.csv`
  (height by age and site index, digitised from NRS-132 Fig. A-1). Fit `H_max` per species from it.
  The FVS-NE coefficients are a text extract, to be checked against the PDF before use.
- **Lateral (distance from trunk).** Shorthand for bending stress at the branch base. A branch
  carrying leaf mass `m` at lateral distance `L` gives moment `∝ m·L`. Its section scales with the
  branch's diameter cubed, so reach costs `∝ m·L²` as a first approximation. One constant `k_L`
  per species, calibrated so that open-grown crown radius against DBH matches the existing
  allometry (`alloc.rs:174–195`). The calibration is a check, not a fit to light.

Both terms are per voxel and deterministic, with ties broken by voxel id, so runs stay reproducible.

## Interplay with the old model (proposed)

The risk is two models of one tree. Proposed rule: one tree state, two spatial views.

- The tree's carbon pools, DBH and height stay the single source of truth, in both models.
- Every tree, small or large, writes into the same voxel light field. A small tree writes a
  parametric crown rasterised into voxels (a fixed-density blob). A large tree writes the voxels it
  owns. So shading is one field and no tree is invisible to its neighbours.
- Ownership is the only difference. Crowns below the switch (for example, fewer than N voxels or
  height under a set value) are parametric and shared. Above it they own voxels.
- The switch is one-way and deterministic. It conserves carbon: the voxels it creates take the
  parametric crown's leaf area, so the ledger does not change at handover.
- Phase 1 has to test this: a parametric seedling next to a voxel tree must shade it the same way
  the field does, and the handover must leave the carbon total unchanged.

## Phases

- **Phase 0, decisions** (below).
- **Phase 1, single tree in open sky.** One tree grows voxels in an open block. Check that the crown
  shape emerges, that interior leaf area falls, and that a tree with no shading keeps growing outward.
  Gate: crown diameter and leaf area per voxel match the light the voxels receive.
- **Phase 2, two trees.** Competition: voxels are owned by one tree, and shading from a neighbour drops
  the other's leaves. Gate: a tree that loses its neighbour recovers its inner leaves within a year.
- **Phase 3, stand.** Recruitment, mortality and carbon allocation use the voxel tree. The current
  `CrownCells` geometry is kept only as a comparison baseline until phase 3 passes.
- **Phase 4, retune and viewer.** Re-tune against research observations (the DOE harness). The run
  browser shows voxel owners per tree and the leaf-area map.

## Consequences to plan for

- Every current tuned default (`leaf_area_density`, `clumping`, crown and light parameters) is invalid
  after phase 3. Results will not match the existing 30–50 year runs. Old runs stay in `runs/` as the
  pre-voxel baseline.
- The handover stem mass bug (fixed 1000 g per metre) is part of phase 3, since a seedling's volume
  will come from its voxels.
- Speed: the light step already runs per voxel for `c1`. Growth adds a search over neighbour voxels per
  tree per year. Expect a cost to measure in phase 1, not assume.

## Decisions needed

1. **Voxel size.** 0.5 m (current `c1`) gives 128×128 cells per acre-sized torus. 1 m is about 8 times
   cheaper and still resolves a crown. Proposed: 0.5 m for phase 1, measure, then decide.
2. **Keep the old model as a baseline.** Proposed: yes, behind a flag, until phase 3 is re-tuned.
3. **Explicit limbs or only voxels.** Proposed: voxels only. A limb is a connected run of owned voxels;
   sawing one off just frees its voxels.
4. **Torus only at first.** Proposed: yes, as `c1` is today.
5. **Reach cost.** Agreed: a height cost from the species asymptote, and a lateral cost as a bending
   shorthand (`∝ m·L²`, one constant per species). Open: whether the lateral constant is calibrated
   to crown radius alone, or also to observed crown asymmetry.
6. **Hybrid interplay.** Proposed: one tree state, one shared light field, ownership switches at a
   size threshold with carbon conserved (see "Interplay with the old model"). Open: the threshold
   (voxel count or height).
7. **Shared voxels (phase 1b).** Decided: a voxel may hold several trees (occupants), each with its own
   leaf area. Voxel LAI is `L_tot / v²` (sum of occupant leaf area per m² of voxel floor). Voxel absorbed
   light per pass is `E · v² · (1 − e^{−½ Ω L_tot / v²})`, where `E` is the light entering from outside the
   voxel. Each occupant takes `A_tot · L_i / L_tot`, so the shares sum to the voxel total. A voxel with
   `L_tot ≤ 1e-12` m² gives zero light to everyone. Crowded occupants drop leaves when their marginal payback
   (other occupants held at start-of-year leaf, lagged entering light) falls below `−keep_margin`, so leaves
   may be shed inside a voxel. LAI above 1 is allowed. Growth: a tree may claim a free voxel or one with
   occupants, scored by the payback of its seedling leaf quantum on the light share it would receive, minus
   the two reach costs. Ties break by voxel id, then tree id. Safety limits: leaf density capped at 8 m² m⁻³
   (refusals counted), at most 16 occupants per voxel. The single-owner model (`grow.rs`) stays as the
   baseline and is not changed. Status: built as `grow_shared.rs`, results in `voxel-phase1b-results.md`.
