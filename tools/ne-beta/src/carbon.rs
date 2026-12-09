//! Carbon budget per substep (T20; SPEC §3, §4, §12 items 5–6).
//!
//! One substep is one light pass (spring, summer, sky). Within a substep:
//!
//! 1. Each crown cell turns its absorbed light into gross photosynthesis with a
//!    non-rectangular hyperbola (branch rule R4, default form).
//! 2. Maintenance respiration is paid on living tissue: sapwood plus fine roots.
//!    The root share is folded into the leaf cost: roots scale with leaves
//!    (`root_leaf_ratio`), so no separate uptake term exists (SPEC §4, §12 item 6).
//! 3. A surplus fills the reserve up to `C_max(D)` first, then pays for growth
//!    and its construction respiration. A deficit draws on the reserve. Any
//!    part the reserve cannot cover is reported as a catabolic debt drawn from
//!    structural tissue (the starvation signal; SPEC §7).
//!
//! Closure, per substep (g C):
//! `assimilation + reserve_in + debt = maintenance + construction + growth + reserve_out`.
//!
//! Units: light in FSE m² per pass (absorbed) converted to mol PAR with
//! `par_mol_per_fse_m2`; carbon in g C; dry mass in g; leaf area in m²; DBH in cm.
//!
//! Every numeric default in [`CarbonParams::default`] is a placeholder `[ph]`
//! pending the registry (T30). They are fixtures, not sourced values.

use crate::light::{Pass, PerPass};
use crate::state::Tree;

/// Non-rectangular hyperbola light response (SPEC §3, branch rule R4).
///
/// Units: `alpha` in g C per mol PAR; `amax` in g C per m² leaf per substep;
/// `theta` dimensionless, in `[0, 1]` (0 gives the rectangular hyperbola).
#[derive(Clone, Debug, PartialEq)]
pub struct LightResponse {
    /// Initial slope, g C per mol PAR.
    pub alpha: f64,
    /// Light-saturated gross photosynthesis, g C per m² leaf per substep.
    pub amax: f64,
    /// Curvature, dimensionless, in `[0, 1]`.
    pub theta: f64,
}

/// Gross photosynthesis per m² of leaf, g C, for irradiance `i` in mol PAR per m² leaf.
///
/// Solves `θA² − (αI + Am)A + αI·Am = 0` for the smaller root. It is evaluated
/// as `2αI·Am / (αI + Am + √disc)`, which is stable as θ → 0.
pub fn non_rectangular_hyperbola(i: f64, r: &LightResponse) -> f64 {
    if !(i > 0.0) || !(r.amax > 0.0) || !(r.alpha > 0.0) {
        return 0.0;
    }
    let ai = r.alpha * i;
    let s = ai + r.amax;
    let disc = (s * s - 4.0 * r.theta * ai * r.amax).max(0.0);
    2.0 * ai * r.amax / (s + disc.sqrt())
}

/// Carbon parameters for this module. Every default is a placeholder `[ph]`.
#[derive(Clone, Debug, PartialEq)]
pub struct CarbonParams {
    /// Quantum efficiency in carbon units, g C per mol PAR. `[ph]` (0.05 mol C per mol photon).
    pub alpha_g_c_per_mol: f64,
    /// Light-saturated gross photosynthesis per m² leaf per leaf-on year at F = 1,
    /// g C m⁻² yr⁻¹. Split over substeps by `duration_frac`. `[ph]`
    pub amax_ref_g_c_m2_yr: f64,
    /// Non-rectangular hyperbola curvature, dimensionless in `[0, 1]`. `[ph]`
    pub theta: f64,
    /// Exponent b in `Amax = Amax_ref · F^b` (SPEC §12 item 5). Default 1.
    pub fertility_exp: f64,
    /// Full-sun PAR per FSE m² for each pass, mol PAR per FSE m². `[ph]`
    pub par_mol_per_fse_m2: PerPass<f64>,
    /// Share of the year in each substep. Sums to 1. `[ph]`
    pub duration_frac: PerPass<f64>,
    /// Maintenance respiration rate on living dry mass, g C per g dry per year. `[ph]`
    pub maint_g_c_per_g_dry_yr: f64,
    /// Fine-root to leaf mass ratio ρ_R (SPEC §4). Fitted range 0.5–1.5; default 1.0. `[ph]`
    pub root_leaf_ratio: f64,
    /// Leaf mass per leaf area, g dry m⁻². `[ph]`
    pub lma_g_m2: f64,
    /// Carbon per unit dry mass, g C per g dry. Standard 0.5.
    pub carbon_fraction: f64,
    /// Construction respiration per g C of new tissue, g C per g C. `[ph]`
    pub construction_cost: f64,
    /// Branch-to-leaf mass ratio (Opus decision Q4). `[ph]`
    pub branch_leaf_ratio: f64,
    /// Reserve capacity coefficient, g C per cm^exp. `C_max(D) = coef · D^exp`. `[ph]`
    pub reserve_cap_coef: f64,
    /// Reserve capacity exponent on DBH in cm. `[ph]`
    pub reserve_cap_exp: f64,
}

impl Default for CarbonParams {
    fn default() -> Self {
        CarbonParams {
            alpha_g_c_per_mol: 0.6,
            amax_ref_g_c_m2_yr: 450.0,
            theta: 0.7,
            fertility_exp: 1.0,
            par_mol_per_fse_m2: PerPass { spring: 600.0, summer: 2400.0, sky: 1200.0 },
            duration_frac: PerPass { spring: 0.2, summer: 0.6, sky: 0.2 },
            maint_g_c_per_g_dry_yr: 0.02,
            root_leaf_ratio: 1.0,
            lma_g_m2: 80.0,
            carbon_fraction: 0.5,
            construction_cost: 0.25,
            branch_leaf_ratio: 0.5,
            reserve_cap_coef: 2.0,
            reserve_cap_exp: 2.0,
        }
    }
}

/// Site-level inputs to the carbon budget.
#[derive(Clone, Debug, PartialEq)]
pub struct CarbonEnv {
    /// Fertility F, dimensionless (`Site::fertility`).
    pub fertility: f64,
    /// Multiplier on maintenance respiration (Q10-type term). 1.0 at the reference temperature.
    pub temp_factor: f64,
}

impl Default for CarbonEnv {
    fn default() -> Self {
        CarbonEnv { fertility: 1.0, temp_factor: 1.0 }
    }
}

/// Light response for one substep: `Amax` is the leaf-on rate scaled by the
/// substep's duration and by fertility.
pub fn response_for(pass: Pass, p: &CarbonParams, env: &CarbonEnv) -> LightResponse {
    LightResponse {
        alpha: p.alpha_g_c_per_mol,
        amax: p.amax_ref_g_c_m2_yr * p.duration_frac.get(pass) * env.fertility.powf(p.fertility_exp),
        theta: p.theta,
    }
}

/// Gross photosynthesis of one crown cell in one substep, g C.
///
/// `absorbed_fse_m2` is the cell's absorbed light for this pass, FSE m².
/// Returns 0 when the cell has no leaf area.
pub fn cell_assimilation(
    absorbed_fse_m2: f64,
    leaf_area_m2: f64,
    pass: Pass,
    p: &CarbonParams,
    env: &CarbonEnv,
) -> f64 {
    if !(leaf_area_m2 > 0.0) || !(absorbed_fse_m2 > 0.0) {
        return 0.0;
    }
    let i_mol_per_m2 = absorbed_fse_m2 * p.par_mol_per_fse_m2.get(pass) / leaf_area_m2;
    non_rectangular_hyperbola(i_mol_per_m2, &response_for(pass, p, env)) * leaf_area_m2
}

/// Reserve capacity `C_max(D)`, g C, for a tree of DBH `dbh_cm`.
pub fn reserve_cap_g_c(dbh_cm: f64, p: &CarbonParams) -> f64 {
    p.reserve_cap_coef * dbh_cm.max(0.0).powf(p.reserve_cap_exp)
}

/// Dry mass of foliage plus the fine roots that scale with it, g, for `leaf_area_m2`.
pub fn foliage_and_root_dry_g(leaf_area_m2: f64, p: &CarbonParams) -> f64 {
    leaf_area_m2 * p.lma_g_m2 * (1.0 + p.root_leaf_ratio)
}

/// Living dry mass of a tree, g: sapwood plus foliage plus fine roots.
pub fn living_dry_g(tree: &Tree, p: &CarbonParams) -> f64 {
    tree.sapwood_dry_g + foliage_and_root_dry_g(tree.leaf_area_m2(), p)
}

/// One-time construction carbon of new foliage and its fine roots, g C per m² leaf
/// (including construction respiration).
pub fn foliage_build_g_c_per_m2(p: &CarbonParams) -> f64 {
    (1.0 + p.root_leaf_ratio) * p.lma_g_m2 * p.carbon_fraction * (1.0 + p.construction_cost)
}

/// Annual maintenance of foliage and its fine roots, g C per m² leaf per year.
pub fn foliage_maint_g_c_per_m2_yr(p: &CarbonParams) -> f64 {
    p.maint_g_c_per_g_dry_yr * (1.0 + p.root_leaf_ratio) * p.lma_g_m2
}

/// Branch construction carbon per m² leaf, g C (Opus decision Q4:
/// `c_br = branch_leaf_ratio × LMA × construction_cost`, taken literally).
pub fn branch_cost_g_c_per_m2(p: &CarbonParams) -> f64 {
    p.branch_leaf_ratio * p.lma_g_m2 * p.construction_cost
}

/// Result of one carbon substep. All carbon in g C.
#[derive(Clone, Debug, PartialEq)]
pub struct SubstepBudget {
    /// Pass that set this substep.
    pub pass: Pass,
    /// Gross photosynthesis, summed over cells.
    pub assimilation_g_c: f64,
    /// Maintenance respiration on living tissue.
    pub maintenance_g_c: f64,
    /// Construction respiration on new growth.
    pub construction_g_c: f64,
    /// Carbon used for new tissue (before construction respiration).
    pub growth_g_c: f64,
    /// Reserve before the substep.
    pub reserve_in_g_c: f64,
    /// Reserve after the substep.
    pub reserve_out_g_c: f64,
    /// Catabolic debt drawn from structural tissue when the reserve cannot cover maintenance.
    pub debt_g_c: f64,
    /// Net primary production of this substep: assimilation − maintenance − construction.
    pub npp_g_c: f64,
    /// Gross photosynthesis per crown cell, g C. Length `n_cells`.
    pub cell_assimilation_g_c: Vec<f64>,
    /// `lhs − rhs` of the closure identity. Must be within 1e-9 g C.
    pub closure_residual_g_c: f64,
}

/// Run one carbon substep for `tree` and update its reserve.
///
/// `absorbed` is the tree's absorbed FSE m² per cell for this pass (length
/// `n_cells`). The tree's structure is not changed here; growth is returned for
/// the allocation step (T22) to place.
///
/// Panics if `absorbed.len() != tree.cells.n_cells()`.
pub fn run_substep(
    tree: &mut Tree,
    absorbed: &[f64],
    pass: Pass,
    p: &CarbonParams,
    env: &CarbonEnv,
) -> SubstepBudget {
    let n = tree.cells.n_cells();
    assert_eq!(absorbed.len(), n, "absorbed light must have one value per crown cell");

    let cell_a: Vec<f64> = (0..n)
        .map(|i| cell_assimilation(absorbed[i], tree.cells.leaf_area_m2[i], pass, p, env))
        .collect();
    let assim: f64 = cell_a.iter().sum();
    let maint = living_dry_g(tree, p)
        * p.maint_g_c_per_g_dry_yr
        * p.duration_frac.get(pass)
        * env.temp_factor;

    let c = p.construction_cost;
    let r_in = tree.reserve_g_c;
    let cap = reserve_cap_g_c(tree.dbh_cm, p);
    let n_bal = assim - maint;

    let (r_out, growth, constr, debt) = if n_bal >= 0.0 {
        // Surplus: fill the reserve to its cap first, then pay for growth and construction.
        let fill = n_bal.min((cap - r_in).max(0.0));
        let surplus = n_bal - fill;
        let growth = surplus / (1.0 + c);
        (r_in + fill, growth, c * growth, 0.0)
    } else {
        // Deficit: draw on the reserve; the rest is a catabolic debt.
        let draw = (-n_bal).min(r_in);
        (r_in - draw, 0.0, 0.0, -n_bal - draw)
    };

    let lhs = assim + r_in + debt;
    let rhs = maint + constr + growth + r_out;
    tree.reserve_g_c = r_out;

    SubstepBudget {
        pass,
        assimilation_g_c: assim,
        maintenance_g_c: maint,
        construction_g_c: constr,
        growth_g_c: growth,
        reserve_in_g_c: r_in,
        reserve_out_g_c: r_out,
        debt_g_c: debt,
        npp_g_c: assim - maint - constr,
        cell_assimilation_g_c: cell_a,
        closure_residual_g_c: lhs - rhs,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::Species;
    use crate::state::CrownCells;

    fn tree_with(la_per_cell: f64, reserve: f64, dbh: f64) -> Tree {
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
            dbh_cm: dbh,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: reserve,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    /// Absorbed FSE m² per cell: a fraction `f` of each cell's leaf area.
    fn absorbed_frac(t: &Tree, f: f64) -> Vec<f64> {
        t.cells.leaf_area_m2.iter().map(|a| a * f).collect()
    }

    #[test]
    fn hyperbola_limits() {
        let r = LightResponse { alpha: 0.6, amax: 100.0, theta: 0.7 };
        assert_eq!(non_rectangular_hyperbola(0.0, &r), 0.0);
        assert_eq!(non_rectangular_hyperbola(-5.0, &r), 0.0);
        // Saturates towards amax and never exceeds it.
        let high = non_rectangular_hyperbola(1.0e9, &r);
        assert!((high - 100.0).abs() < 1e-3 && high <= 100.0);
        // Monotone increasing in light.
        let mut prev = 0.0;
        for k in 1..200 {
            let a = non_rectangular_hyperbola(k as f64, &r);
            assert!(a >= prev);
            prev = a;
        }
        // theta = 0 is the rectangular hyperbola.
        let rect = LightResponse { theta: 0.0, ..r.clone() };
        let i = 37.0;
        let expect = 0.6 * i * 100.0 / (0.6 * i + 100.0);
        assert!((non_rectangular_hyperbola(i, &rect) - expect).abs() < 1e-12);
        // Initial slope is alpha for any theta.
        let slope = non_rectangular_hyperbola(1e-7, &r) / 1e-7;
        assert!((slope - 0.6).abs() < 1e-5);
    }

    #[test]
    fn hyperbola_satisfies_quadratic() {
        let r = LightResponse { alpha: 0.6, amax: 90.0, theta: 0.9 };
        for &i in &[1.0, 50.0, 400.0] {
            let a = non_rectangular_hyperbola(i, &r);
            let ai = r.alpha * i;
            let resid = r.theta * a * a - (ai + r.amax) * a + ai * r.amax;
            assert!(resid.abs() < 1e-9, "residual {resid} at I = {i}");
        }
    }

    #[test]
    fn closure_within_1e9_over_many_substeps() {
        let p = CarbonParams::default();
        let mut tree = tree_with(2.0, 300.0, 15.0);
        let levels = [0.0, 0.001, 0.05, 0.3, 0.9, 1.0];
        let passes = [Pass::Spring, Pass::Summer, Pass::Sky];
        let mut worst = 0.0_f64;
        for year in 0..40 {
            for (k, &pass) in passes.iter().enumerate() {
                let f = levels[(year + k) % levels.len()];
                let env = CarbonEnv { fertility: 0.75 + 0.5 * ((year % 3) as f64) / 2.0, temp_factor: 1.0 + 0.1 * k as f64 };
                let abs = absorbed_frac(&tree, f);
                let b = run_substep(&mut tree, &abs, pass, &p, &env);
                worst = worst.max(b.closure_residual_g_c.abs());
                assert!(b.reserve_out_g_c >= -1e-12);
                // The reserve never rises above its cap (it may already sit above it).
                let bound = reserve_cap_g_c(tree.dbh_cm, &p).max(b.reserve_in_g_c);
                assert!(b.reserve_out_g_c <= bound + 1e-9);
            }
        }
        assert!(worst <= 1e-9, "closure residual {worst} g C");
    }

    #[test]
    fn closure_holds_with_zero_and_full_reserve() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        for &reserve in &[0.0, 1.0, 5000.0] {
            for &f in &[0.0, 0.2, 1.0] {
                let mut tree = tree_with(1.0, reserve, 20.0);
                let abs = absorbed_frac(&tree, f);
                let b = run_substep(&mut tree, &abs, Pass::Summer, &p, &env);
                assert!(b.closure_residual_g_c.abs() <= 1e-9, "reserve {reserve}, f {f}");
            }
        }
    }

    #[test]
    fn zero_assimilation_tree_shows_no_growth() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_with(2.0, 400.0, 15.0);
        let zero = vec![0.0; tree.cells.n_cells()];
        let mut reserve_prev = tree.reserve_g_c;
        for &pass in &Pass::ALL {
            let b = run_substep(&mut tree, &zero, pass, &p, &env);
            assert_eq!(b.assimilation_g_c, 0.0);
            assert_eq!(b.growth_g_c, 0.0, "no growth without assimilation");
            assert_eq!(b.construction_g_c, 0.0);
            assert!(b.npp_g_c < 0.0, "NPP must be negative with no assimilation");
            assert!(tree.reserve_g_c < reserve_prev, "reserve pays maintenance");
            reserve_prev = tree.reserve_g_c;
            assert!(b.closure_residual_g_c.abs() <= 1e-9);
        }
    }

    #[test]
    fn zero_assimilation_with_empty_reserve_records_debt() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_with(2.0, 0.0, 15.0);
        let zero = vec![0.0; tree.cells.n_cells()];
        let b = run_substep(&mut tree, &zero, Pass::Summer, &p, &env);
        assert_eq!(b.growth_g_c, 0.0);
        assert!((b.debt_g_c - b.maintenance_g_c).abs() < 1e-12);
        assert_eq!(tree.reserve_g_c, 0.0);
        assert!(b.closure_residual_g_c.abs() <= 1e-9);
    }

    #[test]
    fn positive_assimilation_grows_and_npp_matches_definition() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_with(2.0, 0.0, 15.0);
        let abs = absorbed_frac(&tree, 0.5);
        let b = run_substep(&mut tree, &abs, Pass::Summer, &p, &env);
        assert!(b.assimilation_g_c > 0.0);
        assert!(b.growth_g_c > 0.0);
        assert!((b.npp_g_c - (b.assimilation_g_c - b.maintenance_g_c - b.construction_g_c)).abs() < 1e-12);
        assert!((b.construction_g_c - p.construction_cost * b.growth_g_c).abs() < 1e-12);
    }

    #[test]
    fn reserve_fills_to_cap_before_growth() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let dbh = 15.0;
        let cap = reserve_cap_g_c(dbh, &p);
        let mut tree = tree_with(4.0, 0.0, dbh);
        let abs = absorbed_frac(&tree, 1.0);
        let b = run_substep(&mut tree, &abs, Pass::Summer, &p, &env);
        // Surplus is large enough to fill the reserve, so the reserve ends at the cap.
        assert!((tree.reserve_g_c - cap).abs() < 1e-9);
        assert!(b.growth_g_c > 0.0);
        // With the reserve full, the next surplus goes to growth and the reserve does not exceed the cap.
        let b2 = run_substep(&mut tree, &abs, Pass::Summer, &p, &env);
        assert!(tree.reserve_g_c <= cap + 1e-9);
        assert!(b2.growth_g_c > 0.0);
        assert!(b2.closure_residual_g_c.abs() <= 1e-9);
    }

    #[test]
    fn cell_assimilation_is_zero_without_leaves_and_sums_to_tree_total() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_with(2.0, 100.0, 15.0);
        tree.cells.leaf_area_m2[0] = 0.0;
        let abs = absorbed_frac(&tree, 0.4);
        let b = run_substep(&mut tree, &abs, Pass::Spring, &p, &env);
        assert_eq!(b.cell_assimilation_g_c[0], 0.0);
        let sum: f64 = b.cell_assimilation_g_c.iter().sum();
        assert!((sum - b.assimilation_g_c).abs() < 1e-9);
    }

    #[test]
    fn fertility_scales_capacity() {
        let p = CarbonParams::default();
        let lo = CarbonEnv { fertility: 0.75, temp_factor: 1.0 };
        let hi = CarbonEnv { fertility: 1.25, temp_factor: 1.0 };
        let r_lo = response_for(Pass::Summer, &p, &lo);
        let r_hi = response_for(Pass::Summer, &p, &hi);
        assert!((r_hi.amax / r_lo.amax - 1.25 / 0.75).abs() < 1e-12);
    }

    #[test]
    #[should_panic]
    fn length_mismatch_panics() {
        let p = CarbonParams::default();
        let env = CarbonEnv::default();
        let mut tree = tree_with(1.0, 0.0, 15.0);
        run_substep(&mut tree, &[1.0], Pass::Summer, &p, &env);
    }
}
