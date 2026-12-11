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
- `A_tot = E · v² · (1 − e^{−½ Ω L_tot / v² · c})`, with `E` the light entering from outside the voxel
  and `c = 1 / |d_z|`, the path of the ray through a horizontal layer of thickness `v` (`c = 1` for
  vertical light). The voxel sums this over its directions, each with its own `E_d` and `c_d`, so it
  takes exactly the light its rays lose crossing it. The ray march integrates the exact path inside
  each voxel (no fixed step). A layer is filled with neighbouring voxels, so a ray does not leave
  it sideways.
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

`cargo test --release --test grow_shared`: 10 pass. Also one unit test in `src/grow_shared.rs`
(light conservation) and one in `tests/grow_phase1.rs` (unbooked seed removal).

| Test | What it checks | Result |
|---|---|---|
| two occupants split light by leaves | ratio 1:3 for leaves 0.05 and 0.15, sum equals total | pass |
| three occupants, LAI 150 % and 225 %, grid output | three at LAI 0.5 and 0.75 each: voxel LAI 1.5 and 2.25 from the report; absorbed total equals one occupant with the same leaf; shares 1/3; total below incident light | pass |
| light conservation (unit) | a filled layer at 0°, 37° and 30° elevation: march optical depth equals `k·v/d_z`, and the voxel absorbs `v²(1 − e^{−τ})` | pass |
| identical trees grow alike (S7) | three identical trees in one voxel, eight years: every report field equal except the tree index; trees must grow | pass |
| zero leaf area | zero light, no NaN, including a leafless grid | pass |
| determinism | two runs, six years, reports equal | pass |
| two identical occupants of one voxel | equal absorbed light | pass |
| carbon ledger with several occupants | 12 years, five trees, max residual below 1e-6 g C | pass |
| leaf density cap as invariant | block of 25, 10 years, no voxel above the cap | pass |
| tree grows outward in open sky | owned voxels increase over three years | pass |
| unbooked seed removal (`grow_phase1`) | removing the seedling's voxel leaves the stem unchanged; removed carbon is its leaf carbon only; residual closes | pass |
| single-owner baseline unchanged | `grow_single --years 30 --seed 1` output byte-identical to the pre-change output; `cargo test --release` lib suite 282 pass, golden hash test pass | pass |

The brief's "three occupants at 75 % each give LAI 150 %" does not add up. Three at 75 % each is
225 %. The test runs both: LAI 0.5 per occupant (total 150 %) and 0.75 (total 225 %). The earlier test
computed the LAI from its own inputs and never checked the absorbed light; the new one reads the
grid's report.

## Runs (30 years, seed 1)

`cargo run --release --example grow_shared -- --mode three|two|block --years 30 --seed 1`

Three seedlings in one voxel (mode `three`), trees 0, 1 and 2 (identical, as the S7 test checks; rerun after the light fix):

```
year,tree,height_m,dbh_cm,owned_voxels,leafy_voxels,leaf_area_m2,crown_radius_m,absorbed_mol,grown,added,dropped,carbon_residual_g_c
1,0,1.500,2.500,2,2,0.0938,0.250,75.1939,1,1,0,0.000e0
5,0,3.000,5.000,130,130,7.1562,1.831,5305.2389,65,65,0,0.000e0
10,0,5.500,9.167,955,955,90.6562,4.281,49011.5225,245,672,23,0.000e0
20,0,10.500,17.500,5373,4968,627.0938,6.333,220457.4028,463,2805,1573,1.455e-11
30,0,15.500,25.833,10003,6782,937.1875,6.333,304278.0223,463,2978,2681,1.455e-11
```

Summary at 30 years:

| Mode | Trees | Tallest m | Total leaf m² | Max voxel LAI | Shared voxels | Max occupants | LAD cap refusals | Max ledger residual g C | Max share error |
|---|---|---|---|---|---|---|---|---|---|
| three | 3 | 15.5 | 2812 | 3.75 | 9540 | 3 | 2469 | 4.4e-11 | 2.8e-16 |
| two | 2 | 15.5 | 2488 | 4.00 | 9571 | 2 | 14 | 8.7e-11 | 1.9e-16 |
| block | 25 | 15.5 | 4437 | 4.00 | 17098 | 15 | 6915 | 2.9e-11 | 4.1e-16 |

The light fix (change 4 below) raised absorbed light for oblique sky and sun rays, so these numbers are
higher than the earlier table (three: 2148 m² leaf, 900 refusals; block: 3235 m²). The cap is still reached.

Block mode (5 × 5 seedlings at 1 m spacing): the edge trees carry the stand. At year 30, 15 of the 25
trees have leaves and 10 have none. The leafless trees are not removed, because there is no
mortality model yet. Why the interior trees lose their leaves was not checked.

Speed (release, one run each, 30 years): three modes 15 s, two modes 15 s, block about 35 s. The phase 1
single tree took 71 s.

## Gate check (honest)

No numeric phase 1b gate is written in the design note. The gates below are the ones this
phase sets for itself, taken from the brief and the Opus recommendations.

| Gate | Check | Result | Verdict |
|---|---|---|---|
| S1 shared rule conserves light | `Σ A_i = A_tot` every voxel every year, relative error < 1e-9 | 4.1e-16 max | PASS |
| S1b light conservation for oblique rays | voxel absorbs the flux its rays lose, at 0°, 37°, 30° (unit test) | exact to 1e-12 | PASS |
| S2 zero leaf gives zero light, no NaN | unit and grid tests | pass | PASS |
| S3 two or more occupants share in proportion to leaves | unit test | pass | PASS |
| S4 carbon closes with several occupants | per-tree residual < 1e-6 g C per year | 4.4e-11 max | PASS |
| S5 determinism | identical runs give identical reports | pass | PASS |
| S6 single-owner baseline unchanged | byte-identical 30-year output, lib suite | pass | PASS |
| S7 identical trees grow alike | three identical trees end with identical reports in every field but the index | automated: `identical_trees_in_one_voxel_grow_alike_every_year` | PASS |
| S8 leaf density stays below the safety cap, zero hits in normal runs | LAD cap refusals | 2469 (three), 14 (two), 6915 (block) | FAIL |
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
4. Review finding (light not conserved for oblique rays). The ray march removed light over the
   path through each voxel (about `v/|d_z|` in a filled layer), but the absorbed total used the
   vertical thickness `v`. An oblique ray lost more than the voxels were credited with. Fix: the
   absorbed total sums over directions with each direction's own path (`1/|d_z|`), and the march
   integrates exact segments instead of fixed half-voxel steps (the 60° probe showed the step was
   coarse). The decision payback still uses one flux-weighted mean path per pass (lagged light),
   which is an approximation and is not part of the carbon books. Vertical light is unchanged.
5. Review finding (removal of an unbooked voxel). `remove_voxel` subtracted the seed-size wood cost
   from the stem for every voxel, including the seedling, whose wood was never booked. The stem went
   negative. Fix: each voxel records the wood it booked when it grew, and removal moves only that.
   Covered by `removing_the_unbooked_seed_voxel_moves_no_wood_carbon`.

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
3. Light model is the phase 1 first-order transfer (no scattering, rays start one voxel out, exact
   path lengths through each voxel), not C1. The shared grid uses the same start convention as `grow.rs`.
   The decision payback uses a mean path per pass, not each direction's (see change 4).
4. Ray box is capped at `side/2 − v` about the torus centre. Stands wider than the cap would
   truncate shading. Not reached in these runs.
5. Speed is measured only at the three sizes above. Per-tree cost is not separated.

## Update: crowding leaf economy (shared voxels, decisions and packing)

Code: `tools/ne-beta/src/grow_shared.rs` (`CrowdParams`, `Econ::voxel_payback`, step 1 and 2),
tests `tools/ne-beta/tests/grow_crowd.rs`, example mode `one` (single seedling).
Registry rows added (tuned, placeholders marked `[ph]`): `crowd_lad_pack_m2_m3` (6.0),
`crowd_eps_penalty_max` (0.3), `crowd_eps_half_m2_m3` (1.0), `leaf_add_margin_g_c` (0). Count 105 to 109.
No old values: these are new rows. `leaf_keep_margin_g_c` keeps its meaning.

What changed:

1. Decisions use the voxel's own marginal return, the same number for every occupant. The return of
   one quantum is `PB(L + dq) − PB(L)`, with `PB` the payback of the whole voxel. The per-tree transfer
   term is gone. Alone in a voxel this equals the old single-owner marginal, term for term.
2. Jacobi: all decisions use start-of-year totals. Each occupant adds or drops at most one quantum.
   Drop when the voxel marginal of its last quantum is below `−keep_margin`. Add when the marginal
   return is at least `branch cost + leaf_add_margin`.
3. Adds are ranked by return (ties by voxel id, then the occupant's own leaf area, larger first, then
   tree id). A tree takes an add only while its gross less maintenance and turnover covers the build
   cost of all its adds. A voxel takes an add only while it stays under the packing limit.
4. Packing limit `crowd_lad_pack_m2_m3`: adds past it are refused and counted in `pack_refusals`. The
   LAD tripwire (8 m² m⁻³) stays as the assertion, counted in `lad_cap_hits`.
5. Crowding factor `eps` scales a voxel's gross assimilation by `1 − pen·s/(s + half)`, `s` the LAD above
   the packing limit. It is exactly 1 at or below the limit. Deviation from the brief: `eps` is a function
   of LAD excess, not of absorbed light `I`. A light-based `eps` would change single-tree output at normal
   light, which the reduction rule forbids. Because the packing limit refuses adds first, `eps` never acts
   in the runs below (`s` stays at zero). It is kept as the soft part of the rule for when the limit is raised.
6. Carbon: each tree's ledger still closes (gross, maintenance, turnover, construction, leaf transfer,
   branch, litter, pool change). Max residual 4.4e-11 g C on the 30-year runs.

Not built from the brief, with reasons:

- Equal occupants converge to the same voxel total within N·q: not tested. A check on the centre column
  was vacuous, because the seedling leaves that column in the first years (the voxel is empty at year 25).
- Adding an occupant never raises the equilibrium total: not tested in the grid for the same reason. By
  construction the voxel marginal depends only on the total, so an occupant changes the total only through
  the Jacobi step (up to N·q per year). No numeric check was run.
- Permutation invariance: tested for four distinct seedlings, two orders, 12 years. Per-tree and per-voxel
  totals agree to 1e-9 relative. Byte-identical output is not claimed: float sums follow occupant order.

## Tests

`cargo test --release`: all pass (lib 286, `grow_shared` 10, `grow_crowd` 3, others unchanged).

| Test | Result |
|---|---|
| one tree in a voxel matches the pre-change output | 12-year `grow_shared --mode one` CSV is byte-identical to the output before the change (`cmp`). Printed to 3 decimals, so this checks the reduction at print precision, not bit for bit |
| no period-2 chattering after the transient | three occupants, 30 years, centre voxel: no alternation run of 6 years, pass |
| carbon ledger closes, relative 1e-9, every tree, every year | five trees, 15 years, pass |
| permutation invariance (4 seedlings, two orders) | voxel totals and per-tree leaf agree to 1e-9 relative, pass |

## Runs (30 years, seed 1, short single runs)

| Mode | Leaf m² (before) | Leaf m² (now) | Max voxel LAI m²/m² (before) | Max LAI now | LAD cap hits | Pack refusals | Max ledger residual g C |
|---|---|---|---|---|---|---|---|
| three | 2812 | 2282 | 3.75 | 3.00 | 0 | 0 | 2.9e-11 |
| block (25 trees) | 4437 | 3754 | 4.00 | 3.00 | 0 | 12155 | 4.4e-11 |

Leaves in the block: 4 of 25 trees have no leaf at year 30 (before: 10 of 25). Interior trees still lose
leaves; this is the same finding as before.

## Gate check (phase 1b, this update)

| Gate | Result | Verdict |
|---|---|---|
| S1 light conservation | max relative error 4.0e-16 (block), 2.8e-16 (three) | PASS |
| S4 carbon closes | residual below 5e-11 g C | PASS |
| S5 determinism | unit and grid tests pass | PASS |
| S6 single-owner baseline (`grow_single`) | `grow.rs` untouched; lib suite passes | PASS |
| S7 identical trees grow alike | `identical_trees_in_one_voxel_grow_alike_every_year` passes | PASS |
| S8 LAD stays below the tripwire | 0 cap hits. The packing limit (6) now binds in the block: 12155 refusals | PASS (cap) / the packing limit binds |
| S9 economics, not the cap, bound the LAI | the LAI sits at the packing limit (3.0 = LAD 6), not at an economic equilibrium | FAIL |

S9 still fails. The packing limit now sets the LAI, not the economics. The shared-voxel marginal is still
positive at the limit at this light. That is the same finding as before, one step lower. Tuning
`crowd_lad_pack_m2_m3` and `crowd_eps_penalty_max` is the next step. Sun brightness (`par_scale`), voxel size
(`voxel_m`) and the overhang knots were already tunable rows.

## Review fixes (phase 1b audit findings)

Five confirmed findings, fixed on `voxel-phase1`. Code values win over registry values where they differ; old registry values are noted below.

| Finding | Fix | Where |
|---|---|---|
| Crowding `eps` never reached realised carbon | Each occupant's gross is now `eps · cell_assimilation(...)`, with `eps` from the voxel's total leaf density. The decisions and the booked carbon now see the same penalty. The ledger still closes (it books the same `gross_t`) | `grow_shared.rs` step |
| Config rows not read by the engine | `sun_min_alt_deg`, `sky_min_z`, `sky_directions`, `crown_cells_shell`, `crown_cells_slice` are now read (`DirConfig::with_floors`, `with_counts`, `RecruitParams::crown_shell/crown_slice`). `summer_strata_per_hour` is a new config row for the 3 per hour bins. Retired rows with no code behind them: `sun_directions` (old value 200; the summer count is month x strata), `sun_directions_spring` (old value 2; structural), `crown_cells_shell_hemlock` (old value 1; a cone has one shell). `sky_directions` range widened from 46-46 to 8-200 | `light/directions.rs`, `sim.rs` Settings, `grow.rs` GrowConfig, `recruit.rs`, `species.rs`, `registry.csv` |
| Behavioural constants with no registry row | New tuned rows `start_height_m` (code 1.37) and `domain_depth_m` (code 40). The mortality foliage mass (160 g m-2) is not a free constant: Settings always sets it from `lma` and `root_leaf_ratio`, so the 160 is only the hand-built default (doc updated) | `grow.rs`, `mortality.rs`, `registry.csv` |
| Overhang curve negative past the last knot | Extrapolation past the last knot is floored at 0 (a falling last segment reached about -45 at 2048 m2). Test added | `grow.rs` `OverhangCurve::eval` |
| `voxel_m` not checked against the 64 m block in Settings | Settings refuses a side that does not divide the block into at least 4 voxels, so the C1 engine returns an error instead of panicking mid-run. The grow path already did this | `sim.rs` Settings::from_params |

Tests: `tests/tunables.rs` now covers config rows as well as tuned rows. Every row that is read must change the output when set. `torus` and `tiling` are listed as documentation-only (structural). `crowd_eps_penalty_max` now changes the output, so it left the known-inert list. `domain_depth_m` and `stand_output_min_dbh_cm` are known-inert at the test horizon, with reasons in the test. New unit tests: crowding cuts realised gross in a dense voxel and leaves a lone tree unchanged (`grow_crowd.rs`); overhang floor; direction and geometry rows read and checked; voxel side must divide the block (Settings, both engines).

`cargo test --release`: all pass.

Open items (not fixed here):
- `tools/tuning/registry.py` already rejects many rows on HEAD (status values such as `[ph]`, `[ph] code default` and `unused by code`; empty pages on the `hd_*` rows). The fixes add rows that follow the existing style, so they fail the same check. The checker needs its own fix.
- `torus` and `tiling` config rows are documentation only.
- The run used a short test horizon. No DOE sweep or long run was done.
