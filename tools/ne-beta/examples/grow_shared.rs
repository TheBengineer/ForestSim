//! Shared-voxel growth (phase 1b, `ne_beta::grow_shared`).
//!
//! Usage: `cargo run --release --example grow_shared -- [--mode three|two|block] [--years N] [--seed S]`
//!
//! Modes:
//! - `three`: three seedlings in one voxel at the torus centre (height 1.5 m).
//! - `one`: one seedling in one voxel (the single-occupant reduction).
//! - `two`: two seedlings in one voxel.
//! - `block`: a 5 × 5 grid of seedlings at 1 m spacing around the centre.
//!
//! Prints one CSV row per tree per year on stdout. A stand summary and the gate checks
//! go to stderr.

use ne_beta::grow::GrowConfig;
use ne_beta::grow_shared::{SharedGrid, LAD_MAX_M2_M3};

fn main() {
    let mut mode = String::from("three");
    let mut years: u32 = 30;
    let mut seed: u64 = 1;
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" => {
                mode = args.get(i + 1).expect("--mode takes a value").clone();
                i += 2;
            }
            "--years" => {
                years = args.get(i + 1).and_then(|s| s.parse().ok()).expect("--years takes an integer");
                i += 2;
            }
            "--seed" => {
                seed = args.get(i + 1).and_then(|s| s.parse().ok()).expect("--seed takes an integer");
                i += 2;
            }
            other => panic!("unknown argument {other}"),
        }
    }

    let cfg = GrowConfig::open_sky(seed);
    let n = cfg.n();
    let c = n / 2;
    let v = cfg.voxel_m;
    let mut g = SharedGrid::new(cfg);
    let q = g.quantum_m2();
    // Seedlings start in the voxel at 1.37 m (the handover height), as in `grow_single`.
    let iz = 2usize;
    match mode.as_str() {
        "three" => {
            for _ in 0..3 {
                g.add_tree(c, c, iz, q);
            }
        }
        "one" => {
            g.add_tree(c, c, iz, q);
        }
        "two" => {
            for _ in 0..2 {
                g.add_tree(c, c, iz, q);
            }
        }
        "block" => {
            for i in 0..5usize {
                for j in 0..5usize {
                    g.add_tree(c - 4 + 2 * i, c - 4 + 2 * j, iz, q);
                }
            }
        }
        other => panic!("unknown mode {other} (three, two or block)"),
    }

    println!("year,tree,height_m,dbh_cm,owned_voxels,leafy_voxels,leaf_area_m2,crown_radius_m,absorbed_mol,grown,added,dropped,carbon_residual_g_c");
    let mut max_residual: f64 = 0.0;
    let mut max_share_err: f64 = 0.0;
    let mut last = None;
    for _ in 0..years {
        let r = g.step();
        for t in &r.trees {
            println!(
                "{},{},{:.3},{:.3},{},{},{:.4},{:.3},{:.4},{},{},{},{:.3e}",
                r.year,
                t.tree,
                t.height_m,
                t.dbh_cm,
                t.owned,
                t.leafy,
                t.leaf_area_m2,
                t.crown_radius_m,
                t.absorbed_mol,
                t.grown,
                t.added,
                t.dropped,
                t.carbon.residual_g_c
            );
            max_residual = max_residual.max(t.carbon.residual_g_c.abs());
        }
        max_share_err = max_share_err.max(r.max_share_err);
        last = Some(r);
    }

    if let Some(r) = last {
        let leaf: f64 = r.trees.iter().map(|t| t.leaf_area_m2).sum();
        let tallest = r.trees.iter().map(|t| t.height_m).fold(0.0, f64::max);
        eprintln!("summary mode={mode} year={} trees={} tallest_m={tallest:.3} total_leaf_m2={leaf:.3}", r.year, r.trees.len());
        eprintln!(
            "summary shared_voxels={} max_occupants={} max_lai_m2_m2={:.3} lad_max_m2_m3={LAD_MAX_M2_M3} lad_cap_hits={} pack_refusals={} lad_pack_m2_m3={}",
            r.shared_voxels, r.max_occupants, r.max_lai, r.lad_cap_hits, r.pack_refusals, g.config().crowd.lad_pack_m2_m3
        );
        eprintln!("gate_carbon max_abs_residual_g_c={max_residual:.3e}");
        eprintln!("gate_share max_rel_err={max_share_err:.3e} (tolerance 1e-9)");
        eprintln!("gate_voxel_m={v}");
    }
}
