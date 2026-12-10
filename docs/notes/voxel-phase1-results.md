# Voxel growth, phase 1: results

Branch `voxel-phase1`. Spec: `docs/notes/voxel-growth-design.md`, phase 1 (one tree in open
sky). Code: `tools/ne-beta/src/grow.rs`, example `tools/ne-beta/examples/grow_single.rs`,
tests `tools/ne-beta/tests/grow_phase1.rs`.

Scope of this note: the single-tree model only. The stand loop (`sim.rs`) and the
`--light grow` CLI option are not wired (see open issues).

## Run: one seedling, open sky, 30 years

`cargo run --release --example grow_single -- --years 30 --seed 1`

Settings: sugar maple, 64 m torus, 0.5 m voxels, seed 1. Light from `light::directions`
(summer and sky passes, leaf-off spring is zero), PAR scale 3.5, diffuse share 0.3,
latitude 44°. Carbon from `carbon::CarbonParams::default()`. Clumping 0.8 (`sim::CLUMPING`).

```
year,height_m,dbh_cm,owned_voxels,crown_radius_m,leaf_area_m2,mean_absorbed_per_leaf_area,carbon_residual_g_c,leafy_voxels
1,1.500,2.500,3,0.750,0.0938,1612.8939,0.000e0,3
2,1.500,2.500,9,0.750,0.2812,1601.9258,0.000e0,9
3,2.000,3.333,28,0.957,0.8750,1589.9266,0.000e0,28
4,2.500,4.167,73,1.368,2.2812,1550.4779,0.000e0,73
5,3.000,5.000,142,1.831,4.4375,1518.1683,0.000e0,142
6,3.500,5.833,239,2.312,7.4688,1491.3797,1.137e-13,239
7,4.000,6.667,368,2.800,11.5000,1466.9357,-2.274e-13,368
8,4.500,7.500,533,3.291,16.6562,1444.1691,9.095e-13,533
9,5.000,8.333,738,3.786,23.0625,1422.4225,0.000e0,738
10,5.500,9.167,987,4.281,30.8438,1401.2389,0.000e0,987
11,6.000,10.000,1284,4.778,40.1250,1380.9921,0.000e0,1284
12,6.500,10.833,1633,5.275,51.0312,1361.1786,-1.819e-12,1633
13,7.000,11.667,2038,5.773,63.6875,1342.0704,7.276e-12,2038
14,7.500,12.500,2471,5.840,77.2188,1323.2864,0.000e0,2471
15,8.000,13.333,2932,5.951,91.6250,1303.6431,-7.276e-12,2932
16,8.500,14.167,3397,5.951,106.1562,1284.0938,0.000e0,3397
17,9.000,15.000,3850,5.951,120.3125,1264.3952,0.000e0,3850
18,9.500,15.833,4277,5.951,133.6562,1245.1973,0.000e0,4277
19,10.000,16.667,4698,5.951,146.8125,1226.2203,7.276e-12,4698
20,10.500,17.500,5119,5.951,159.9688,1208.2338,-2.910e-11,5119
21,11.000,18.333,5540,5.951,173.1250,1191.4876,1.455e-11,5540
22,11.500,19.167,5961,5.951,186.2812,1175.5808,-2.183e-11,5961
23,12.000,20.000,6382,5.951,199.4375,1160.8992,7.276e-12,6382
24,12.500,20.833,6803,5.951,212.5938,1147.2816,2.910e-11,6803
25,13.000,21.667,7224,5.951,225.7500,1134.5040,-2.910e-11,7224
26,13.500,22.500,7645,5.951,238.9062,1122.4724,0.000e0,7645
27,14.000,23.333,8066,5.951,252.0625,1111.4001,2.910e-11,8066
28,14.500,24.167,8487,5.951,265.2188,1100.9043,0.000e0,8487
29,15.000,25.000,8908,5.951,278.3750,1091.2526,1.455e-11,8908
30,15.500,25.833,9329,5.951,291.5312,1082.0947,-5.821e-11,9329
```

Column notes: `mean_absorbed_per_leaf_area` is mol PAR per m² of leaf per year, leaf-on passes.
`carbon_residual_g_c` is the year's ledger residual (float noise only).

## Gate check (phase 1)

The design gives the phase 1 gate as: "crown diameter and leaf area per voxel match the
light the voxels receive". No numeric tolerance is written in the design. The tolerances
below are proposals made in this note and are not in the design.

| Gate | Check | Result | Verdict |
|---|---|---|---|
| G1 crown diameter vs open-grown allometry | 2 × crown radius at 30 years = 11.90 m; FVS-NE allometric diameter at DBH 25.8 cm and H 15.5 m = 8.77 m. Ratio 1.36. Tolerance proposed ±25 %. | 1.36 | FAIL |
| G2 interior leaf area falls in open sky | Leafy voxels equal owned voxels in every year of the 30-year run (no leaves dropped). | 0 dropped | FAIL |
| G3 shading drops, lit regrows (mechanism) | Test `shaded_voxel_drops_leaves_and_lit_voxel_regrows_them`: base voxel under a 7×7×19 block loses leaves in one year; after block removal it regrows within 3 years. | Pass | PASS |
| G4 light vs leaf payback, per voxel | Leaves are kept where the light pays. Open sky: mean absorbed per leaf area 1082 mol m⁻² leaf yr⁻¹ at 30 years, far above the drop threshold (about 190 mol m⁻² leaf yr⁻¹ for these carbon parameters). So no voxel is shaded out. | Not shown by open sky | FAIL (see open issue 3) |
| G5 carbon ledger closes | Max |residual| over the 30-year run 5.8e-11 g C. Test tolerance 1e-6 g C per year. | 5.8e-11 | PASS |
| G6 determinism | Same seed, identical reports (test `same_seed_same_output`). | Identical | PASS |
| G7 unshaded tree grows outward | Owned voxels strictly increase over the first 3 years (test `open_sky_tree_grows_outward`). | 3 → 9 → 28 → 73 | PASS |
| G8 golden hash unchanged | Test `output::tests::golden_canonical_text_and_hash` (`cargo test --release --lib golden`). Golden FNV-1a-64 `GOLDEN_HASH` = `ce768d0d3954b6c1`, the hash of `tests/fixtures/manifest_golden.txt`. The model is a separate module, so this is unchanged. | Pass, hash `ce768d0d3954b6c1` | PASS |

Gate G1 fails: the crown is 36 % wider than the allometry at the same DBH. The lateral
reach constant `K_L` is a placeholder and the crown radius saturates at 5.95 m, where the
lateral term balances the seedling payback.

Gate G2 and G4 fail for the same reason: at the current light scale, a voxel in an open
crown is far above the drop threshold, so leaves are never shaded out. The model has no
interior leaf loss in open sky.

## Speed

Release build, 30 years, about 9300 owned voxels at the end: 71 s, roughly 2.4 s per
simulated year at the end. The cost is the per-candidate, per-direction ray march
(about 300 directions). Debug tests run in about 2 s in total.

## Open issues

1. `--light grow` is not wired. The model is a library module plus an example. `sim.rs`
   and `main.rs` are unchanged, so no existing light model or default run changes.
2. Placeholders, not calibrated: `H_MAX_PLACEHOLDER_M` 30 m (pending the site-index fit),
   `K_H_PLACEHOLDER` 10 g C m⁻¹, `K_L_PLACEHOLDER` 0.2 g C per (g C · m²). The lateral
   constant is not calibrated to the open-grown crown radius.
3. No interior leaf loss in open sky over 30 years. The light scale (absorbed light per
   leaf about 1000 mol m⁻² yr⁻¹) saturates photosynthesis, so the payback stays positive.
   The seedling LAD (0.25 m² m⁻³) gives a light extinction of 0.1 m⁻¹, which is weak for a
   mature crown. This needs a calibration pass before phase 2.
4. Feedback instability. A dense block (LAD 4, 7×7×19 leafy voxels over a base voxel, 932
   leafy voxels in all) drops about half its leafy voxels in year 1: 460 of 932 (49 %), because
   the decision light is primed from the shaded state. In year 2, all 460 regrow (regrown=460,
   dropped=3), since the one-year moving average (weight 0.5) responds quickly once shade is
   lost. Year 3 is near stable (regrown=3, dropped=0). The hysteresis band between drop and
   regrow is too narrow. Traced from `GrowTree::from_voxels` with the test block of
   `shaded_voxel_drops_leaves_and_lit_voxel_regrows_them`.
5. Leaves per new voxel use the fixed seedling LAD (`LAD_SEED_M2_M3`), not the existing
   leaf growth allocation as the spec asks. Carbon pays for them through the existing
   build and branch costs.
6. Carbon budget never binds in open sky: growth is limited by the candidate score, not by
   carbon (about 1000 new voxels a year at 30 years). The reach terms, not the budget,
   set the crown shape.
7. The stem pool is a bookkeeping pool. DBH comes from height at the species H:D. Stem
   maintenance is not charged. Roots appear only through the foliage build cost. The
   handover stem-mass bug (fixed 1000 g per metre) is not addressed here, as the design
   assigns it to phase 3.
8. No mortality, recruitment or competition. Single tree only.
9. Light model: first-order transfer with no scattering, on voxel samples with step
   v/2, starting one voxel out. It is not the C1 exact walk. It conserves light within
   each column but is not validated against C1.
10. Registry vs code (standing rule): clumping, registry row 0.8724 against the code
    default 0.8 (`sim::CLUMPING`). The code value 0.8 is used. The registry value is
    kept here as a note.
11. The torus assumption: the crown box clip assumes the crown does not wrap the 64 m torus.
    Crowns in phase 1 stay far below that. The light box is capped at `side/2 − v` per
    half-width, so a ray never samples a wrapped cell twice (test
    `grow::tests::optical_depth_at_the_lateral_cap_does_not_double_count`). A crown that
    reaches the cap is truncated there. No 30-year number changes.
12. Removed voxels: `remove_voxel` books their leaf and wood carbon to the removal pool
    (`CarbonLedger::removed_g_c`, in the next year's ledger). The year residual includes
    it (test `removed_voxel_carbon_is_booked_and_residual_closes`). Wood is the per-voxel
    branch cost, taken from the stem pool.
13. The shade test has a negative control: the same base voxel with no block keeps its
    leaves in the year the shaded one drops them.
