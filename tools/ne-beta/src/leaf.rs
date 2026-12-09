//! Lagged foliage and carry-over (T21; SPEC §5, §12 item 3).
//!
//! Foliage in year t is set from the light of year t−1 (preformed buds). For
//! each crown cell the module computes a payback Π in g C:
//!
//! `Π = lifespan × (Σ_pass A_pass − maintenance) − construction`
//!
//! where `A_pass` is the cell's gross photosynthesis from the carbon module.
//! Rules:
//!
//! - A cell that carries foliage keeps it only if `Π ≥ 0`.
//! - An empty cell re-foliates only if `Π ≥ c_br · LA`, with `c_br` the branch
//!   construction carbon per m² of leaf (`carbon::branch_cost_g_c_per_m2`).
//!   That gap is the hysteresis band between dropping and regrowing.
//! - No regrowth below the crown base. Slices below the lowest foliated slice
//!   stay empty. The crown base only rises, and it moves only when the lowest
//!   foliated slice moves up (no epicormic sprouting in v1).
//!
//! Light is per pass (`Tree.lagged_light` is `PerPass`). The caller supplies the
//! decision light per cell: for a cell with foliage, last year's absorbed light;
//! for an empty cell, the light the cell would receive if foliated. The hysteresis
//! band does not stop flip-flop by itself: a cell that clears the regrow
//! threshold in a bright year but fails the keep threshold in a dark year will
//! oscillate on raw light. A dark year that empties the whole crown is also
//! permanent, because an empty crown has no lowest slice to regrow from. The
//! caller should therefore pass a multi-year mean of the light (see the
//! alternating-light tests).
//!
//! Units: carbon g C; light FSE m² per pass; leaf area m²; heights m.

use crate::carbon::{self, CarbonEnv, CarbonParams};
use crate::light::{Pass, PerPass};
use crate::state::Tree;

/// Leaf economics parameters for this module.
#[derive(Clone, Debug, PartialEq)]
pub struct LeafParams {
    /// Leaf lifespan over which the payback is taken, years. 1.0 for deciduous
    /// foliage. `[ph]`
    pub lifespan_yr: f64,
}

impl Default for LeafParams {
    fn default() -> Self {
        LeafParams { lifespan_yr: 1.0 }
    }
}

/// Payback Π, g C, of `la_m2` of foliage that receives `absorbed` FSE m² per pass.
pub fn payback_g_c(
    absorbed: &PerPass<f64>,
    la_m2: f64,
    cp: &CarbonParams,
    lp: &LeafParams,
    env: &CarbonEnv,
) -> f64 {
    let gain: f64 = Pass::ALL
        .iter()
        .map(|&pass| carbon::cell_assimilation(*absorbed.get(pass), la_m2, pass, cp, env))
        .sum();
    let maint = la_m2 * carbon::foliage_maint_g_c_per_m2_yr(cp);
    let build = la_m2 * carbon::foliage_build_g_c_per_m2(cp);
    lp.lifespan_yr * (gain - maint) - build
}

/// Summary of one year of carry-over.
#[derive(Clone, Debug, PartialEq)]
pub struct FoliageReport {
    /// Cells that carried foliage and kept it.
    pub kept: usize,
    /// Cells that carried foliage and dropped it (Π < 0).
    pub dropped: usize,
    /// Empty cells that re-foliated (Π ≥ c_br · LA, at or above the crown base).
    pub regrown: usize,
    /// Crown base before the update, m.
    pub crown_base_before_m: f64,
    /// Crown base after the update, m. Never below `crown_base_before_m`.
    pub crown_base_after_m: f64,
}

/// Slice index of a cell in the shell-major layout (`index = shell × n_slice + slice`).
fn slice_of(cell: usize, n_slice: usize) -> usize {
    cell % n_slice
}

/// Lowest slice index that carries foliage in any shell, if any.
fn lowest_occupied(la: &[f64], n_slice: usize) -> Option<usize> {
    la.iter()
        .enumerate()
        .filter(|(_, &a)| a > 0.0)
        .map(|(i, _)| slice_of(i, n_slice))
        .min()
}

/// Height of the bottom of slice `s`, m. Slices divide `[crown_base, height]` equally.
pub fn slice_bottom_m(crown_base_m: f64, height_m: f64, s: usize, n_slice: usize) -> f64 {
    crown_base_m + (height_m - crown_base_m) * s as f64 / n_slice as f64
}

/// Apply one year of carry-over to `tree`'s crown cells and crown base.
///
/// - `decision_light`: per pass, per cell, absorbed FSE m² used for Π (length `n_cells`).
/// - `candidate_la_m2`: per cell, the leaf area an empty cell would carry if
///   re-foliated (length `n_cells`). Ignored for occupied cells.
///
/// Updates `tree.cells.leaf_area_m2` and `tree.crown_base_m`. Does not touch
/// `tree.lagged_light`, which the annual loop owns.
///
/// Panics if any slice has the wrong length.
pub fn update_foliage(
    tree: &mut Tree,
    decision_light: &PerPass<Vec<f64>>,
    candidate_la_m2: &[f64],
    cp: &CarbonParams,
    lp: &LeafParams,
    env: &CarbonEnv,
) -> FoliageReport {
    let n = tree.cells.n_cells();
    let n_slice = tree.cells.n_slice as usize;
    assert!(
        decision_light.spring.len() == n
            && decision_light.summer.len() == n
            && decision_light.sky.len() == n
            && candidate_la_m2.len() == n,
        "decision light and candidate leaf area must have one value per crown cell"
    );

    let cb_before = tree.crown_base_m;
    let height = tree.height_m;
    let lowest_before = lowest_occupied(&tree.cells.leaf_area_m2, n_slice);
    let branch = carbon::branch_cost_g_c_per_m2(cp);

    let mut new_la = tree.cells.leaf_area_m2.clone();
    let (mut kept, mut dropped, mut regrown) = (0usize, 0usize, 0usize);
    for i in 0..n {
        let absorbed = PerPass {
            spring: decision_light.spring[i],
            summer: decision_light.summer[i],
            sky: decision_light.sky[i],
        };
        let la_now = tree.cells.leaf_area_m2[i];
        if la_now > 0.0 {
            if payback_g_c(&absorbed, la_now, cp, lp, env) >= 0.0 {
                kept += 1;
            } else {
                new_la[i] = 0.0;
                dropped += 1;
            }
        } else if let Some(l0) = lowest_before {
            // Empty cells below the lowest foliated slice are below the crown base.
            let cand = candidate_la_m2[i];
            if cand > 0.0
                && slice_of(i, n_slice) >= l0
                && payback_g_c(&absorbed, cand, cp, lp, env) >= branch * cand
            {
                new_la[i] = cand;
                regrown += 1;
            }
        }
    }
    tree.cells.leaf_area_m2 = new_la;

    // The crown base moves only when the lowest foliated slice moves up. Foliage
    // never regrows below the previous lowest slice, so the new lowest is never lower.
    let cb_after = match (lowest_before, lowest_occupied(&tree.cells.leaf_area_m2, n_slice)) {
        (_, None) => height,
        (Some(l0), Some(l1)) if l1 > l0 => {
            cb_before.max(slice_bottom_m(cb_before, height, l1, n_slice))
        }
        _ => cb_before,
    };
    tree.crown_base_m = cb_after.min(height);

    FoliageReport {
        kept,
        dropped,
        regrown,
        crown_base_before_m: cb_before,
        crown_base_after_m: tree.crown_base_m,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::Species;
    use crate::state::CrownCells;

    const CAND_LA: f64 = 2.0;

    fn tree_full(la_per_cell: f64) -> Tree {
        let mut cells = CrownCells::for_species(Species::SugarMaple);
        let n = cells.n_cells();
        for i in 0..n {
            cells.leaf_area_m2[i] = la_per_cell;
            cells.k_per_m[i] = 0.5;
        }
        Tree {
            id: 1,
            species: Species::SugarMaple,
            x_m: 10.0,
            y_m: 10.0,
            crown_offset_m: [0.0, 0.0],
            height_m: 12.0,
            crown_base_m: 4.0,
            dbh_cm: 15.0,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: 300.0,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    /// Decision light for a cell in slice `s`: `frac[s]` of the candidate leaf area,
    /// in every pass. Cell-independent except through its slice.
    fn light_from_frac(frac: &[f64; 4], n_slice: usize, n_cells: usize) -> PerPass<Vec<f64>> {
        let v: Vec<f64> = (0..n_cells).map(|i| CAND_LA * frac[slice_of(i, n_slice)]).collect();
        PerPass { spring: v.clone(), summer: v.clone(), sky: v }
    }

    fn occupancy(t: &Tree) -> Vec<bool> {
        t.cells.leaf_area_m2.iter().map(|&a| a > 0.0).collect()
    }

    fn cand(n: usize) -> Vec<f64> {
        vec![CAND_LA; n]
    }

    #[test]
    fn payback_sign_follows_light() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let dark = PerPass { spring: 0.0, summer: 0.0, sky: 0.0 };
        let bright = PerPass { spring: 0.5, summer: 0.5, sky: 0.5 };
        assert!(payback_g_c(&dark, 2.0, &cp, &lp, &env) < 0.0, "no light never pays back");
        assert!(payback_g_c(&bright, 2.0, &cp, &lp, &env) > 0.0, "bright leaves pay back");
    }

    #[test]
    fn shaded_bottom_slices_drop_and_crown_base_rises_to_lowest_foliage() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        // Slices 0 and 1 are in dark shade; slices 2 and 3 are lit.
        let light = light_from_frac(&[0.0, 0.0, 0.05, 0.5], n_slice, n);
        let rep = update_foliage(&mut tree, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.dropped, 6, "the six cells of slices 0 and 1 drop");
        assert_eq!(rep.kept, 6);
        assert_eq!(rep.regrown, 0);
        // Lowest foliage is now slice 2: bottom of slice 2 on the [4, 12] crown.
        assert!((rep.crown_base_after_m - 8.0).abs() < 1e-12);
        let occ = occupancy(&tree);
        for (i, &o) in occ.iter().enumerate() {
            assert_eq!(o, slice_of(i, n_slice) >= 2);
        }
    }

    #[test]
    fn empty_cell_re_foliates_only_with_enough_payback() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let n_slice = 4usize;

        // Slice 2 is empty. Its potential light is too low to clear c_br · LA.
        let mut dark = tree_full(CAND_LA);
        for i in 0..dark.cells.n_cells() {
            if slice_of(i, n_slice) == 2 {
                dark.cells.leaf_area_m2[i] = 0.0;
            }
        }
        let n = dark.cells.n_cells();
        let light = light_from_frac(&[0.5, 0.5, 0.02, 0.5], n_slice, n);
        let rep = update_foliage(&mut dark, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 0, "dim potential light does not re-foliate");
        assert!(occupancy(&dark).iter().enumerate().all(|(i, &o)| o == (slice_of(i, n_slice) != 2)));

        // Same empty slice with bright potential light: it re-foliates.
        let mut lit = dark.clone();
        let light = light_from_frac(&[0.5, 0.5, 0.5, 0.5], n_slice, n);
        let rep = update_foliage(&mut lit, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 3, "the three cells of slice 2 re-foliate");
        assert!(occupancy(&lit).iter().all(|&o| o));
        assert!((rep.crown_base_after_m - rep.crown_base_before_m).abs() < 1e-12);
    }

    #[test]
    fn no_regrowth_below_the_crown_base() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let n_slice = 4usize;
        let mut tree = tree_full(CAND_LA);
        // Slice 0 is empty; the lowest foliage is slice 1.
        for i in 0..tree.cells.n_cells() {
            if slice_of(i, n_slice) == 0 {
                tree.cells.leaf_area_m2[i] = 0.0;
            }
        }
        tree.crown_base_m = slice_bottom_m(4.0, 12.0, 1, n_slice);
        let cb0 = tree.crown_base_m;
        let n = tree.cells.n_cells();
        // Potential light for slice 0 is very bright, but it sits below the crown base.
        let light = light_from_frac(&[10.0, 0.5, 0.5, 0.5], n_slice, n);
        let rep = update_foliage(&mut tree, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 0);
        assert!(occupancy(&tree).iter().enumerate().all(|(i, &o)| o || slice_of(i, n_slice) == 0));
        assert!((tree.crown_base_m - cb0).abs() < 1e-12, "crown base does not move down");
    }

    #[test]
    fn crown_base_rises_monotonically_under_sustained_shade() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        let base_frac = [0.05, 0.15, 0.25, 0.35];
        let mut prev_cb = tree.crown_base_m;
        let mut rose = false;
        for year in 0..60 {
            // Light falls every year (sustained shade). Lower slices fall first.
            let decay = 0.85_f64.powi(year);
            let frac = [0, 1, 2, 3].map(|s| base_frac[s] * decay);
            let light = light_from_frac(&frac, n_slice, n);
            let rep = update_foliage(&mut tree, &light, &cand(n), &cp, &lp, &env);
            assert!(rep.crown_base_after_m >= prev_cb - 1e-12, "crown base fell in year {year}");
            assert!(rep.crown_base_after_m <= tree.height_m + 1e-12);
            assert_eq!(rep.regrown, 0, "no regrowth under falling light (year {year})");
            if rep.crown_base_after_m > prev_cb + 1e-12 {
                rose = true;
            }
            prev_cb = rep.crown_base_after_m;
        }
        assert!(rose, "the crown base must rise under sustained shade");
    }

    /// Year-by-year foliage with a caller-supplied decision fraction per year.
    fn run_years(hi: f64, lo: f64, smooth: bool, years: usize) -> Vec<Vec<bool>> {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        // Light of year t is hi on even years, lo on odd years (a flat fraction per slice).
        let frac_of = |year: i64| if year.rem_euclid(2) == 0 { hi } else { lo };
        let mut out = Vec::new();
        for t in 0..years as i64 {
            // The caller's decision light: last year's light, or the mean of the last two.
            let f = if smooth {
                0.5 * (frac_of(t - 1) + frac_of(t - 2))
            } else {
                frac_of(t - 1)
            };
            let light = light_from_frac(&[f; 4], n_slice, n);
            update_foliage(&mut tree, &light, &cand(n), &cp, &lp, &env);
            out.push(occupancy(&tree));
        }
        out
    }

    fn flips_after(states: &[Vec<bool>], from: usize) -> usize {
        states[from..].windows(2).filter(|w| w[0] != w[1]).count()
    }

    #[test]
    fn alternating_light_with_two_year_mean_does_not_oscillate() {
        // Bright/dark alternation whose mean clears the keep threshold: foliage stays put.
        let keep = run_years(0.4, 0.0, true, 30);
        assert_eq!(flips_after(&keep, 2), 0, "keep case must not flip");
        assert!(keep.last().unwrap().iter().all(|&o| o));
        // Bright/dark alternation whose mean is below the regrow threshold: foliage stays off.
        let drop = run_years(0.04, 0.0, true, 30);
        assert_eq!(flips_after(&drop, 2), 0, "drop case must not flip");
        assert!(drop.last().unwrap().iter().all(|&o| !o));
    }

    #[test]
    fn raw_alternating_light_collapses_the_crown_documented() {
        // Documents the limit of raw (unsmoothed) decision light. One dark year
        // drops every cell, and a crown with no foliage has no lowest slice to
        // regrow from, so the loss is permanent. The caller must smooth the light.
        let raw = run_years(0.4, 0.0, false, 12);
        assert_eq!(flips_after(&raw, 2), 0);
        assert!(raw.last().unwrap().iter().all(|&o| !o), "raw alternation empties the crown");
    }
}
