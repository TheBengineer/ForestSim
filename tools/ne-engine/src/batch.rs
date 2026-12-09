//! Batch runner: many independent stands in parallel, with optional per-tree logging.
//!
//! Stands share no state, so each one is a unit of work. Workers pull stand indices from an
//! atomic counter, so uneven stand costs balance across threads. Results are stored by index,
//! so the output does not depend on the thread count.
//!
//! Layout: stands are placed on a 10-wide grid of blocks, so stand `id` has origin
//! `((id % 10) * side, (id / 10) * side)` ft, where `side` is the block side. A 100-stand batch
//! therefore tiles a 10 × 10 patch of blocks, which is what the 3D view renders.

use crate::constants::*;
use crate::generator::{block_side_ft, generate_seeded};
use crate::growth;
use crate::light::LightMode;
use crate::Summary;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// Stands per row of the batch layout.
pub const LAYOUT_COLUMNS: usize = 10;

/// One stand to grow: its generator inputs, site index and layout origin.
#[derive(Clone, Debug)]
pub struct StandSpec {
    pub id: usize,
    pub ba_target: f64,
    pub site_index: f64,
    pub mix: [f64; N_SPECIES],
    /// Origin of the stand's block, ft.
    pub origin: (f64, f64),
    /// Run with mortality (placeholder MWT; see constants).
    pub mortality: bool,
    /// Density-dependent mortality (placeholder SDI limit; see constants). Replaces `mortality`.
    pub densdep: bool,
    /// Shade-driven vigor, decline and death, with snags (see growth::vigor_cycle).
    pub vigor: bool,
    /// Seedling establishment from seed rain, germinated by forest-floor light (placeholder).
    pub establish: bool,
    /// Light layer: off, flat (plan overlap) or sun (shadows). Placeholder shade curve.
    pub light: LightMode,
    /// Torus wrap at block edges, for light distances.
    pub wrap: bool,
}

/// One tree at one logged year. Positions are absolute (block origin included), in ft.
#[derive(Clone, Debug)]
pub struct TreeRow {
    pub stand_id: usize,
    pub year: u32,
    pub tree_id: usize,
    pub species: &'static str,
    pub x: f64,
    pub y: f64,
    pub dbh: f64,
    pub height: f64,
    pub cr: Option<f64>,
    pub fcw: Option<f64>,
    /// Relative light driving growth (1 = full sun); `None` when the light layer is off.
    pub rel_light: Option<f64>,
    /// live, declining (vigor below VIGOR_DECLINE), or snag (standing dead, no crown).
    pub status: &'static str,
    pub vigor: f64,
    pub born: u32,
}

/// Summaries for one stand, plus its tree log when logging is on.
#[derive(Clone, Debug)]
pub struct StandResult {
    pub spec: StandSpec,
    pub rows: Vec<Summary>,
    pub trees: Vec<TreeRow>,
}

/// Deterministic grid: `n` stands cycling through BA targets (60..=80, step 2) and site indices
/// (50..=70, step 5), default mix, placed on the 10-wide block layout.
pub fn grid(n: usize) -> Vec<StandSpec> {
    let bas: Vec<f64> = (0..GRID_BA_COUNT).map(|k| GRID_BA_MIN + GRID_BA_STEP * k as f64).collect();
    let sis: Vec<f64> = (0..GRID_SI_COUNT).map(|k| GRID_SI_MIN + GRID_SI_STEP * k as f64).collect();
    let combos = bas.len() * sis.len();
    let side = block_side_ft();
    (0..n)
        .map(|i| {
            let c = i % combos;
            StandSpec {
                id: i,
                ba_target: bas[c / sis.len()],
                site_index: sis[c % sis.len()],
                mix: MIX_DEFAULT,
                origin: (
                    (i % LAYOUT_COLUMNS) as f64 * side,
                    (i / LAYOUT_COLUMNS) as f64 * side,
                ),
                mortality: false,
                densdep: false,
                vigor: false,
                establish: false,
                light: LightMode::Off,
                wrap: false,
            }
        })
        .collect()
}

/// Grow one stand: generate it (seeded by its id), run `years`, return summaries and, if
/// `log_trees`, a tree row for every tree at year 0 and at each cycle end.
pub fn run_one(spec: &StandSpec, years: u32, log_trees: bool) -> StandResult {
    // A target of zero or less is a pasture: no trees at year 0.
    let mut trees = if spec.ba_target > 0.0 {
        generate_seeded(spec.ba_target, &spec.mix, spec.id as u64, spec.origin)
    } else {
        Vec::new()
    };
    let mut log: Vec<TreeRow> = Vec::new();
    let row = |year: u32, t: &crate::Tree, status: &'static str, light: Option<f64>| TreeRow {
        stand_id: spec.id,
        year,
        tree_id: t.id,
        species: SPECIES[t.species].code,
        x: t.x,
        y: t.y,
        dbh: t.dbh,
        height: t.height,
        cr: t.cr,
        fcw: t.fcw,
        rel_light: light,
        status,
        vigor: t.vigor,
        born: t.born,
    };
    let opts = growth::Options {
        mortality: spec.mortality,
        densdep: spec.densdep,
        vigor: spec.vigor,
        establish: spec.establish,
        origin: spec.origin,
        light: spec.light,
        wrap: spec.wrap,
        seed: spec.id as u64,
    };
    let rows = if log_trees {
        growth::run_full(&mut trees, spec.site_index, years, opts, |year, ts, light, snags| {
            for (i, t) in ts.iter().enumerate() {
                let status = if t.vigor < VIGOR_DECLINE { "declining" } else { "live" };
                log.push(row(year, t, status, light.get(i).map(|l| l.growth)));
            }
            // snags cast no shade: they are logged with no crown and no light value
            for sn in snags {
                log.push(row(year, &sn.tree, "snag", None));
            }
        })
    } else {
        growth::run_full(&mut trees, spec.site_index, years, opts, |_, _, _, _| {})
    };
    StandResult { spec: spec.clone(), rows, trees: log }
}

/// Grow all stands on `threads` worker threads. Returns results in `specs` order.
pub fn run_batch(specs: &[StandSpec], years: u32, threads: usize, log_trees: bool) -> Vec<StandResult> {
    let threads = threads.max(1).min(specs.len().max(1));
    let next = AtomicUsize::new(0);
    let slots: Vec<Mutex<Option<StandResult>>> =
        (0..specs.len()).map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..threads {
            scope.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= specs.len() {
                    break;
                }
                let result = run_one(&specs[i], years, log_trees);
                *slots[i].lock().unwrap() = Some(result);
            });
        }
    });
    slots
        .into_iter()
        .map(|m| m.into_inner().unwrap().expect("every stand is run"))
        .collect()
}

/// Stand-level CSV: one row per stand per recorded year.
pub fn to_csv(results: &[StandResult]) -> String {
    let mut out = String::from(
        "stand_id,origin_x_ft,origin_y_ft,ba_target,site_index,year,tpa,ba,saw_ba,qmd,mean_ht,tpa5,mean_ht5,ba5,qmd5\n",
    );
    for r in results {
        for s in &r.rows {
            out.push_str(&format!(
                "{},{:.1},{:.1},{},{},{},{:.3},{:.4},{:.4},{:.4},{:.3},{:.3},{:.3},{:.4},{:.4}\n",
                r.spec.id, r.spec.origin.0, r.spec.origin.1, r.spec.ba_target, r.spec.site_index,
                s.year, s.tpa, s.ba, s.saw_ba, s.qmd, s.mean_ht, s.tpa5, s.mean_ht5, s.ba5, s.qmd5
            ));
        }
    }
    out
}

/// Tree-level CSV for animation: one row per tree per logged year. Empty crown fields mean the
/// species has no coefficients for that quantity.
pub fn trees_to_csv(results: &[StandResult]) -> String {
    let mut out = String::from(
        "stand_id,year,tree_id,species,x_ft,y_ft,dbh_in,height_ft,crown_ratio_pct,crown_width_ft,rel_light,status,vigor,born\n",
    );
    for r in results {
        for t in &r.trees {
            out.push_str(&format!(
                "{},{},{},{},{:.2},{:.2},{:.3},{:.2},{},{},{},{},{:.3},{}\n",
                t.stand_id, t.year, t.tree_id, t.species, t.x, t.y, t.dbh, t.height,
                t.cr.map(|v| format!("{v:.2}")).unwrap_or_default(),
                t.fcw.map(|v| format!("{v:.2}")).unwrap_or_default(),
                t.rel_light.map(|v| format!("{v:.4}")).unwrap_or_default(),
                t.status, t.vigor, t.born,
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thread_count_does_not_change_results() {
        let specs = grid(12);
        let one = run_batch(&specs, 20, 1, true);
        let four = run_batch(&specs, 20, 4, true);
        assert_eq!(to_csv(&one), to_csv(&four));
        assert_eq!(trees_to_csv(&one), trees_to_csv(&four));
    }

    #[test]
    fn grid_covers_ba_and_si_ranges() {
        let specs = grid(55);
        assert_eq!(specs.len(), 55);
        assert!(specs.iter().any(|s| s.ba_target == 60.0 && s.site_index == 50.0));
        assert!(specs.iter().any(|s| s.ba_target == 80.0 && s.site_index == 70.0));
    }

    #[test]
    fn logs_every_tree_at_every_cycle_inside_its_block() {
        let specs = grid(3);
        let res = run_batch(&specs, 30, 2, true);
        let side = block_side_ft();
        for r in &res {
            // logged years 0, 10, 20, 30; the same tree count in each (no mortality)
            let n0 = r.trees.iter().filter(|t| t.year == 0).count();
            assert!(n0 > 0, "stand {}", r.spec.id);
            for year in [0u32, 10, 20, 30] {
                let n = r.trees.iter().filter(|t| t.year == year).count();
                assert_eq!(n, n0, "stand {} year {}", r.spec.id, year);
            }
            assert_eq!(r.trees.len(), 4 * n0, "stand {}", r.spec.id);
            for t in &r.trees {
                assert!(t.x >= r.spec.origin.0 && t.x < r.spec.origin.0 + side);
                assert!(t.y >= r.spec.origin.1 && t.y < r.spec.origin.1 + side);
            }
        }
    }

    #[test]
    fn logged_trees_match_stand_summary() {
        let specs = grid(1);
        let r = &run_batch(&specs, 20, 1, true)[0];
        let ba_at = |year: u32| -> f64 {
            r.trees
                .iter()
                .filter(|t| t.year == year)
                .map(|t| crate::generator::ba_per_tree(t.dbh))
                .sum::<f64>()
                / ACRES
        };
        for s in &r.rows {
            assert!((ba_at(s.year) - s.ba).abs() < 1e-6, "year {}", s.year);
        }
    }

    #[test]
    fn mortality_off_by_default_and_on_removes_trees() {
        let mut off = grid(1);
        let on = {
            let mut s = off[0].clone();
            s.mortality = true;
            vec![s]
        };
        let off_res = run_batch(&off, 30, 1, true);
        let on_res = run_batch(&on, 30, 1, true);
        assert_eq!(off_res[0].trees.iter().filter(|t| t.year == 30).count(),
                   off_res[0].trees.iter().filter(|t| t.year == 0).count());
        let n0 = on_res[0].trees.iter().filter(|t| t.year == 0).count();
        let n30 = on_res[0].trees.iter().filter(|t| t.year == 30).count();
        assert!(n30 < n0, "mortality should remove trees: {n0} -> {n30}");
        // ids stay unique within a logged year and refer to the year-0 stems
        let mut ids: Vec<usize> = on_res[0].trees.iter().filter(|t| t.year == 30).map(|t| t.tree_id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n30);
        off.clear();
    }

    #[test]
    fn mortality_is_deterministic_across_threads() {
        let mut specs = grid(6);
        for s in specs.iter_mut() {
            s.mortality = true;
        }
        assert_eq!(
            trees_to_csv(&run_batch(&specs, 20, 1, true)),
            trees_to_csv(&run_batch(&specs, 20, 3, true))
        );
    }

    #[test]
    fn logging_off_gives_same_summaries() {
        let specs = grid(4);
        let on = run_batch(&specs, 30, 2, true);
        let off = run_batch(&specs, 30, 2, false);
        assert_eq!(to_csv(&on), to_csv(&off));
        assert!(off.iter().all(|r| r.trees.is_empty()));
    }
}
