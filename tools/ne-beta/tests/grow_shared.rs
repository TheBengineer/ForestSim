//! Shared-voxel tests (phase 1b, `ne_beta::grow_shared`).

use ne_beta::grow::GrowConfig;
use ne_beta::grow_shared::{absorbed_total, share_absorbed, SharedGrid, SharedYearReport, TreeReport, LAD_MAX_M2_M3};
use ne_beta::light::directions::{sky_pass, summer_pass, DirConfig};

const V: f64 = 0.5;
const OMEGA: f64 = 0.8;

fn grid(seed: u64) -> SharedGrid {
    SharedGrid::new(GrowConfig::open_sky(seed))
}

/// Run the grid for `years` and collect the reports.
fn run(g: &mut SharedGrid, years: u32) -> Vec<SharedYearReport> {
    (0..years).map(|_| g.step()).collect()
}

#[test]
fn two_occupants_split_absorbed_light_in_proportion_to_leaves() {
    let (a_tot, shares) = share_absorbed(2.0, &[0.05, 0.15], V, OMEGA);
    assert!(a_tot > 0.0);
    assert!((shares[0] / shares[1] - 1.0 / 3.0).abs() < 1e-12, "ratio {}", shares[0] / shares[1]);
    assert!((shares.iter().sum::<f64>() - a_tot).abs() < 1e-12 * a_tot);
}

#[test]
fn three_occupants_lai_150_and_225_percent_share_the_grid_absorbed_light() {
    // Each occupant has LAI 0.5 (voxel LAI 150%) or 0.75 (voxel LAI 225%). Checks run on
    // the grid's own output: the voxel LAI, the absorbed total against one occupant with
    // the same leaf, equal thirds, and a total below the light incident on the footprint.
    let mut totals = Vec::new();
    for per_lai in [0.5f64, 0.75] {
        let per = per_lai * V * V;
        let mut g = grid(5);
        for _ in 0..3 {
            g.add_tree(64, 64, 2, per);
        }
        let dc = DirConfig::new(g.config().latitude_deg, g.config().par_scale, g.config().diffuse_share);
        let seed = g.config().seed;
        let incident: f64 = summer_pass(&dc, seed, 1)
            .iter()
            .chain(sky_pass(&dc, seed, 1).iter())
            .map(|d| d.weight)
            .sum();
        let r = g.step();
        let lai = 3.0 * per_lai;
        assert!((r.max_lai - lai).abs() < 1e-12, "voxel LAI {} vs {lai}", r.max_lai);

        let a_tot: f64 = r.trees.iter().map(|t| t.absorbed_mol).sum();
        assert!(a_tot > 0.0);
        for t in &r.trees {
            assert!((t.absorbed_mol / a_tot - 1.0 / 3.0).abs() < 1e-12, "tree {} share", t.tree);
        }
        assert!(a_tot < incident * V * V, "absorbed {a_tot} above incident {}", incident * V * V);

        let mut single = grid(5);
        single.add_tree(64, 64, 2, 3.0 * per);
        let r1 = single.step();
        assert!(
            (r1.trees[0].absorbed_mol - a_tot).abs() <= 1e-12 * a_tot,
            "one occupant with the same leaf absorbs {} vs {a_tot}",
            r1.trees[0].absorbed_mol
        );
        totals.push(a_tot);
    }
    assert!(totals[1] > totals[0], "more leaf must absorb more: {totals:?}");
}

#[test]
fn identical_trees_in_one_voxel_grow_alike_every_year() {
    // Gate S7 (the three-tree case of the shared-voxel example). Trees that start alike
    // must stay alike in every field but the tree index, so no tie-break favours a tree.
    let mut g = grid(21);
    let q = g.quantum_m2();
    for _ in 0..3 {
        g.add_tree(64, 64, 2, q);
    }
    let reports = run(&mut g, 8);
    for r in &reports {
        let first = TreeReport { tree: 0, ..r.trees[0].clone() };
        for t in &r.trees {
            assert_eq!(TreeReport { tree: 0, ..t.clone() }, first, "year {} tree {} differs", r.year, t.tree);
        }
    }
    let last = reports.last().expect("years");
    assert!(last.trees[0].owned > 1, "the trees must grow for the check to mean anything");
}

#[test]
fn zero_leaf_area_gives_zero_light_and_no_nan() {
    let (a_tot, shares) = share_absorbed(2.0, &[0.0, 0.0], V, OMEGA);
    assert_eq!(a_tot, 0.0);
    assert!(shares.iter().all(|s| *s == 0.0));
    assert_eq!(absorbed_total(2.0, 0.0, V, OMEGA), 0.0);
    assert!(absorbed_total(2.0, 1e-13, V, OMEGA).is_finite());
}

#[test]
fn leafless_occupants_in_a_grid_get_no_light_and_no_nan() {
    let mut g = grid(3);
    let a = g.add_tree(64, 64, 2, 0.0);
    let b = g.add_tree(64, 64, 2, 0.0);
    assert_ne!(a, b);
    // Year 1 starts with no leaf anywhere, so no light. Leaves regrow at the end of the
    // year (the decisions use the lagged light), so later years are not checked here.
    let r = g.step();
    for t in &r.trees {
        assert_eq!(t.absorbed_mol, 0.0, "tree {} got light with no leaves", t.tree);
        assert!(t.carbon.residual_g_c.is_finite());
    }
}

#[test]
fn identical_runs_give_identical_reports() {
    let build = |seed: u64| {
        let mut g = grid(seed);
        for i in 0..3 {
            g.add_tree(64 + i, 64, 2, 0.03125);
        }
        g.add_tree(66, 66, 2, 0.03125);
        g
    };
    let mut a = build(11);
    let mut b = build(11);
    let ra = run(&mut a, 6);
    let rb = run(&mut b, 6);
    assert_eq!(ra, rb);
}

#[test]
fn two_identical_occupants_of_one_voxel_receive_equal_light() {
    let mut g = grid(5);
    g.add_tree(64, 64, 2, 0.03125);
    g.add_tree(64, 64, 2, 0.03125);
    let r = g.step();
    let (a, b) = (r.trees[0].absorbed_mol, r.trees[1].absorbed_mol);
    assert!(a > 0.0);
    assert!((a - b).abs() <= 1e-12 * a, "{a} vs {b}");
}

#[test]
fn carbon_ledger_closes_with_several_occupants() {
    let mut g = grid(7);
    for _ in 0..3 {
        g.add_tree(64, 64, 2, 0.03125);
    }
    g.add_tree(67, 64, 2, 0.03125);
    g.add_tree(64, 67, 3, 0.0);
    for r in run(&mut g, 12) {
        assert!(r.max_share_err < 1e-9, "share error {}", r.max_share_err);
        for t in &r.trees {
            assert!(
                t.carbon.residual_g_c.abs() < 1e-6,
                "year {} tree {} residual {}",
                r.year,
                t.tree,
                t.carbon.residual_g_c
            );
        }
    }
}

#[test]
fn leaf_area_density_never_exceeds_the_cap_in_a_block() {
    // The cap binds in dense voxels (the hit counter is reported in the results note),
    // so this test asserts the invariant, not a zero hit count.
    let mut g = grid(9);
    for i in 0..5usize {
        for j in 0..5usize {
            g.add_tree(62 + 2 * i, 62 + 2 * j, 2, 0.03125);
        }
    }
    run(&mut g, 10);
    let cap = LAD_MAX_M2_M3 * V.powi(3);
    for vx in g.voxels().values() {
        assert!(vx.leaf_total() <= cap * (1.0 + 1e-9) + 1e-12, "voxel leaf {} above cap {}", vx.leaf_total(), cap);
        assert!(vx.occupants.len() <= ne_beta::grow_shared::MAX_OCCUPANTS);
    }
}

#[test]
fn a_tree_grows_outward_in_open_sky() {
    let mut g = grid(13);
    g.add_tree(64, 64, 2, 0.03125);
    let reports = run(&mut g, 3);
    let owned: Vec<usize> = reports.iter().map(|r| r.trees[0].owned).collect();
    assert!(owned[0] < owned[1] && owned[1] < owned[2], "owned {owned:?}");
}
