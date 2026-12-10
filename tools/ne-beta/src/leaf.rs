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
//! - When the crown base rises, the cells are re-binned: every shell moves down
//!   so slice 0 is again the crown base (must-fix M4). Leaf area is conserved.
//!
//! Light is per pass (`Tree.lagged_light` is `PerPass`). The caller supplies the
//! decision light per cell: for a cell with foliage, its absorbed light; for an
//! empty cell, the light entering the cell (an empty cell absorbs nothing, so
//! absorbed light cannot value it; must-fix M2). The hysteresis
//! band does not stop flip-flop by itself: a cell that clears the regrow
//! threshold in a bright year but fails the keep threshold in a dark year will
//! oscillate on raw light. A dark year that empties the whole crown is also
//! permanent, because an empty crown has no lowest slice to regrow from. The
//! caller should therefore pass a multi-year mean of the light (see the
//! alternating-light tests).
//!
//! Units: carbon g C; light mol PAR per m² of ground over the pass period (the
//! scale is applied once, in `light::directions`); leaf area m²; heights m.

use crate::carbon::{self, CarbonEnv, CarbonParams};
use crate::light::{Pass, PerPass};
use crate::state::Tree;

/// Leaf economics parameters for this module.
#[derive(Clone, Debug, PartialEq)]
pub struct LeafParams {
    /// Leaf lifespan over which the payback is taken, years. 1.0 for deciduous
    /// foliage. `[ph]`
    pub lifespan_yr: f64,
    /// A leaf cell is kept when its payback is at least `−keep_margin_g_c`. 0 is the code rule (no margin). `[ph]`
    pub keep_margin_g_c: f64,
}

impl Default for LeafParams {
    fn default() -> Self {
        LeafParams { lifespan_yr: 1.0, keep_margin_g_c: 0.0 }
    }
}

/// Payback Π, g C, of `la_m2` of foliage that receives `absorbed` light.
///
/// `absorbed` is mol PAR per m² of ground over the pass period, per pass. The
/// spring pass is its own substep. The leaf-on light (summer sun plus sky) is one
/// saturating response, through [`Pass::Summer`] (Q38). `Pass::Sky` is never passed
/// to the carbon module, which refuses it.
pub fn payback_g_c(
    absorbed: &PerPass<f64>,
    la_m2: f64,
    cp: &CarbonParams,
    lp: &LeafParams,
    env: &CarbonEnv,
) -> f64 {
    let spring = carbon::cell_assimilation(absorbed.spring, la_m2, Pass::Spring, cp, env);
    let leaf_on = carbon::cell_assimilation(absorbed.summer + absorbed.sky, la_m2, Pass::Summer, cp, env);
    let gain = spring + leaf_on;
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
    /// Slices the cells were shifted down by when the crown base rose (0 if it
    /// did not move). The caller must shift any per-cell history it keeps
    /// (for example `Tree.lagged_light`) by the same amount.
    pub slices_shifted: usize,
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
/// - `decision_light`: per pass, per cell, absorbed mol PAR per m² of ground used for Π
///   of a cell that carries foliage (length `n_cells`). Ignored for empty cells.
/// - `entering`: per pass, per cell, mol PAR per m² of ground entering the cell (length
///   `n_cells`). Used for Π of an empty cell, since an empty cell absorbs nothing
///   and its absorbed light is not a measure of what it would receive (must-fix M2).
/// - `candidate_la_m2`: per cell, the leaf area an empty cell would carry if
///   re-foliated (length `n_cells`). Ignored for occupied cells.
///
/// Re-binning (must-fix M4): when the crown base rises to the lowest foliated
/// slice `l1`, the cells of every shell move down `l1` slices, so slice 0 is again
/// the bottom of the crown. Leaf area and extinction move with their cells, and
/// the top `l1` slices become empty. No empty slice sits below the top foliage.
///
/// Updates `tree.cells`, `tree.crown_base_m`. Does not touch `tree.lagged_light`,
/// which the annual loop owns; use `FoliageReport::slices_shifted` to shift it.
///
/// Panics if any slice has the wrong length.
pub fn update_foliage(
    tree: &mut Tree,
    decision_light: &PerPass<Vec<f64>>,
    entering: &PerPass<Vec<f64>>,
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
            && entering.spring.len() == n
            && entering.summer.len() == n
            && entering.sky.len() == n
            && candidate_la_m2.len() == n,
        "decision light, entering light and candidate leaf area must have one value per crown cell"
    );

    let cb_before = tree.crown_base_m;
    let height = tree.height_m;
    let lowest_before = lowest_occupied(&tree.cells.leaf_area_m2, n_slice);
    let branch = carbon::branch_cost_g_c_per_m2(cp);

    let mut new_la = tree.cells.leaf_area_m2.clone();
    let (mut kept, mut dropped, mut regrown) = (0usize, 0usize, 0usize);
    for i in 0..n {
        let la_now = tree.cells.leaf_area_m2[i];
        if la_now > 0.0 {
            let absorbed = PerPass {
                spring: decision_light.spring[i],
                summer: decision_light.summer[i],
                sky: decision_light.sky[i],
            };
            if payback_g_c(&absorbed, la_now, cp, lp, env) >= -lp.keep_margin_g_c {
                kept += 1;
            } else {
                new_la[i] = 0.0;
                dropped += 1;
            }
        } else if let Some(l0) = lowest_before {
            // Empty cells below the lowest foliated slice are below the crown base.
            let cand = candidate_la_m2[i];
            if cand > 0.0 && slice_of(i, n_slice) >= l0 {
                let incoming = PerPass {
                    spring: entering.spring[i],
                    summer: entering.summer[i],
                    sky: entering.sky[i],
                };
                if payback_g_c(&incoming, cand, cp, lp, env) >= branch * cand {
                    new_la[i] = cand;
                    regrown += 1;
                }
            }
        }
    }

    // The crown base moves only when the lowest foliated slice moves up. Foliage
    // never regrows below the previous lowest slice, so the new lowest is never lower.
    let lowest_after = lowest_occupied(&new_la, n_slice);
    let (cb_after, shift) = match (lowest_before, lowest_after) {
        (_, None) => (height, 0),
        (Some(l0), Some(l1)) if l1 > l0 => {
            (cb_before.max(slice_bottom_m(cb_before, height, l1, n_slice)), l1)
        }
        _ => (cb_before, 0),
    };

    // Re-bin (M4): shift every shell down `shift` slices. Slices below `shift` hold
    // no foliage by construction of `lowest_after`, so nothing is lost.
    if shift > 0 {
        let mut la = vec![0.0; n];
        let mut k = vec![0.0; n];
        for i in 0..n {
            if slice_of(i, n_slice) >= shift {
                la[i - shift] = new_la[i];
                k[i - shift] = tree.cells.k_per_m[i];
            }
        }
        new_la = la;
        tree.cells.k_per_m = k;
    }
    tree.cells.leaf_area_m2 = new_la;
    tree.crown_base_m = cb_after.min(height);

    FoliageReport {
        kept,
        dropped,
        regrown,
        crown_base_before_m: cb_before,
        crown_base_after_m: tree.crown_base_m,
        slices_shifted: shift,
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

    /// Full-season leaf-on light per m² of leaf, mol PAR: summer sun plus sky, about
    /// 3000 per season. Split 4:1 between summer and sky, so the sum is what counts.
    const LEAF_ON_PER_LEAF: f64 = 3000.0;
    /// Full-season spring (leaf-off) light per m² of leaf, mol PAR, about 600.
    const SPRING_PER_LEAF: f64 = 600.0;

    /// Absorbed light for `la` m² of leaf at `frac` of a full season (`frac` = 1 is
    /// the full season). Per pass, mol PAR per m² of ground.
    fn season_light(frac: f64, la: f64) -> PerPass<f64> {
        PerPass {
            spring: SPRING_PER_LEAF * frac * la,
            summer: 0.8 * LEAF_ON_PER_LEAF * frac * la,
            sky: 0.2 * LEAF_ON_PER_LEAF * frac * la,
        }
    }

    /// Per-cell light for `leaf_area(i)` m² of leaf at `frac(i)` of a full season.
    fn light_per_cell(
        n: usize,
        frac: impl Fn(usize) -> f64,
        leaf_area: impl Fn(usize) -> f64,
    ) -> PerPass<Vec<f64>> {
        let per: Vec<PerPass<f64>> = (0..n).map(|i| season_light(frac(i), leaf_area(i))).collect();
        PerPass {
            spring: per.iter().map(|p| p.spring).collect(),
            summer: per.iter().map(|p| p.summer).collect(),
            sky: per.iter().map(|p| p.sky).collect(),
        }
    }

    /// Light for each cell, valued as if it carried the candidate leaf area `CAND_LA`
    /// (the tests' crowns are `CAND_LA` m² per cell, empty cells included).
    fn light_by_cell(n: usize, f: impl Fn(usize) -> f64) -> PerPass<Vec<f64>> {
        light_per_cell(n, f, |_| CAND_LA)
    }

    /// Light of `frac[s]` of a full season in each cell of slice `s`, every pass.
    fn light_from_frac(frac: &[f64; 4], n_slice: usize, n_cells: usize) -> PerPass<Vec<f64>> {
        light_by_cell(n_cells, |i| frac[slice_of(i, n_slice)])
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
        let bright = season_light(1.0, 2.0);
        assert!(payback_g_c(&dark, 2.0, &cp, &lp, &env) < 0.0, "no light never pays back");
        assert!(payback_g_c(&bright, 2.0, &cp, &lp, &env) > 0.0, "bright leaves pay back");
    }

    #[test]
    fn payback_sums_sky_into_one_leaf_on_response() {
        // Summer sun and sky are one saturating response: moving light from the sky
        // to the summer sun leaves the payback unchanged, and the total is what counts.
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let split = PerPass { spring: 300.0, summer: 2400.0, sky: 600.0 };
        let all_summer = PerPass { spring: 300.0, summer: 3000.0, sky: 0.0 };
        let a = payback_g_c(&split, 2.0, &cp, &lp, &env);
        let b = payback_g_c(&all_summer, 2.0, &cp, &lp, &env);
        assert!((a - b).abs() < 1e-9, "sky joins summer in one response: {a} vs {b}");
    }

    #[test]
    fn shaded_bottom_slices_drop_and_crown_base_rises_to_lowest_foliage() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        // Slices 0 and 1 are in dark shade; slices 2 and 3 are lit. Slice 2 gets a tenth
        // of a season. At a twentieth of a season its payback falls just under the keep threshold.
        let light = light_from_frac(&[0.0, 0.0, 0.1, 0.5], n_slice, n);
        let rep = update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.dropped, 6, "the six cells of slices 0 and 1 drop");
        assert_eq!(rep.kept, 6);
        assert_eq!(rep.regrown, 0);
        // Lowest foliage was slice 2: bottom of slice 2 on the [4, 12] crown.
        assert!((rep.crown_base_after_m - 8.0).abs() < 1e-12);
        // Re-binned (M4): the two kept slices move down to slices 0 and 1.
        assert_eq!(rep.slices_shifted, 2);
        let occ = occupancy(&tree);
        for (i, &o) in occ.iter().enumerate() {
            assert_eq!(o, slice_of(i, n_slice) < 2);
        }
        assert!((tree.cells.leaf_area_total_m2() - 12.0).abs() < 1e-12, "six kept cells of 2 m²");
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
        let rep = update_foliage(&mut dark, &light, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 0, "dim potential light does not re-foliate");
        assert!(occupancy(&dark).iter().enumerate().all(|(i, &o)| o == (slice_of(i, n_slice) != 2)));

        // Same empty slice with bright potential light: it re-foliates.
        let mut lit = dark.clone();
        let light = light_from_frac(&[0.5, 0.5, 0.5, 0.5], n_slice, n);
        let rep = update_foliage(&mut lit, &light, &light, &cand(n), &cp, &lp, &env);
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
        let rep = update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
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
            let rep = update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
            assert!(rep.crown_base_after_m >= prev_cb - 1e-12, "crown base fell in year {year}");
            assert!(rep.crown_base_after_m <= tree.height_m + 1e-12);
            // Re-binning keeps the crown free of holes. Regrowth at the top is
            // allowed when the light there pays; holes below the top are not.
            assert!(no_empty_slice_below_top(&tree), "hole below the top foliage (year {year})");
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
            update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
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

    /// True when, for every slice up to the top foliated slice, some shell is foliated.
    fn no_empty_slice_below_top(t: &Tree) -> bool {
        let n_slice = t.cells.n_slice as usize;
        let occ = occupancy(t);
        let top = (0..occ.len()).filter(|&i| occ[i]).map(|i| slice_of(i, n_slice)).max();
        match top {
            None => true,
            Some(top) => (0..=top).all(|s| (0..occ.len()).any(|i| occ[i] && slice_of(i, n_slice) == s)),
        }
    }

    #[test]
    fn rebin_leaves_no_empty_slice_below_the_top_foliage() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        // Slices 0 and 1 are dark in every shell; slices 2 and 3 are lit.
        let light = light_from_frac(&[0.0, 0.0, 0.5, 0.5], n_slice, n);
        let before_kept: f64 = (0..n).filter(|&i| slice_of(i, n_slice) >= 2).map(|i| tree.cells.leaf_area_m2[i]).sum();
        let rep = update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.slices_shifted, 2);
        assert!((rep.crown_base_after_m - 8.0).abs() < 1e-12);
        assert!(no_empty_slice_below_top(&tree), "every slice up to the top foliage is populated");
        assert!((tree.cells.leaf_area_total_m2() - before_kept).abs() < 1e-12, "leaf area conserved");
        // The top foliated slice moved from 3 to 1 and the top two slices are empty.
        assert!(tree.cells.leaf_area_m2.iter().enumerate().all(|(i, &a)| a == 0.0 || slice_of(i, n_slice) < 2));
    }

    #[test]
    fn rebin_moves_every_shell_and_conserves_leaf_area_per_cell() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        // Ragged crown: shell 0 is foliated in slices 1..3, shell 1 in slice 2 only,
        // shell 2 in slices 2 and 3. Slice 0 is empty everywhere.
        let mut la = vec![0.0; n];
        let mut k = vec![0.0; n];
        for (i, (a, kk)) in la.iter_mut().zip(k.iter_mut()).enumerate() {
            let (shell, s) = (i / n_slice, slice_of(i, n_slice));
            let on = match shell {
                0 => s >= 1,
                1 => s == 2,
                _ => s >= 2,
            };
            if on {
                *a = 1.0 + s as f64 + shell as f64 * 0.25;
                *kk = 0.1 * (shell as f64 + 1.0);
            }
        }
        tree.cells.leaf_area_m2 = la.clone();
        tree.cells.k_per_m = k.clone();
        // Slice 1 is dark, so shell 0 slice 1 drops. Empty cells that should stay
        // empty (slice 1 and shell 1, slice 3) get no light, so only the drop happens.
        // Each cell is valued at its own leaf area (its light per m² of leaf is half
        // a season, or none in the dark slice).
        let frac = |i: usize| {
            let (shell, s) = (i / n_slice, slice_of(i, n_slice));
            if s == 1 || (shell == 1 && s == 3) { 0.0 } else { 0.5 }
        };
        let light = light_per_cell(n, frac, |i| if la[i] > 0.0 { la[i] } else { CAND_LA });
        let rep = update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.dropped, 1);
        assert_eq!(rep.slices_shifted, 2, "lowest foliage moves from slice 1 to 2 after the drop");
        // Cell (shell, s) moves to (shell, s - 2); its leaf area and k move with it.
        for i in 0..n {
            if slice_of(i, n_slice) >= 2 {
                let j = i - 2;
                assert!((tree.cells.leaf_area_m2[j] - la[i]).abs() < 1e-12, "cell {i} -> {j}");
                assert!((tree.cells.k_per_m[j] - k[i]).abs() < 1e-12, "k of cell {i} -> {j}");
            }
        }
        // The top two slices of every shell are empty after the shift.
        assert!((0..n).filter(|&i| slice_of(i, n_slice) >= 2).all(|i| tree.cells.leaf_area_m2[i] == 0.0));
        assert!(no_empty_slice_below_top(&tree));
        // Only the shell-0 slice-1 cell dropped; the rest of the leaf area is conserved.
        let kept: f64 = la.iter().enumerate().filter(|(i, _)| *i != 1).map(|(_, a)| *a).sum();
        assert!((tree.cells.leaf_area_total_m2() - kept).abs() < 1e-12);
    }

    #[test]
    fn crown_base_is_stable_once_rebinned() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_full(CAND_LA);
        let n = tree.cells.n_cells();
        let n_slice = tree.cells.n_slice as usize;
        let light = light_from_frac(&[0.0, 0.0, 0.5, 0.5], n_slice, n);
        update_foliage(&mut tree, &light, &light, &cand(n), &cp, &lp, &env);
        let (cb, la) = (tree.crown_base_m, tree.cells.leaf_area_m2.clone());
        // Next year, in the re-binned crown, the two foliated slices are lit and the
        // empty top slices, above the foliage, receive no light. Nothing changes.
        let light2 = light_from_frac(&[0.5, 0.5, 0.0, 0.0], n_slice, n);
        let rep = update_foliage(&mut tree, &light2, &light2, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.slices_shifted, 0);
        assert_eq!(rep.dropped + rep.regrown, 0);
        assert!((tree.crown_base_m - cb).abs() < 1e-12);
        assert_eq!(tree.cells.leaf_area_m2, la);
    }

    #[test]
    fn regrowth_uses_entering_light_not_absorbed_light() {
        let cp = CarbonParams::default();
        let lp = LeafParams::default();
        let env = CarbonEnv::default();
        let n_slice = 4usize;
        let mut base = tree_full(CAND_LA);
        for i in 0..base.cells.n_cells() {
            if slice_of(i, n_slice) == 2 {
                base.cells.leaf_area_m2[i] = 0.0;
            }
        }
        let n = base.cells.n_cells();
        // Empty cells absorb nothing: decision (absorbed) light is zero there.
        let absorbed = light_by_cell(n, |i| if slice_of(i, n_slice) == 2 { 0.0 } else { 0.5 });

        // Bright light entering the empty slice: it re-foliates despite zero absorbed light.
        let bright_in = light_by_cell(n, |_| 0.5);
        let mut t = base.clone();
        let rep = update_foliage(&mut t, &absorbed, &bright_in, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 3);

        // Dim light entering the empty slice, with bright absorbed light set on it:
        // the absorbed value is ignored and the cell stays empty.
        let dim_in = light_by_cell(n, |i| if slice_of(i, n_slice) == 2 { 0.0 } else { 0.5 });
        let bright_absorbed = light_by_cell(n, |_| 0.5);
        let mut t = base.clone();
        let rep = update_foliage(&mut t, &bright_absorbed, &dim_in, &cand(n), &cp, &lp, &env);
        assert_eq!(rep.regrown, 0, "payback follows entering light, not absorbed light");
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
