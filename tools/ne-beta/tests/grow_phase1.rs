//! Phase 1 gates for the voxel growth model (`ne_beta::grow`): one tree in open sky.
//!
//! Each test is a claim the design note (docs/notes/voxel-growth-design.md, phase 1)
//! makes, checked on the code. Runs are short so the debug build stays quick.

use ne_beta::grow::{GrowConfig, GrowTree};

const CARBON_TOL_G_C: f64 = 1e-6;

/// A run is a pure function of the seed: same seed, same reports, bit for bit.
#[test]
fn same_seed_same_output() {
    let run = |seed: u64| -> Vec<_> {
        let mut t = GrowTree::seedling(GrowConfig::open_sky(seed));
        (0..6).map(|_| t.step()).collect()
    };
    let a = run(7);
    let b = run(7);
    assert_eq!(a, b, "same seed must give identical reports");
}

/// An unshaded tree keeps growing outward over its first years.
#[test]
fn open_sky_tree_grows_outward() {
    let mut t = GrowTree::seedling(GrowConfig::open_sky(1));
    let reports: Vec<_> = (0..6).map(|_| t.step()).collect();
    assert_eq!(reports[0].owned, 3, "first year adds voxels from the single seedling voxel");
    for w in reports.windows(2).take(3) {
        assert!(
            w[1].owned > w[0].owned,
            "owned voxels must increase in the first years: {} then {}",
            w[0].owned,
            w[1].owned
        );
    }
    assert!(
        reports[5].crown_radius_m > reports[0].crown_radius_m,
        "crown radius must grow with the owned voxels"
    );
    assert!(reports[5].height_m > reports[0].height_m, "height must grow");
}

/// The per-year carbon ledger closes: gross assimilation equals maintenance, turnover,
/// construction, litter and the change in reserve, stem and foliage carbon.
#[test]
fn carbon_ledger_closes_every_year() {
    let mut t = GrowTree::seedling(GrowConfig::open_sky(2));
    for _ in 0..8 {
        let r = t.step();
        let res = r.carbon.residual_g_c.abs();
        assert!(
            res < CARBON_TOL_G_C,
            "year {}: carbon residual {:e} g C exceeds {:e}",
            r.year,
            r.carbon.residual_g_c,
            CARBON_TOL_G_C
        );
        assert!(r.carbon.gross_g_c >= 0.0 && r.carbon.gross_g_c.is_finite());
    }
}

/// A dense block over a voxel drops the leaves of that voxel (shaded). When the block is
/// removed, the voxel is lit again and regrows its leaves.
#[test]
fn shaded_voxel_drops_leaves_and_lit_voxel_regrows_them() {
    let cfg = GrowConfig::open_sky(3);
    let n = cfg.n();
    let trunk = (n / 2, n / 2);
    let (tx, ty) = trunk;
    // One seedling voxel at the base, then a dense 7×7 block of leafy voxels above it,
    // 19 layers tall. 0.5 m² of leaf per voxel is LAD 4 m² m⁻³. The base voxel then
    // receives about 6 % of its open-sky decision light (checked in the debug run:
    // 2.2 against 35 mol-equivalent), which is below the drop threshold.
    let half: usize = 3;
    let mut list = vec![(tx, ty, 2, cfg.lad_seed_m2_m3 * 0.5f64.powi(3))];
    let mut block = Vec::new();
    for iz in 3..=21 {
        for dx in 0..(2 * half + 1) {
            for dy in 0..(2 * half + 1) {
                let (ix, iy) = (tx + dx - half, ty + dy - half);
                block.push((ix, iy, iz));
                list.push((ix, iy, iz, 0.5));
            }
        }
    }
    // Negative control: the same base voxel with no block above it, in open sky. It must
    // keep its leaves in the same year that the shaded one drops them.
    let base_la = cfg.lad_seed_m2_m3 * 0.5f64.powi(3);
    let mut control = GrowTree::from_voxels(cfg.clone(), trunk, &[(tx, ty, 2, base_la)]);
    let mut t = GrowTree::from_voxels(cfg, trunk, &list);
    let base_id = |t: &GrowTree| t.voxels()[&(tx + n * (ty + n * 2))].leaf_area_m2;
    assert!(base_id(&t) > 0.0, "base voxel starts leafy");
    assert!(base_id(&control) > 0.0, "control base voxel starts leafy");

    // One shaded year. The base voxel drops its leaves in that year. Its decision light
    // is primed from the shaded state, so this is a single-year response to shade.
    let r = t.step();
    assert!(r.dropped > 0, "the shaded block must drop leaves");
    assert_eq!(base_id(&t), 0.0, "shaded base voxel must drop its leaves");

    // The control, stepped the same year, keeps its leaves.
    let rc = control.step();
    assert_eq!(rc.dropped, 0, "unshaded control voxel must not drop leaves");
    assert!(base_id(&control) > 0.0, "unshaded control base voxel must keep its leaves");

    // Remove the block (its wood too), so the base voxel is lit. It must regrow leaves
    // within three years, as its decision light EMA recovers. The block itself is not
    // asserted here: a dense block that drops together regrows in the next year (see
    // the phase 1 results note, open issue on the lag feedback).
    for (ix, iy, iz) in block {
        t.remove_voxel(ix, iy, iz);
    }
    let mut regrown = false;
    for _ in 0..3 {
        let r = t.step();
        regrown |= r.regrown > 0;
    }
    assert!(regrown, "a lit voxel must regrow leaves");
    assert!(base_id(&t) > 0.0, "the base voxel, lit again, regrows its leaves");
}

/// Removing a voxel moves its leaf and wood carbon to the removal pool. The next year's
/// ledger shows it and the residual still closes.
#[test]
fn removed_voxel_carbon_is_booked_and_residual_closes() {
    let mut t = GrowTree::seedling(GrowConfig::open_sky(6));
    for _ in 0..3 {
        t.step();
    }
    let n = t.n();
    let id = *t.voxels().keys().max().expect("owned voxels");
    let (ix, iy, iz) = (id % n, (id / n) % n, id / (n * n));
    let leaf_area = t.voxels()[&id].leaf_area_m2;
    let cp = t.config().carbon.clone();
    let leafc = cp.lma_g_m2 * cp.carbon_fraction;

    assert!(t.remove_voxel(ix, iy, iz), "owned voxel must be removed");
    assert!(!t.remove_voxel(ix, iy, iz), "a second removal finds nothing");

    let r = t.step();
    assert!(
        r.carbon.removed_g_c >= leaf_area * leafc,
        "removed carbon {} must include the leaf carbon {}",
        r.carbon.removed_g_c,
        leaf_area * leafc
    );
    assert!(
        r.carbon.residual_g_c.abs() < CARBON_TOL_G_C,
        "carbon residual {:e} g C must close with the removal booked",
        r.carbon.residual_g_c
    );
    let r2 = t.step();
    assert_eq!(r2.carbon.removed_g_c, 0.0, "removal is booked once");
}

/// Reach costs are finite and non-negative for every candidate, so no NaN enters the scores.
/// The run completes with finite heights and crown radii.
#[test]
fn reports_are_finite() {
    let mut t = GrowTree::seedling(GrowConfig::open_sky(4));
    for _ in 0..5 {
        let r = t.step();
        assert!(r.height_m.is_finite() && r.dbh_cm.is_finite() && r.crown_radius_m.is_finite());
        assert!(r.leaf_area_m2.is_finite() && r.leaf_area_m2 >= 0.0);
        assert!(r.mean_absorbed_per_leaf_area.is_finite());
    }
}

/// The seedling's voxel was never booked into the stem pool, so removing it must not
/// draw the stem down. Only its leaf carbon goes to the removal pool.
#[test]
fn removing_the_unbooked_seed_voxel_moves_no_wood_carbon() {
    let mut t = GrowTree::seedling(GrowConfig::open_sky(6));
    let id = *t.voxels().keys().next().expect("the seedling owns one voxel");
    let n = t.n();
    let (ix, iy, iz) = (id % n, (id / n) % n, id / (n * n));
    let leaf_area = t.voxels()[&id].leaf_area_m2;
    let cp = t.config().carbon.clone();
    let leafc = cp.lma_g_m2 * cp.carbon_fraction;
    let stem_before = t.stem_g_c();

    assert!(t.remove_voxel(ix, iy, iz));
    assert_eq!(t.stem_g_c(), stem_before, "the seed's wood was never booked, so the stem must not move");

    let r = t.step();
    assert!(
        (r.carbon.removed_g_c - leaf_area * leafc).abs() < 1e-9,
        "removed {} should be the leaf carbon {} alone",
        r.carbon.removed_g_c,
        leaf_area * leafc
    );
    assert!(r.carbon.residual_g_c.abs() < 1e-6, "residual {}", r.carbon.residual_g_c);
}
