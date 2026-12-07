//! Growth cycle: port of `ne_stand_sim.py` (diameter, height, crown ratio). Light and mortality
//! are not implemented. Each tree depends only on stand-level reductions (BA, BAL, RELHT
//! top-40 mean), which are computed once per cycle, so trees update independently.

use crate::constants::*;
use crate::generator::{crown_ratio_pct, crown_width_ft, ba_per_tree};
use crate::generator::Rng;
use crate::generator::block_side_ft;
use crate::light::{growth_multiplier, relative_light, CrownLight, LightMode};
use crate::{Summary, Tree};

/// Run options. Mortality is off by default; MWT is a placeholder (see constants).
#[derive(Clone, Copy, Debug)]
pub struct Options {
    pub mortality: bool,
    /// Light layer: scales diameter growth by the species' shade multiplier (placeholder curve).
    pub light: LightMode,
    /// Torus wrap at the block edges (for light distances).
    pub wrap: bool,
    /// Seed for mortality draws; the batch runner passes the stand id.
    pub seed: u64,
}

impl Default for Options {
    fn default() -> Self {
        Options { mortality: false, light: LightMode::Off, wrap: false, seed: 0 }
    }
}

/// Annual mortality probability for one tree: MR(RELHT) * (1 - MWT) * scale, clamped to [0, 1].
pub fn annual_mortality(species: usize, relht: f64) -> f64 {
    let (a, b, c) = MORT_MR;
    let mr = a + b * relht + c * relht * relht * relht;
    (mr * (1.0 - MWT_PLACEHOLDER[species]) * MORT_SCALE).clamp(0.0, 1.0)
}

/// Remove trees that die during a cycle of `years`. Deterministic for a given RNG state.
pub fn mortality_cycle(trees: &mut Vec<Tree>, years: u32, rng: &mut Rng) {
    let relhts = relht_per_tree(trees);
    let mut keep = Vec::with_capacity(trees.len());
    for (t, relht) in trees.drain(..).zip(relhts) {
        let p_yr = annual_mortality(t.species, relht);
        let p_cycle = 1.0 - (1.0 - p_yr).powi(years as i32);
        if rng.unit() >= p_cycle {
            keep.push(t);
        }
    }
    *trees = keep;
}

pub fn stand_ba_per_acre(trees: &[Tree]) -> f64 {
    trees.iter().map(|t| ba_per_tree(t.dbh)).sum::<f64>() / ACRES
}

/// Basal area per acre of trees with DBH > own DBH + offset, for each tree.
pub fn bal_per_tree(trees: &[Tree]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..trees.len()).collect();
    order.sort_by(|&a, &b| trees[a].dbh.partial_cmp(&trees[b].dbh).unwrap());
    let dbhs: Vec<f64> = order.iter().map(|&i| trees[i].dbh).collect();
    let mut suffix = vec![0.0f64; order.len() + 1];
    for j in (0..order.len()).rev() {
        suffix[j] = suffix[j + 1] + ba_per_tree(dbhs[j]);
    }
    let mut out = vec![0.0f64; trees.len()];
    for &i in order.iter() {
        let thresh = trees[i].dbh + BAL_CLASS_OFFSET_IN;
        // bisect_right: first index with dbh > thresh
        let j = dbhs.partition_point(|&x| x <= thresh);
        out[i] = suffix[j] / ACRES;
    }
    out
}

/// RELHT = height / mean height of the 40 largest trees per acre (40 * ACRES in the block).
pub fn relht_per_tree(trees: &[Tree]) -> Vec<f64> {
    let n_top = trees.len().min((40.0 * ACRES) as usize);
    let mut idx: Vec<usize> = (0..trees.len()).collect();
    idx.sort_by(|&a, &b| trees[b].dbh.partial_cmp(&trees[a].dbh).unwrap());
    let mean_top: f64 =
        idx[..n_top].iter().map(|&i| trees[i].height).sum::<f64>() / n_top as f64;
    trees.iter().map(|t| t.height / mean_top).collect()
}

pub fn potbag(s: usize, dbh: f64, si: f64) -> f64 {
    let (b1, b2, _) = SPECIES[s].dg;
    b1 * si * (1.0 - (-b2 * dbh).exp()) * POTBAG_FACTOR
}

pub fn gmod(s: usize, bal: f64) -> f64 {
    let (_, _, b3) = SPECIES[s].dg;
    GMOD_FLOOR.max((-b3 * bal).exp())
}

/// Carmean height curve, HT = b1 * SI^b2 * (1 - exp(b3 A))^(b4 SI^b5), b6 = 0.
pub fn carmean_ht(s: usize, age: f64, si: f64) -> f64 {
    let (b1, b2, b3, b4, b5) = SPECIES[s].hg;
    let base = b1 * si.powf(b2);
    let expo = b4 * si.powf(b5);
    let frac = 1.0 - (b3 * age).exp();
    if frac <= 0.0 {
        return 0.0;
    }
    base * frac.powf(expo)
}

/// Invert the Carmean curve by bisection (HT increases with age), as in the Python reference.
pub fn age_from_height(s: usize, ht: f64, si: f64) -> f64 {
    let (mut lo, mut hi) = (1.0f64, 400.0f64);
    if carmean_ht(s, hi, si) < ht {
        return hi;
    }
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if carmean_ht(s, mid, si) < ht {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    0.5 * (lo + hi)
}

/// Advance the stand by one cycle of `years`. Mutates `trees` in place.
pub fn cycle_growth(trees: &mut Vec<Tree>, si: f64, years: u32, mult: Option<&[f64]>) {
    let ba_stand = stand_ba_per_acre(trees);
    let bals = bal_per_tree(trees);
    let relhts = relht_per_tree(trees);
    let yrs = years as f64;
    for (i, t) in trees.iter_mut().enumerate() {
        let s = t.species;
        let g = gmod(s, bals[i]) * mult.map_or(1.0, |m| m[i]);
        // height: potential 10-year change in the curve, scaled by PHMOD
        let age0 = age_from_height(s, t.height, si);
        let pot_h = carmean_ht(s, age0 + yrs, si) - carmean_ht(s, age0, si);
        let g_bal = gmod(s, bals[i]);
        let phmod = (1.0 - (1.0 - g_bal) * (1.0 - relhts[i])) * PHMOD_FACTOR;
        t.height += pot_h * phmod;
        // diameter: annual basal-area growth (ft2/yr), BAL and stand BA fixed for the cycle
        let mut ba = ba_per_tree(t.dbh);
        for _ in 0..years {
            let dbh = (ba / BA_PER_IN2).sqrt();
            ba += potbag(s, dbh, si) * g;
        }
        t.dbh = (ba / BA_PER_IN2).sqrt();
        // crown ratio and width, change capped per year
        if let Some(old) = t.cr {
            if let Some(new) = crown_ratio_pct(s, t.dbh, ba_stand) {
                let cap = CR_CHANGE_CAP_PER_YEAR * yrs;
                let cr = old + (new - old).clamp(-cap, cap);
                t.cr = Some(cr);
                t.fcw = crown_width_ft(s, t.dbh, cr, HOPKINS_INDEX);
            }
        }
    }
}

pub fn summary(trees: &[Tree], year: u32) -> Summary {
    let n = trees.len() as f64 / ACRES;
    let ba = stand_ba_per_acre(trees);
    let saw = trees
        .iter()
        .filter(|t| t.dbh > SAWTIMBER_MIN_DBH)
        .map(|t| ba_per_tree(t.dbh))
        .sum::<f64>()
        / ACRES;
    let qmd = if n > 0.0 { (ba / (n * BA_PER_IN2)).sqrt() } else { 0.0 };
    let mean_ht = trees.iter().map(|t| t.height).sum::<f64>() / trees.len() as f64;
    Summary { year, tpa: n, ba, saw_ba: saw, qmd, mean_ht }
}

/// Run `years` in cycles of `CYCLE_YEARS`, returning a summary at year 0 and each cycle end.
pub fn run(trees: &mut Vec<Tree>, si: f64, years: u32) -> Vec<Summary> {
    run_with_callback(trees, si, years, |_, _, _| {})
}

/// As `run`, and calls `on_cycle(year, trees)` at year 0 and at the end of every cycle, so a
/// caller can log tree state. Tree state is the cycle-end state; growth is not interpolated.
pub fn run_with_callback<F: FnMut(u32, &[Tree], &[CrownLight])>(
    trees: &mut Vec<Tree>,
    si: f64,
    years: u32,
    on_cycle: F,
) -> Vec<Summary> {
    run_full(trees, si, years, Options::default(), on_cycle)
}

/// Full run: each cycle, light (if on) at cycle start scales diameter growth; growth; then
/// mortality (if on). Calls `on_cycle(year, trees, light)` at year 0 and each cycle end, with light
/// recomputed at that state (empty when the light layer is off).
pub fn run_full<F: FnMut(u32, &[Tree], &[CrownLight])>(
    trees: &mut Vec<Tree>,
    si: f64,
    years: u32,
    opts: Options,
    mut on_cycle: F,
) -> Vec<Summary> {
    let mut rows = vec![summary(trees, 0)];
    let wrap_len = if opts.wrap { Some(block_side_ft() * 0.3048) } else { None };
    let light_now = |t: &[Tree]| relative_light(t, opts.light, wrap_len);
    on_cycle(0, trees, &light_now(trees));
    let mut rng = Rng::new(opts.seed ^ 0x5DEE_CE66_D1CE_4E5B);
    let mut y = 0;
    while y < years {
        let step = CYCLE_YEARS.min(years - y);
        let lights = relative_light(trees, opts.light, wrap_len);
        let mult: Option<Vec<f64>> = if lights.is_empty() {
            None
        } else {
            Some(
                lights
                    .iter()
                    .zip(trees.iter())
                    .map(|(l, t)| growth_multiplier(t.species, l.growth))
                    .collect(),
            )
        };
        cycle_growth(trees, si, step, mult.as_deref());
        if opts.mortality {
            mortality_cycle(trees, step, &mut rng);
        }
        y += step;
        rows.push(summary(trees, y));
        on_cycle(y, trees, &light_now(trees));
    }
    rows
}
