# Voxel growth, phase 1b: shared voxels, results

Branch `voxel-phase1`. Spec: `docs/notes/voxel-growth-design.md`, decision 7 (shared voxels).
Code: `tools/ne-beta/src/grow_shared.rs` (new light and growth mode), example
`tools/ne-beta/examples/grow_shared.rs`, tests `tools/ne-beta/tests/grow_shared.rs`.
The single-owner model (`src/grow.rs`, phase 1) is unchanged and remains the baseline.

Scope: the shared grid in open sky, torus, 0.5 m voxels, sugar maple parameters from
`GrowConfig::open_sky`. Not wired into `sim.rs` or the CLI. No mortality, no recruitment.

## What the shared rule does

Per voxel and pass (summer, sky; spring zero as in phase 1):

- `L_tot = Σ L_i` over occupants. LAI = `L_tot / v²` (m² leaf per m² voxel floor).
- `A_tot = E · v² · (1 − e^{−½ Ω L_tot / v²})`, with `E` the light entering from outside the voxel.
- Occupant `i` takes `A_tot · L_i / L_tot`. If `L_tot ≤ 1e-12` m², everyone gets zero.
- Leaves change in quanta of `dq = 0.25 m² m⁻³ · v³ = 0.03125 m²`. Each occupant decides from
  start-of-year state: add a quantum when its marginal payback is at least `c_br · dq`, drop one when
  the marginal payback of its last quantum is below `−keep_margin`. Lagged entering light (EMA,
  weight 0.5, as in phase 1). All occupants update at once.
- Growth: a tree claims a free voxel, or one occupied by others, next to its own voxels. Score = payback
  of a seedling quantum on the share it would get, minus the two reach costs from its own trunk. Taken in
  score order within each tree's carbon budget; ties by voxel id, then tree id.
- Safety: leaf density capped at 8 m² m⁻³ (adds refused, counted); at most 16 occupants per voxel.

## Tests

`cargo test --release --test grow_shared`: 9 pass.

| Test | What it checks | Result |
|---|---|---|
| two occupants split light by leaves | ratio 1:3 for leaves 0.05 and 0.15, sum equals total | pass |
| three occupants, LAI 150 %, equal thirds | three at LAI 0.5 each, shares 1/3 each | pass |
| zero leaf area | zero light, no NaN, including a leafless grid | pass |
| determinism | two runs, six years, reports equal | pass |
| two identical occupants of one voxel | equal absorbed light | pass |
| carbon ledger with several occupants | 12 years, five trees, max residual below 1e-6 g C | pass |
| leaf density cap as invariant | block of 25, 10 years, no voxel above the cap | pass |
| tree grows outward in open sky | owned voxels increase over three years | pass |
| single-owner baseline unchanged | `grow_single --years 30 --seed 1` output byte-identical to the pre-change output; `cargo test --release` lib suite 282 pass, golden hash test pass | pass |

The brief's "three occupants at 75 % each give LAI 150 %" does not add up. Three at 75 % each is
225 %. The test uses LAI 0.5 per occupant (total 150 %) and checks the thirds.

## Runs (30 years, seed 1)

`cargo run --release --example grow_shared -- --mode three|two|block --years 30 --seed 1`

Three seedlings in one voxel (mode `three`), trees 0, 1 and 2 (identical; symmetric after the fix below):

```
year,tree,height_m,dbh_cm,owned_voxels,leafy_voxels,leaf_area_m2,crown_radius_m,absorbed_mol,grown,added,dropped,carbon_residual_g_c
1,0,1.500,2.500,2,2,0.0938,0.750,47.9847,1,1,0,0.000e0
5,0,3.000,5.000,134,134,7.0312,2.312,3322.2820,72,62,0,5.684e-14
10,0,5.500,9.167,984,984,89.9062,4.778,33140.6345,252,649,49,0.000e0
20,0,10.500,17.500,5016,4322,511.2812,5.951,137544.7535,413,2325,1644,0.000e0
30,0,15.500,25.833,9091,5444,715.9375,5.951,188870.7523,412,2444,2322,0.000e0
```

Summary at 30 years:

| Mode | Trees | Tallest m | Total leaf m² | Max voxel LAI | Shared voxels | Max occupants | LAD cap refusals | Max ledger residual g C | Max share error |
|---|---|---|---|---|---|---|---|---|---|
| three | 3 | 15.5 | 2148 | 3.75 | 8679 | 3 | 900 | 1.8e-12 | 2.8e-16 |
| two | 2 | 15.5 | 1937 | 3.75 | 8693 | 2 | 0 | 4.4e-11 | 1.9e-16 |
| block | 25 | 15.5 | 3235 | 4.00 | 12173 | 14 | 2791 | 2.9e-11 | 3.8e-16 |

Block mode (5 × 5 seedlings at 1 m spacing): the edge trees carry the stand. At year 30, 12 of the 25
trees have leaves and 13 have none. The leafless trees are not removed, because there is no
mortality model yet. Why the interior trees lose their leaves was not checked.

Speed (release, one run each, 30 years): three modes 15 s, two modes 15 s, block about 35 s. The phase 1
single tree took 71 s.

## Gate check (honest)

No numeric phase 1b gate is written in the design note. The gates below are the ones this
phase sets for itself, taken from the brief and the Opus recommendations.

| Gate | Check | Result | Verdict |
|---|---|---|---|
| S1 shared rule conserves light | `Σ A_i = A_tot` every voxel every year, relative error < 1e-9 | 3.8e-16 max | PASS |
| S2 zero leaf gives zero light, no NaN | unit and grid tests | pass | PASS |
| S3 two or more occupants share in proportion to leaves | unit test | pass | PASS |
| S4 carbon closes with several occupants | per-tree residual < 1e-6 g C per year | 4.4e-11 max | PASS |
| S5 determinism | identical runs give identical reports | pass | PASS |
| S6 single-owner baseline unchanged | byte-identical 30-year output, lib suite | pass | PASS |
| S7 identical trees grow alike | three identical trees end with identical height, leaf area and absorbed light | pass after the fix below | PASS |
| S8 leaf density stays below the safety cap, zero hits in normal runs | LAD cap refusals | 900 (three), 2791 (block) | FAIL |
| S9 economics bound LAI, not the cap | Maximum voxel LAI reaches the cap (LAD 8 m² m⁻³ = LAI 4.0) in the block | cap binds | FAIL |

S8 and S9 fail for one reason. At this light scale, a leaf in a dense voxel still pays back, so
the payback rule never removes leaves. This is the same finding as phase 1 gates G2 and G4 (no
interior leaf loss in open sky). The Nash-style level that Opus expected (LAI bounded by the
economics, below the cap) is not reached. Adds at the cap are refused as a group, so the LAI
sits at the cap, not at an economic equilibrium.

## Changes made during the run

1. Tie-breaking by tree id gave the lowest tree index the first claim on every contested voxel.
   In the first `three` run, trees 0 and 1 reached 15.5 m and tree 2 reached 8.5 m with 27 leafy
   voxels. Fix: several trees may claim one free voxel in a year (occupancy and cap limits still
   apply). The three trees are then identical.
2. The first cap check refused adds in tree-index order, so the lowest index kept its leaf. Fix:
   a voxel whose proposed adds would pass the cap refuses all of them. The refusal does not depend
   on tree index.
3. Test fixes (not engine bugs): the leafless-tree test checked a later year when leaves regrow
   (now year 1 only), and the block test asserted zero cap hits (now asserts the invariant).

## Not done (from the Opus recommendations)

- Replace the single-owner baseline by the shared code with one occupant (regression by
  reproduction). Not done: the brief asked to keep the baseline unchanged, so the two models
  coexist in separate files. The brief and the recommendation disagree here; the brief won.
- Quantised leaf area for the single-owner model (step 1 of the order of changes).
- Several voxels of growth per year, under a biological cap on extension in m/yr (step 2).
- Size-dependent lateral cost `(D/D_ref)^β` and m_load (G1 calibration). The open-grown gate is
  still the forest-grown FVS-NE equation. G1 (crown width vs DBH) was not re-checked for the shared
  mode.
- Nash convergence test for n = 1, 2, 3, 5 identical occupants, and the period-2 cycle check.
- Permutation invariance test (ids permuted, results identical after relabelling). Ties are
  still broken by tree id.
- Killing an occupant that has had zero leaf area for N years (no mortality yet).
- Height-ordered layering inside a voxel, and the seedling asymmetry test.
- Spring (leaf-off) pass for mixed phenology, and woody shading and sapwood maintenance.

## Open issues

1. The cap binds in dense voxels. Either the payback needs recalibration against a higher leaf
   cost, or the cap needs a rule that reduces leaves, not refuses adds. This is the first thing to
   fix in phase 2.
2. Interior trees in the block die of shade with no mortality model. Their leaves stay and their
   wood stays.
3. Light model is the phase 1 first-order transfer (no scattering, steps of v/2 from one voxel out),
   not C1. The shared grid uses the same ray convention as `grow.rs`.
4. Ray box is capped at `side/2 − v` about the torus centre. Stands wider than the cap would
   truncate shading. Not reached in these runs.
5. Speed is measured only at the three sizes above. Per-tree cost is not separated.
