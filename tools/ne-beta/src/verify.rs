//! Verification invariants for `sim verify` (T27; SPEC §10, WAVE2 M4).
//!
//! Every check is a pure function. It reads state or results and returns a
//! [`CheckResult`]: a name, a pass or fail, the value it measured and the
//! tolerance it was held to. Nothing here mutates state. The CLI (T26) runs the
//! checks and prints [`CheckResult::line`].
//!
//! Checks:
//! - [`energy_identity`]: per pass, Σ absorbed + transmitted = incident × area.
//! - [`carbon_closure`]: per substep, assimilation + reserve_in + debt equals
//!   maintenance + turnover + construction + growth + reserve_out. Recomputed
//!   from the budget's parts, not trusted from its stored residual.
//! - [`reserves_non_negative`]: every tree's reserve is finite and ≥ 0.
//! - [`leaf_area_rebin`]: re-binning after a crown-base rise (M4) moves every
//!   cell down by the shift and conserves leaf area.
//! - [`no_recruits_without_seed`]: arrivals in a year never exceed the seed supply.
//! - [`trees_at_breast_height`]: every tree is at least 1.37 m tall, so its DBH
//!   is measured at breast height.
//! - [`crown_cells_in_geometry`]: every occupied crown cell lies inside its
//!   tree's crown geometry.
//! - [`seedlings_valid`]: seedling ids unique, positions inside the block,
//!   heights below breast height, cohorts born no later than the stand year.
//! - [`manifest_hash_consistent`]: a recorded manifest hash matches the canonical
//!   manifest text.
//!
//! Tolerances: the energy and carbon checks use a relative tolerance of 1e-9,
//! scaled by the size of the terms (floor 1, so the absolute tolerance is 1e-9).
//! The leaf-area check uses 1e-12 relative.

use crate::carbon::SubstepBudget;
use crate::geom::{crown_geometry, Crown};
use crate::leaf::slice_bottom_m;
use crate::light::{LightResult, Pass};
use crate::output::{fnv1a64, fnv_hex, Manifest};
use crate::state::{Stand, Tree};

/// Breast height, m. DBH is defined here, so a tree below it has no DBH.
pub const BREAST_HEIGHT_M: f64 = 1.37;
/// Relative tolerance for the energy identity and the carbon closure.
pub const CLOSURE_TOL: f64 = 1e-9;
/// Relative tolerance for leaf-area conservation across re-binning.
pub const LEAF_TOL: f64 = 1e-12;

/// Outcome of one named invariant.
#[derive(Clone, Debug, PartialEq)]
pub struct CheckResult {
    /// Stable invariant name, for example `carbon_closure`.
    pub name: &'static str,
    /// True when the invariant holds.
    pub passed: bool,
    /// The measured quantity (a residual, a count or a value, per check).
    pub value: f64,
    /// The tolerance the value was held to. Zero for count-based checks.
    pub tolerance: f64,
    /// Short context for the report.
    pub detail: String,
}

impl CheckResult {
    fn new(name: &'static str, value: f64, tolerance: f64, ok: bool, detail: impl Into<String>) -> Self {
        CheckResult {
            name,
            passed: ok && value.is_finite(),
            value,
            tolerance,
            detail: detail.into(),
        }
    }

    /// One report line: `PASS|FAIL name value=… tol=… detail`.
    pub fn line(&self) -> String {
        let status = if self.passed { "PASS" } else { "FAIL" };
        format!(
            "{status} {} value={:e} tol={:e} {}",
            self.name, self.value, self.tolerance, self.detail
        )
    }
}

/// True when all results pass.
pub fn all_passed(results: &[CheckResult]) -> bool {
    results.iter().all(|r| r.passed)
}

/// Energy identity per pass: Σ absorbed + transmitted − incident × area.
///
/// Returns three results, `energy_identity_spring`, `energy_identity_summer` and
/// `energy_identity_sky`. The value is the residual, mol PAR·m².
pub fn energy_identity(light: &LightResult) -> Vec<CheckResult> {
    let area = light.floor.area_m2();
    let residual = light.energy_residual();
    Pass::ALL
        .iter()
        .map(|&pass| {
            let name = match pass {
                Pass::Spring => "energy_identity_spring",
                Pass::Summer => "energy_identity_summer",
                Pass::Sky => "energy_identity_sky",
            };
            let r = *residual.get(pass);
            let tol = CLOSURE_TOL * (light.incident.get(pass).abs() * area).max(1.0);
            let ok = r.is_finite() && r.abs() <= tol;
            CheckResult::new(name, r, tol, ok, format!("incident {:.6} mol PAR/m2", light.incident.get(pass)))
        })
        .collect()
}

/// Carbon closure for one substep, recomputed from the budget's parts (g C).
///
/// The residual is `assimilation + reserve_in + debt − (maintenance + turnover +
/// construction + growth + reserve_out)`. The stored `closure_residual_g_c` must
/// also agree with the recomputed value, so a budget edited after the fact fails.
pub fn carbon_closure(b: &SubstepBudget) -> CheckResult {
    let lhs = b.assimilation_g_c + b.reserve_in_g_c + b.debt_g_c;
    let rhs = b.maintenance_g_c + b.turnover_g_c + b.construction_g_c + b.growth_g_c + b.reserve_out_g_c;
    let r = lhs - rhs;
    let tol = CLOSURE_TOL * lhs.abs().max(rhs.abs()).max(1.0);
    let stored_ok = (b.closure_residual_g_c - r).abs() <= tol;
    let ok = r.is_finite() && r.abs() <= tol && stored_ok;
    CheckResult::new(
        "carbon_closure",
        r,
        tol,
        ok,
        format!(
            "{:?} substep: lhs {lhs:.9} rhs {rhs:.9} g C, stored residual {:.3e}",
            b.pass, b.closure_residual_g_c
        ),
    )
}

/// Every tree's reserve is finite and ≥ 0. Value: the smallest reserve, g C (0 for an empty stand).
pub fn reserves_non_negative(stand: &Stand) -> CheckResult {
    let mut smallest: Option<(u32, f64)> = None;
    let mut bad: Vec<u32> = Vec::new();
    for t in &stand.trees {
        let r = t.reserve_g_c;
        if !(r.is_finite() && r >= 0.0) {
            bad.push(t.id);
        }
        match smallest {
            Some((_, s)) if !(r < s) => {}
            _ => smallest = Some((t.id, r)),
        }
    }
    let value = smallest.map_or(0.0, |(_, r)| r);
    let detail = match (bad.first(), smallest) {
        (Some(id), _) => format!("{} tree(s) with reserve negative or non-finite; first tree {id}", bad.len()),
        (None, Some((id, _))) => format!("smallest reserve on tree {id}"),
        (None, None) => "no trees".to_string(),
    };
    CheckResult::new("reserves_non_negative", value, 0.0, bad.is_empty(), detail)
}

/// Leaf-area conservation across re-binning (M4).
///
/// `pre` is the per-cell leaf area after carry-over and before the shift; `post`
/// is after the shift. Both are shell-major with `n_slice` slices per shell, and
/// `shift` is the number of slices the cells moved down. The check requires that
/// every cell of `post` equals the cell `shift` slices above it in `pre` (the top
/// `shift` slices of `post` are empty), so no foliage is lost or moved to a wrong
/// cell. The value is the leaf area gained or lost, m².
pub fn leaf_area_rebin(pre: &[f64], post: &[f64], n_slice: usize, shift: usize) -> CheckResult {
    let sum_pre: f64 = pre.iter().sum();
    let sum_post: f64 = post.iter().sum();
    let diff = sum_post - sum_pre;
    let tol = LEAF_TOL * sum_pre.abs().max(1.0);
    if pre.len() != post.len() || n_slice == 0 || pre.len() % n_slice != 0 || shift >= n_slice {
        return CheckResult::new(
            "leaf_area_rebin",
            diff,
            tol,
            false,
            format!("bad shape: pre {} post {} cells, n_slice {n_slice}, shift {shift}", pre.len(), post.len()),
        );
    }
    let mut mismatched = 0usize;
    for (i, &p) in post.iter().enumerate() {
        let shell = i / n_slice;
        let s = i % n_slice;
        let expected = if s + shift < n_slice { pre[shell * n_slice + s + shift] } else { 0.0 };
        if !((p - expected).abs() <= LEAF_TOL * expected.abs().max(1.0)) {
            mismatched += 1;
        }
    }
    let ok = mismatched == 0 && diff.abs() <= tol;
    CheckResult::new(
        "leaf_area_rebin",
        diff,
        tol,
        ok,
        format!("shift {shift} slices, {mismatched} cell(s) not moved correctly, leaf area {sum_pre:.6} -> {sum_post:.6} m2"),
    )
}

/// Seed supply for a year, seedlings: the stand's seed input rate × block area × the
/// largest mast multiplier the caller allows. Pass `mast_max = 1` for no mast variation.
pub fn seed_supply(stand: &Stand, mast_max: f64) -> f64 {
    let side = stand.site.block_side_m;
    stand.seed_input_per_m2_yr * side * side * mast_max
}

/// Recruits (seedlings arrived this year) never exceed the seed supply. With no
/// seed, any recruit fails. The value is `recruits − seed_available` (positive = excess).
pub fn no_recruits_without_seed(seed_available: f64, recruits: u64) -> CheckResult {
    let value = recruits as f64 - seed_available;
    let ok = (recruits as f64) <= seed_available;
    CheckResult::new(
        "no_recruits_without_seed",
        value,
        0.0,
        ok,
        format!("{recruits} recruit(s) against seed supply {seed_available:.6}"),
    )
}

/// Every tree is at least [`BREAST_HEIGHT_M`] tall. Value: the number of trees below it.
pub fn trees_at_breast_height(stand: &Stand) -> CheckResult {
    let short: Vec<&Tree> = stand.trees.iter().filter(|t| !(t.height_m >= BREAST_HEIGHT_M)).collect();
    let detail = match short.first() {
        Some(t) => format!("tree {} is {:.3} m tall, below 1.37 m but has DBH", t.id, t.height_m),
        None => format!("{} tree(s) at or above 1.37 m", stand.trees.len()),
    };
    CheckResult::new("trees_at_breast_height", short.len() as f64, 0.0, short.is_empty(), detail)
}

/// Seedling rules, as in [`Stand::validate`]: ids unique across all cohorts,
/// positions inside the block, heights finite, ≥ 0 and below [`BREAST_HEIGHT_M`],
/// and every cohort born no later than the stand year. Value: the number of
/// violations (0 passes).
pub fn seedlings_valid(stand: &Stand) -> CheckResult {
    let side = stand.site.block_side_m;
    let inside = |p: [f64; 2]| p[0] >= 0.0 && p[0] < side && p[1] >= 0.0 && p[1] < side;
    let mut ids = std::collections::BTreeSet::new();
    let mut bad = 0usize;
    for c in &stand.cohorts {
        if c.born_year > stand.year {
            bad += 1;
        }
        for s in &c.seedlings {
            if !ids.insert(s.id) {
                bad += 1;
            }
            if !inside(s.pos_m) {
                bad += 1;
            }
            if !(s.height_m.is_finite() && s.height_m >= 0.0 && s.height_m < BREAST_HEIGHT_M) {
                bad += 1;
            }
        }
    }
    let detail = if bad == 0 {
        format!("{} cohort(s) with valid seedlings", stand.cohorts.len())
    } else {
        format!("{bad} seedling or cohort violation(s)")
    };
    CheckResult::new("seedlings_valid", bad as f64, 0.0, bad == 0, detail)
}

/// Number of occupied crown cells of `tree` that lie outside its crown geometry.
///
/// A cell is occupied when its leaf area is non-zero. It is inside when the tree
/// has a crown geometry, the cell has volume there, and its slice lies between the
/// crown base and the height. A malformed cell array counts as one violation.
pub fn cells_outside_geometry(tree: &Tree) -> usize {
    let n = tree.cells.n_cells();
    let la = &tree.cells.leaf_area_m2;
    if la.len() != n || tree.cells.k_per_m.len() != n {
        return 1;
    }
    let n_shell = tree.cells.n_shell as usize;
    let n_slice = tree.cells.n_slice as usize;
    let volumes: Option<Vec<f64>> = match crown_geometry(tree) {
        None => None,
        // A cone has one shell; a mismatched shell count cannot be costed.
        Some(Crown::Cone(_)) if n_shell != 1 => None,
        Some(g) => Some(g.cell_volumes(n_shell, n_slice)),
    };
    let (cb, h) = (tree.crown_base_m, tree.height_m);
    let mut bad = 0usize;
    for (i, &a) in la.iter().enumerate() {
        if a == 0.0 {
            continue;
        }
        let s = i % n_slice;
        let bottom = slice_bottom_m(cb, h, s, n_slice);
        let top = slice_bottom_m(cb, h, s + 1, n_slice);
        let vertical_ok = bottom >= cb - 1e-9 && top <= h + 1e-9;
        let volume_ok = volumes.as_ref().is_some_and(|v| v[i] > 0.0);
        if !(vertical_ok && volume_ok) {
            bad += 1;
        }
    }
    bad
}

/// Occupied crown cells lie inside their crown geometry, summed over the stand.
/// Value: the number of cells outside it (0 passes).
pub fn crown_cells_in_geometry(stand: &Stand) -> CheckResult {
    let mut total = 0usize;
    let mut first: Option<u32> = None;
    for t in &stand.trees {
        let k = cells_outside_geometry(t);
        if k > 0 {
            total += k;
            first.get_or_insert(t.id);
        }
    }
    let detail = match first {
        Some(id) => format!("{total} occupied cell(s) outside crown geometry; first tree {id}"),
        None => "all occupied cells inside crown geometry".to_string(),
    };
    CheckResult::new("crown_cells_in_geometry", total as f64, 0.0, total == 0, detail)
}

/// The recorded manifest hash equals FNV-1a-64 of the manifest's canonical text.
/// Value: 0 when consistent, 1 when not. `threads` is outside the hash, so it does not affect the result.
pub fn manifest_hash_consistent(m: &Manifest, recorded_hex: &str) -> CheckResult {
    let computed = fnv_hex(fnv1a64(m.canonical_text().as_bytes()));
    let ok = computed == recorded_hex;
    CheckResult::new(
        "manifest_hash",
        if ok { 0.0 } else { 1.0 },
        0.0,
        ok,
        format!("computed {computed}, recorded {recorded_hex}"),
    )
}

/// Stand-level checks that need only the state: reserves, breast height and crown cells.
pub fn check_stand(stand: &Stand) -> Vec<CheckResult> {
    vec![
        reserves_non_negative(stand),
        trees_at_breast_height(stand),
        crown_cells_in_geometry(stand),
        seedlings_valid(stand),
    ]
}

/// A count-based check: passes when `count` is zero. Value: the count.
pub fn violations(name: &'static str, count: usize, detail: impl Into<String>) -> CheckResult {
    CheckResult::new(name, count as f64, 0.0, count == 0, detail)
}

/// One year as the output files record it: the stand NPP and the sum over that year's
/// tree rows (used by `sim verify`).
#[derive(Clone, Debug, PartialEq)]
pub struct YearTotals {
    pub year: i32,
    /// Stand NPP, lb C per acre (`npp_lbc_ac_yr`).
    pub stand_npp_lbc: f64,
    /// Sum of the tree rows' NPP, lb C (`npp_lbc`).
    pub tree_npp_lbc: f64,
}

/// Square metres per acre, as used by the output units (`output.rs`).
const M2_PER_ACRE: f64 = 4_046.856_422_4;

/// Stand NPP agrees with the tree rows, year by year. Stand NPP in lb C per acre is the
/// summed tree NPP in lb C times 4046.86 / block area in m², by the output units, so the
/// constant comes from the block side in the manifest and not from the data. A corrupted
/// row therefore cannot set its own reference. Trees per acre are not checked here: the
/// stand row counts handover recruits and omits this year's deaths, and neither appears
/// in the tree rows. Value: the number of years that disagree (0 passes).
pub fn stand_matches_trees(years: &[YearTotals], block_side_m: f64) -> Vec<CheckResult> {
    let per_lb = M2_PER_ACRE / (block_side_m * block_side_m);
    // Rounding in the files is 6 decimals, so the tolerance is relative to the stand value.
    let bad_npp = years
        .iter()
        .filter(|y| {
            let expect = per_lb * y.tree_npp_lbc;
            !((y.stand_npp_lbc - expect).abs() <= 1e-4 * y.stand_npp_lbc.abs().max(1.0))
        })
        .count();
    vec![violations(
        "stand_npp_matches_trees",
        bad_npp,
        format!("{} year(s) of {} off the summed tree NPP", bad_npp, years.len()),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::carbon::{run_substep, CarbonEnv, CarbonParams};
    use crate::light::{Direction, LightConfig, LightModel, OpenSky, PerPass};
    use crate::species::Species;
    use crate::state::{Cohort, CrownCells, Seedling, Site};

    /// A healthy sugar maple: 3 shells × 4 slices, leaf area in slices 1–3, crown base 4 m, height 12 m.
    fn base_tree(id: u32) -> Tree {
        let mut cells = CrownCells::for_species(Species::SugarMaple);
        let n_slice = cells.n_slice as usize;
        for i in 0..cells.n_cells() {
            if i % n_slice >= 1 {
                cells.leaf_area_m2[i] = 1.0;
            }
            cells.k_per_m[i] = 0.5;
        }
        let n = cells.n_cells();
        Tree {
            id,
            species: Species::SugarMaple,
            x_m: 10.0 + id as f64,
            y_m: 10.0,
            crown_offset_m: [0.0, 0.0],
            height_m: 12.0,
            crown_base_m: 4.0,
            dbh_cm: 15.0,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: 500.0,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    fn stand_with(trees: Vec<Tree>) -> Stand {
        let mut s = Stand::empty(Site::default_ne(), 2000);
        s.trees = trees;
        s
    }

    fn named<'a>(rs: &'a [CheckResult], name: &str) -> &'a CheckResult {
        rs.iter().find(|r| r.name == name).expect("check present")
    }

    // ---- energy identity ----

    #[test]
    fn energy_identity_passes_for_open_sky() {
        let stand = Stand::empty(Site::default_ne(), 2000);
        let dirs = [
            Direction { dir: [0.5, 0.5, 0.7], weight: 0.4, pass: Pass::Spring },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.6, pass: Pass::Summer },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.2, pass: Pass::Sky },
        ];
        let cfg = LightConfig::with_defaults(1.0, true);
        let light = OpenSky.compute(&stand, &dirs, &cfg);
        let rs = energy_identity(&light);
        assert_eq!(rs.len(), 3);
        assert!(all_passed(&rs), "{rs:?}");
    }

    #[test]
    fn energy_identity_fails_when_absorbed_light_is_invented() {
        let stand = Stand::empty(Site::default_ne(), 2000);
        let dirs = [Direction { dir: [0.0, 0.0, 1.0], weight: 0.4, pass: Pass::Spring }];
        let cfg = LightConfig::with_defaults(1.0, true);
        let mut light = OpenSky.compute(&stand, &dirs, &cfg);
        // Absorbed light that the floor does not lose: the spring identity breaks by 0.25.
        light.absorbed.spring = vec![0.25];
        let rs = energy_identity(&light);
        let spring = named(&rs, "energy_identity_spring");
        assert!(!spring.passed);
        assert!((spring.value - 0.25).abs() < 1e-12);
        assert!(named(&rs, "energy_identity_summer").passed);
    }

    // ---- carbon closure ----

    #[test]
    fn carbon_closure_passes_for_a_real_substep() {
        let mut t = base_tree(1);
        let n = t.cells.n_cells();
        let absorbed = vec![0.5; n];
        let b = run_substep(&mut t, &absorbed, Pass::Summer, &CarbonParams::default(), &CarbonEnv::default());
        let r = carbon_closure(&b);
        assert!(r.passed, "{}", r.line());
    }

    #[test]
    fn carbon_closure_fails_when_reserve_out_is_edited() {
        let mut t = base_tree(1);
        let n = t.cells.n_cells();
        let absorbed = vec![0.5; n];
        let mut b = run_substep(&mut t, &absorbed, Pass::Spring, &CarbonParams::default(), &CarbonEnv::default());
        // Carbon appears in the reserve that was never paid for.
        b.reserve_out_g_c += 0.5;
        let r = carbon_closure(&b);
        assert!(!r.passed);
        assert!((r.value.abs() - 0.5).abs() < 1e-9, "value {}", r.value);
    }

    // ---- reserves ----

    #[test]
    fn reserves_pass_when_all_non_negative() {
        let stand = stand_with(vec![base_tree(1), base_tree(2)]);
        let r = reserves_non_negative(&stand);
        assert!(r.passed, "{}", r.line());
    }

    #[test]
    fn reserves_fail_on_a_negative_reserve() {
        let mut bad = base_tree(7);
        bad.reserve_g_c = -3.0;
        let stand = stand_with(vec![base_tree(1), bad]);
        let r = reserves_non_negative(&stand);
        assert!(!r.passed);
        assert_eq!(r.value, -3.0);
        assert!(r.detail.contains("tree 7") || r.detail.contains("first tree 7"));
    }

    // ---- leaf area across re-binning ----

    /// Shell-major cells for 3 shells × 4 slices with foliage in slices 1–3.
    fn pre_cells() -> Vec<f64> {
        let (n_shell, n_slice) = (3usize, 4usize);
        let mut v = vec![0.0; n_shell * n_slice];
        for shell in 0..n_shell {
            for s in 1..n_slice {
                v[shell * n_slice + s] = (shell as f64 + 1.0) * 0.1 + s as f64 * 0.01;
            }
        }
        v
    }

    /// The re-binned cells for a shift of `shift` slices, done by hand.
    fn rebinned(pre: &[f64], n_slice: usize, shift: usize) -> Vec<f64> {
        let mut out = vec![0.0; pre.len()];
        for i in 0..pre.len() {
            let shell = i / n_slice;
            let s = i % n_slice;
            if s >= shift {
                out[shell * n_slice + s - shift] = pre[i];
            }
        }
        out
    }

    #[test]
    fn rebin_passes_when_leaf_area_is_conserved() {
        let pre = pre_cells();
        let post = rebinned(&pre, 4, 1);
        let r = leaf_area_rebin(&pre, &post, 4, 1);
        assert!(r.passed, "{}", r.line());
    }

    #[test]
    fn rebin_fails_when_a_cell_loses_leaf_area() {
        let pre = pre_cells();
        let mut post = rebinned(&pre, 4, 1);
        post[5] += 0.2; // a cell gains leaf area from nowhere
        let r = leaf_area_rebin(&pre, &post, 4, 1);
        assert!(!r.passed);
        assert!((r.value - 0.2).abs() < 1e-9, "value {}", r.value);
    }

    #[test]
    fn rebin_fails_when_foliage_is_stranded_below_the_shift() {
        let pre = {
            let mut v = pre_cells();
            v[0] = 0.5; // foliage in the bottom slice, which a shift of 1 would lose
            v
        };
        // The post array silently drops it, so the cell layout matches but leaf area does not.
        let post = rebinned(&pre, 4, 1);
        let r = leaf_area_rebin(&pre, &post, 4, 1);
        assert!(!r.passed);
        assert!((r.value + 0.5).abs() < 1e-9, "value {}", r.value);
    }

    // ---- recruits and seed ----

    #[test]
    fn recruits_pass_within_seed_supply() {
        assert!(no_recruits_without_seed(12.0, 5).passed);
        assert!(no_recruits_without_seed(0.0, 0).passed);
    }

    #[test]
    fn recruits_fail_without_seed() {
        let r = no_recruits_without_seed(0.0, 3);
        assert!(!r.passed);
        assert_eq!(r.value, 3.0);
    }

    #[test]
    fn seed_supply_scales_with_block_area_and_mast() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.seed_input_per_m2_yr = 0.001;
        let supply = seed_supply(&stand, 2.0);
        assert!((supply - 0.001 * 64.0 * 64.0 * 2.0).abs() < 1e-9);
    }

    // ---- breast height ----

    #[test]
    fn trees_at_or_above_breast_height_pass() {
        let mut t = base_tree(1);
        t.height_m = BREAST_HEIGHT_M;
        t.crown_base_m = 0.5;
        let r = trees_at_breast_height(&stand_with(vec![t, base_tree(2)]));
        assert!(r.passed, "{}", r.line());
    }

    #[test]
    fn tree_below_breast_height_with_dbh_fails() {
        let mut short = base_tree(4);
        short.height_m = 1.2;
        short.crown_base_m = 0.3;
        let r = trees_at_breast_height(&stand_with(vec![base_tree(1), short]));
        assert!(!r.passed);
        assert_eq!(r.value, 1.0);
    }

    // ---- seedlings ----

    fn seedling_stand(cohorts: Vec<Cohort>) -> Stand {
        let mut s = Stand::empty(Site::default_ne(), 2000);
        s.cohorts = cohorts;
        s
    }

    fn cohort_of(id: u32, born_year: i32, seedlings: Vec<Seedling>) -> Cohort {
        Cohort { id, species: Species::SugarMaple, born_year, seedlings, light_history: Vec::new() }
    }

    fn sd(id: u32, x: f64, y: f64, h: f64) -> Seedling {
        Seedling { id, pos_m: [x, y], height_m: h }
    }

    #[test]
    fn valid_seedlings_pass() {
        let s = seedling_stand(vec![cohort_of(1, 1999, vec![sd(0, 1.0, 1.0, 0.2), sd(1, 2.0, 2.0, 1.36)])]);
        let r = seedlings_valid(&s);
        assert!(r.passed, "{}", r.line());
        assert_eq!(r.value, 0.0);
        assert!(check_stand(&s).iter().any(|c| c.name == "seedlings_valid" && c.passed));
    }

    #[test]
    fn duplicate_seedling_ids_fail() {
        let s = seedling_stand(vec![
            cohort_of(1, 2000, vec![sd(5, 1.0, 1.0, 0.1)]),
            cohort_of(2, 2000, vec![sd(5, 3.0, 3.0, 0.1)]),
        ]);
        let r = seedlings_valid(&s);
        assert!(!r.passed);
        assert_eq!(r.value, 1.0);
    }

    #[test]
    fn seedling_outside_block_fails() {
        let s = seedling_stand(vec![cohort_of(1, 2000, vec![sd(0, 64.0, 1.0, 0.1)])]);
        assert!(!seedlings_valid(&s).passed);
    }

    #[test]
    fn seedling_at_or_above_breast_height_fails() {
        let s = seedling_stand(vec![cohort_of(1, 2000, vec![sd(0, 1.0, 1.0, BREAST_HEIGHT_M)])]);
        assert!(!seedlings_valid(&s).passed);
        let s = seedling_stand(vec![cohort_of(1, 2000, vec![sd(0, 1.0, 1.0, f64::NAN)])]);
        assert!(!seedlings_valid(&s).passed);
    }

    #[test]
    fn cohort_born_after_stand_year_fails() {
        let s = seedling_stand(vec![cohort_of(1, 2001, vec![sd(0, 1.0, 1.0, 0.1)])]);
        assert!(!seedlings_valid(&s).passed);
    }

    // ---- crown cells ----

    #[test]
    fn occupied_cells_inside_crown_geometry_pass() {
        let r = crown_cells_in_geometry(&stand_with(vec![base_tree(1)]));
        assert!(r.passed, "{}", r.line());
        assert_eq!(r.value, 0.0);
    }

    #[test]
    fn foliage_in_a_tree_with_no_crown_volume_fails() {
        let mut bad = base_tree(9);
        bad.crown_radius_m = 0.0; // no crown geometry, but leaf area remains
        let r = crown_cells_in_geometry(&stand_with(vec![bad]));
        assert!(!r.passed);
        assert_eq!(r.value, 9.0); // 3 shells × 3 occupied slices
    }

    // ---- manifest hash ----

    fn manifest(seed: u64, threads: u32) -> Manifest {
        Manifest {
            params_hash: "0123456789abcdef".into(),
            registry_version: "fedcba9876543210".into(),
            git_commit: "unknown".into(),
            build_profile: "release".into(),
            site: "lat=44;F=1;diffuse=0.3;side=64;torus=1".into(),
            initial_stand: "pasture".into(),
            species_config: "sugar_maple,american_beech".into(),
            years: 230,
            step: "annual".into(),
            resolution_m: 1.0,
            tiling: "3x3".into(),
            sun_config: "summer=200;spring=2".into(),
            sky_config: "n=46;rotation=annual".into(),
            seed,
            threads,
            set_values: String::new(),
            stand_min_dbh_cm: 12.7,
        }
    }

    #[test]
    fn manifest_hash_matches_recorded_and_ignores_threads() {
        let m = manifest(42, 8);
        let recorded = m.hash_hex();
        assert!(manifest_hash_consistent(&m, &recorded).passed);
        // Thread count is outside the hash, so a different count keeps the identity.
        assert!(manifest_hash_consistent(&manifest(42, 1), &recorded).passed);
    }

    #[test]
    fn manifest_hash_fails_when_a_hashed_field_changes() {
        let recorded = manifest(42, 8).hash_hex();
        let r = manifest_hash_consistent(&manifest(43, 8), &recorded);
        assert!(!r.passed);
        assert_eq!(r.value, 1.0);
    }
}
