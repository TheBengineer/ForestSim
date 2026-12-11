//! One tree growing its own voxels in open sky (phase 1, `ne_beta::grow`).
//!
//! Usage: `cargo run --release --example grow_single -- [--years N] [--seed S]
//!        [--registry tools/tuning/registry.csv] [--set name=value]...`
//!
//! With `--registry`, the tunable values (`voxel_m`, `par_scale`, `overhang_knot_*`)
//! come from the registry, and each `--set` overrides one of them. Without it, the code
//! defaults are used. Prints one CSV row per year on stdout. A gate summary goes to stderr.

use ne_beta::alloc::{self, SUGAR_MAPLE_CW_CHECK};
use ne_beta::grow::{GrowConfig, GrowTree};
use ne_beta::params::{Params, Registry};
use ne_beta::sim::HOPKINS_INDEX;

fn main() {
    let mut years: u32 = 30;
    let mut seed: u64 = 1;
    let mut registry_path: Option<String> = None;
    let mut sets: Vec<String> = Vec::new();
    let args: Vec<String> = std::env::args().collect();
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--years" => {
                years = args.get(i + 1).and_then(|s| s.parse().ok()).expect("--years takes an integer");
                i += 2;
            }
            "--seed" => {
                seed = args.get(i + 1).and_then(|s| s.parse().ok()).expect("--seed takes an integer");
                i += 2;
            }
            "--registry" => {
                registry_path = Some(args.get(i + 1).expect("--registry takes a path").clone());
                i += 2;
            }
            "--set" => {
                sets.push(args.get(i + 1).expect("--set takes name=value").clone());
                i += 2;
            }
            other => panic!("unknown argument {other}"),
        }
    }

    let cfg = match registry_path {
        None => {
            assert!(sets.is_empty(), "--set needs --registry");
            GrowConfig::open_sky(seed)
        }
        Some(path) => {
            let reg_text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
            let registry = Registry::parse(&reg_text).unwrap_or_else(|e| panic!("{path}: {e}"));
            let text: String = sets.iter().map(|s| format!("{s}\n")).collect();
            let params = Params::parse(&text, &registry).unwrap_or_else(|e| panic!("--set: {e}"));
            GrowConfig::from_params(seed, &params).unwrap_or_else(|e| panic!("{e}"))
        }
    };
    let voxel_m = cfg.voxel_m;
    let mut tree = GrowTree::seedling(cfg);
    println!("year,height_m,dbh_cm,owned_voxels,crown_radius_m,leaf_area_m2,mean_absorbed_per_leaf_area,carbon_residual_g_c,leafy_voxels");
    let mut max_residual: f64 = 0.0;
    let mut last = None;
    for _ in 0..years {
        let r = tree.step();
        println!(
            "{},{:.3},{:.3},{},{:.3},{:.4},{:.4},{:.3e},{}",
            r.year,
            r.height_m,
            r.dbh_cm,
            r.owned,
            r.crown_radius_m,
            r.leaf_area_m2,
            r.mean_absorbed_per_leaf_area,
            r.carbon.residual_g_c,
            r.leafy
        );
        max_residual = max_residual.max(r.carbon.residual_g_c.abs());
        last = Some(r);
    }

    // Gate summary (stderr). Crown diameter against the open-grown allometry at the
    // final DBH, and the leaf payback check on the final state.
    if let Some(r) = last {
        let allo_r = alloc::crown_radius_m(&SUGAR_MAPLE_CW_CHECK, r.dbh_cm, r.height_m, r.crown_base_m, HOPKINS_INDEX);
        let ratio = if allo_r > 0.0 { 2.0 * r.crown_radius_m / (2.0 * allo_r) } else { f64::NAN };
        eprintln!("gate_summary year={} height_m={:.3} dbh_cm={:.3}", r.year, r.height_m, r.dbh_cm);
        eprintln!(
            "gate_crown_diameter voxel_m={:.3} allometric_radius_m={:.3} voxel_radius_m={:.3} ratio={:.3}",
            voxel_m,
            allo_r,
            r.crown_radius_m,
            ratio
        );
        eprintln!("gate_carbon max_abs_residual_g_c={:.3e}", max_residual);
    }
}
