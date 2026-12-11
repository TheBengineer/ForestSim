//! Multi-tenant voxels and the crowding leaf economy (phase 1b, `ne_beta::grow_shared`).

use ne_beta::grow::GrowConfig;
use ne_beta::grow_shared::{SharedGrid, SharedYearReport};

fn grid() -> SharedGrid {
    SharedGrid::new(GrowConfig::open_sky(1))
}

/// Leaf total of the centre column's voxel at height layer `iz`, m².
fn centre_total(g: &SharedGrid, iz: usize) -> f64 {
    let n = g.n();
    let id = n / 2 + n * (n / 2 + n * iz);
    g.voxels().get(&id).map(|v| v.leaf_total()).unwrap_or(0.0)
}

fn run(g: &mut SharedGrid, years: u32) -> Vec<SharedYearReport> {
    (0..years).map(|_| g.step()).collect()
}

#[test]
fn no_voxel_chatters_with_period_two_after_the_transient() {
    // Three occupants in the centre voxel. After 15 years the centre total must not
    // alternate up and down every year for six years running (period-2 cycle).
    let mut g = grid();
    for _ in 0..3 {
        let q = g.quantum_m2();
        g.add_tree(32, 32, 2, q);
    }
    let series: Vec<f64> = (0..30)
        .map(|_| {
            g.step();
            centre_total(&g, 2)
        })
        .collect();
    let d: Vec<f64> = series.windows(2).map(|w| w[1] - w[0]).collect();
    let mut run_len = 0usize;
    let mut worst = 0usize;
    for i in 15..d.len() - 1 {
        let alt = d[i].abs() > 1e-9 && d[i + 1].abs() > 1e-9 && d[i] * d[i + 1] < 0.0;
        run_len = if alt { run_len + 1 } else { 0 };
        worst = worst.max(run_len);
    }
    assert!(worst < 6, "period-2 alternation for {worst} years running");
}

/// The crowding factor scales the realised gross carbon of a dense voxel. A lone tree in
/// an uncrowded voxel is unaffected by the penalty.
#[test]
fn crowding_penalty_reduces_the_realised_gross_of_a_dense_voxel() {
    let gross = |eps_max: f64, crowns: usize| {
        let mut cfg = GrowConfig::open_sky(1);
        cfg.crowd.eps_penalty_max = eps_max;
        let mut g = SharedGrid::new(cfg);
        let q = g.quantum_m2();
        g.add_tree(32, 32, 2, q);
        for _ in 0..crowns {
            g.add_tree(32, 32, 2, 0.4);
        }
        let r = g.step();
        r.trees.iter().map(|t| t.carbon.gross_g_c).sum::<f64>()
    };
    // Six extra crowns put the voxel far above the packing limit (LAD well over 6 m2 m-3).
    let (open, dense) = (gross(0.0, 6), gross(0.9, 6));
    assert!(dense < open, "penalty must cut gross: {dense} against {open}");
    assert!(dense > 0.0, "the penalty is a loss, not a sign change");
    assert_eq!(gross(0.0, 0), gross(0.9, 0), "one tree in its own voxel is not crowded");
}

#[test]
fn carbon_ledger_closes_to_a_relative_1e9_for_every_tree_every_year() {
    let mut g = grid();
    let q = g.quantum_m2();
    for i in 0..5usize {
        g.add_tree(30 + 2 * i, 32, 2, q);
    }
    for r in run(&mut g, 15) {
        for t in &r.trees {
            let scale = t.carbon.gross_g_c.abs().max(1.0);
            assert!(
                t.carbon.residual_g_c.abs() <= 1e-9 * scale,
                "year {} tree {}: residual {} against scale {}",
                r.year,
                t.tree,
                t.carbon.residual_g_c,
                scale
            );
        }
    }
}

#[test]
fn permuting_tree_order_gives_the_same_voxels_and_per_tree_leaves() {
    // Four distinct seedlings, added in two orders. Each seedling must end with the same
    // leaf area and the same voxels in both runs. Totals agree to 1e-9 relative (float
    // sum order differs with the occupant order inside a voxel).
    let spec = [(30usize, 32usize, 2usize, 0.10f64), (31, 32, 2, 0.05), (32, 32, 2, 0.20), (33, 32, 2, 0.02)];
    let run_order = |order: &[usize]| {
        let mut g = grid();
        for &k in order {
            let (x, y, z, a) = spec[k];
            g.add_tree(x, y, z, a);
        }
        // add_tree gives tree index = position in `order`; map back to the spec index.
        let mut pos_of = vec![0usize; spec.len()];
        for (pos, &k) in order.iter().enumerate() {
            pos_of[k] = pos;
        }
        run(&mut g, 12);
        let totals: Vec<(usize, f64)> = g.voxels().iter().map(|(&id, v)| (id, v.leaf_total())).collect();
        let per_tree: Vec<f64> = (0..spec.len())
            .map(|k| {
                g.voxels()
                    .values()
                    .flat_map(|v| v.occupants.iter())
                    .filter(|o| o.tree == pos_of[k])
                    .map(|o| o.leaf_area_m2)
                    .sum()
            })
            .collect();
        (totals, per_tree)
    };
    let (ta, pa) = run_order(&[0, 1, 2, 3]);
    let (tb, pb) = run_order(&[3, 2, 1, 0]);
    assert_eq!(ta.len(), tb.len(), "same voxels occupied");
    for ((ia, va), (ib, vb)) in ta.iter().zip(tb.iter()) {
        assert_eq!(ia, ib);
        assert!((va - vb).abs() <= 1e-9 * va.abs().max(1e-12), "voxel {ia}: {va} vs {vb}");
    }
    for k in 0..spec.len() {
        assert!((pa[k] - pb[k]).abs() <= 1e-9 * pa[k].abs().max(1e-12), "tree {k}: {} vs {}", pa[k], pb[k]);
    }
}
