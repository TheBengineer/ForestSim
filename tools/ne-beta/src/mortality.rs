//! Mortality hazard (T24, SPEC §7).
//!
//! Annual death probability is `P = 1 − exp(−λ)`, with
//! `λ_t = λ_starve + λ_bg + λ_size`.
//!
//! * `λ_starve` has the Kobe et al. (1995) shape: a logistic in growth,
//!   written here as a cumulative hazard. Let `η = a_sp + b · G + c · S`, where
//!   `G` is mean NPP history divided by the tree's own annual maintenance cost,
//!   `S = 1 − reserve / C_max(DBH)` is reserve status against the tree's own
//!   reserve cap (empty when the reserve is 0), and `a_sp` is a species
//!   shade-tolerance intercept supplied by the caller. Scaling by the tree's
//!   own cost and cap makes the hazard size-neutral (wave 2 must-fix M7). Then
//!   `λ_starve = ln(1 + e^η)`. This is the rate equivalent of the logistic
//!   annual probability `1 / (1 + e^{−η})`, so it is positive, smooth, and
//!   close to linear in `η` when `η` is large.
//!   The reserve enters once, through `S`. The growth history enters only
//!   through `G`, so the reserve is not counted twice (SPEC §7).
//! * `λ_bg` is one fitted background rate.
//! * `λ_size` is a power law in DBH.
//!
//! Random draws come from [`Stream::Mortality`] (SPEC §2.4). Each tree and
//! year gets one uniform draw. A tree dies when the draw falls below `P`.
//! The cause is split in proportion to each hazard's share of `λ_t`.
//!
//! All coefficients in [`MortalityParams::default`] are placeholders [ph]
//! until they are fitted or sourced.

use crate::output::MortalityCause;
use crate::rng::{u01, Stream};
use crate::state::Tree;

/// Coefficients for the three hazards. Units are noted per field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MortalityParams {
    /// Kobe-shape intercept `a_sp`, dimensionless. Set per species; more negative means more shade tolerant. [ph]
    pub intercept: f64,
    /// Slope `b` on relative NPP `G`, dimensionless. Negative, so lower growth raises the hazard. [ph]
    pub growth_slope: f64,
    /// Slope `c` on reserve status `S` in `[0, 1]`, dimensionless. Positive, so an empty reserve raises the hazard. [ph]
    pub reserve_slope: f64,
    /// Reserve capacity coefficient, g C per cm^exp: `C_max(D) = coef · D^exp`. Must match
    /// `CarbonParams::reserve_cap_coef` (carbon.rs). [ph]
    pub reserve_cap_coef: f64,
    /// Reserve capacity exponent on DBH in cm. Must match `CarbonParams::reserve_cap_exp`. [ph]
    pub reserve_cap_exp: f64,
    /// Maintenance respiration rate on living dry mass, g C per g dry per year. Must match
    /// `CarbonParams::maint_g_c_per_g_dry_yr`. [ph]
    pub maint_g_c_per_g_dry_yr: f64,
    /// Living dry mass per m² of leaf area, foliage plus its fine roots, g dry per m².
    /// `Settings::new` always sets this to `LMA · (1 + root_leaf_ratio)` from the carbon
    /// rows (`lma`, `root_leaf_ratio`), so those two registry rows are the tunables. The
    /// default here (160) is used only when a `MortalityParams` is built by hand. [ph]
    pub foliage_dry_g_per_m2: f64,
    /// Background hazard rate `λ_bg`, per year. One fitted unknown (SPEC §7). [ph]
    pub background_rate_per_yr: f64,
    /// Size hazard rate at `dbh_ref_cm`, per year. [ph]
    pub size_rate_at_ref_per_yr: f64,
    /// DBH at which the size rate equals `size_rate_at_ref_per_yr`, cm. [ph]
    pub dbh_ref_cm: f64,
    /// Exponent on `DBH / dbh_ref_cm` in the size hazard, dimensionless. [ph]
    pub size_exponent: f64,
}

impl Default for MortalityParams {
    fn default() -> Self {
        Self {
            intercept: -5.0,
            growth_slope: -10.0,
            reserve_slope: 10.0,
            reserve_cap_coef: 2.0,
            reserve_cap_exp: 2.0,
            maint_g_c_per_g_dry_yr: 0.02,
            foliage_dry_g_per_m2: 160.0,
            background_rate_per_yr: 0.01,
            size_rate_at_ref_per_yr: 0.005,
            dbh_ref_cm: 50.0,
            size_exponent: 4.0,
        }
    }
}

impl MortalityParams {
    /// Checks that rates and scales are usable.
    pub fn validate(&self) -> Result<(), String> {
        if !(self.background_rate_per_yr >= 0.0 && self.background_rate_per_yr.is_finite()) {
            return Err("background rate must be finite and ≥ 0".into());
        }
        if !(self.size_rate_at_ref_per_yr >= 0.0 && self.size_rate_at_ref_per_yr.is_finite()) {
            return Err("size rate must be finite and ≥ 0".into());
        }
        if !(self.reserve_cap_coef > 0.0 && self.reserve_cap_coef.is_finite()) {
            return Err("reserve cap coefficient must be finite and > 0".into());
        }
        if !(self.reserve_cap_exp.is_finite()) {
            return Err("reserve cap exponent must be finite".into());
        }
        if !(self.maint_g_c_per_g_dry_yr >= 0.0 && self.maint_g_c_per_g_dry_yr.is_finite()) {
            return Err("maintenance rate must be finite and ≥ 0".into());
        }
        if !(self.foliage_dry_g_per_m2 >= 0.0 && self.foliage_dry_g_per_m2.is_finite()) {
            return Err("foliage dry mass per m² must be finite and ≥ 0".into());
        }
        if !(self.dbh_ref_cm > 0.0) {
            return Err("DBH reference must be > 0".into());
        }
        Ok(())
    }
}

/// Hazard rates for one tree in one year, per year. Each component is ≥ 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hazards {
    /// Starvation rate `λ_starve`, per year.
    pub starvation: f64,
    /// Background rate `λ_bg`, per year.
    pub background: f64,
    /// Size rate `λ_size`, per year.
    pub size: f64,
}

impl Hazards {
    /// `λ_t = λ_starve + λ_bg + λ_size`, per year.
    pub fn total_rate(&self) -> f64 {
        self.starvation + self.background + self.size
    }

    /// Annual death probability `P = 1 − exp(−λ_t)`.
    pub fn death_prob(&self) -> f64 {
        rate_to_prob(self.total_rate())
    }
}

/// Annual death probability from a hazard rate: `P = 1 − exp(−λ)`.
/// Uses `expm1`, so small rates keep their precision.
pub fn rate_to_prob(lambda: f64) -> f64 {
    debug_assert!(lambda >= 0.0, "hazard rate must be ≥ 0");
    -(-lambda).exp_m1()
}

/// Hazard rate from an annual death probability: `λ = −ln(1 − P)`. Requires `0 ≤ P < 1`.
pub fn prob_to_rate(p: f64) -> f64 {
    debug_assert!((0.0..1.0).contains(&p), "probability must lie in [0, 1)");
    -(-p).ln_1p()
}

/// Reserve capacity `C_max(D) = reserve_cap_coef · D^reserve_cap_exp`, g C, for DBH `dbh_cm`.
/// Same form as `carbon::reserve_cap_g_c`; the parameters are duplicated here so that this
/// module does not depend on carbon.rs.
pub fn reserve_cap_g_c(dbh_cm: f64, params: &MortalityParams) -> f64 {
    params.reserve_cap_coef * dbh_cm.max(0.0).powf(params.reserve_cap_exp)
}

/// The tree's annual maintenance respiration, g C per year. Maintenance is paid on sapwood
/// plus foliage with its fine roots, as in `carbon::living_dry_g`. Temperature factor is 1.
pub fn maintenance_g_c_per_yr(tree: &Tree, params: &MortalityParams) -> f64 {
    let living_dry_g = tree.sapwood_dry_g + tree.leaf_area_m2() * params.foliage_dry_g_per_m2;
    living_dry_g * params.maint_g_c_per_g_dry_yr
}

/// Mean NPP over the tree's history, each year divided by that tree's own maintenance cost
/// (dimensionless). Negative NPP stays negative. Returns 0 when there is no history, or when
/// the tree has no living tissue to maintain.
pub fn relative_npp(tree: &Tree, params: &MortalityParams) -> f64 {
    let h = &tree.npp_history_g_c;
    if h.is_empty() {
        return 0.0;
    }
    let maint = maintenance_g_c_per_yr(tree, params);
    if !(maint > 0.0) {
        return 0.0;
    }
    let mean = h.iter().sum::<f64>() / h.len() as f64;
    mean / maint
}

/// Reserve status `S = 1 − reserve / C_max(DBH)`, clamped to `[0, 1]`, against the tree's
/// own cap. 0 means full, 1 means empty. An empty reserve (0 or negative) is always `S = 1`.
/// A tree with no capacity (DBH 0) and a positive reserve counts as full, `S = 0`.
pub fn reserve_status(tree: &Tree, params: &MortalityParams) -> f64 {
    if !(tree.reserve_g_c > 0.0) {
        return 1.0;
    }
    let cap = reserve_cap_g_c(tree.dbh_cm, params);
    if !(cap > 0.0) {
        return 0.0;
    }
    (1.0 - tree.reserve_g_c / cap).clamp(0.0, 1.0)
}

/// `λ_starve = ln(1 + e^η)`, with `η = a + b·G + c·S`. Computed stably for large `|η|`.
pub fn starvation_rate(tree: &Tree, params: &MortalityParams) -> f64 {
    let g = relative_npp(tree, params);
    let s = reserve_status(tree, params);
    let eta = params.intercept + params.growth_slope * g + params.reserve_slope * s;
    // ln(1 + e^η) = max(η, 0) + ln(1 + e^{−|η|})
    eta.max(0.0) + (-eta.abs()).exp().ln_1p()
}

/// `λ_bg`, per year. It does not depend on the tree.
pub fn background_rate(params: &MortalityParams) -> f64 {
    params.background_rate_per_yr
}

/// `λ_size = r_ref · (DBH / DBH_ref)^k`, per year. DBH is clamped at 0.
pub fn size_rate(tree: &Tree, params: &MortalityParams) -> f64 {
    let ratio = tree.dbh_cm.max(0.0) / params.dbh_ref_cm;
    params.size_rate_at_ref_per_yr * ratio.powf(params.size_exponent)
}

/// All three hazards for one tree in one year.
pub fn annual_hazards(tree: &Tree, params: &MortalityParams) -> Hazards {
    Hazards {
        starvation: starvation_rate(tree, params),
        background: background_rate(params),
        size: size_rate(tree, params),
    }
}

/// Decides whether a tree dies this year and, if so, why.
///
/// Uses the draw `u01(seed, Stream::Mortality, year, tree_id, 0)`. The tree dies if
/// `u < P`. Given death, `u / P` is uniform on `[0, 1)` and selects the cause in
/// proportion to each hazard's share of `λ_t`.
pub fn decide(seed: u64, year: i32, tree_id: u32, hazards: &Hazards) -> MortalityCause {
    let p = hazards.death_prob();
    let u = u01(seed, Stream::Mortality, year, tree_id as u64, 0);
    if u >= p {
        return MortalityCause::None;
    }
    let total = hazards.total_rate();
    let t = (u / p) * total;
    if t < hazards.starvation {
        MortalityCause::Starvation
    } else if t < hazards.starvation + hazards.background {
        MortalityCause::Background
    } else {
        MortalityCause::Size
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::PerPass;
    use crate::species::Species;
    use crate::state::CrownCells;

    const SEED: u64 = 20_261_208;
    const YEAR: i32 = 2030;

    fn tree(id: u32, dbh_cm: f64, reserve_g_c: f64, npp_history: Vec<f64>) -> Tree {
        sized_tree(id, dbh_cm, 8_000.0, 2.0, reserve_g_c, npp_history)
    }

    /// A tree with explicit sapwood (g dry) and leaf area per crown cell (m²).
    fn sized_tree(
        id: u32,
        dbh_cm: f64,
        sapwood_dry_g: f64,
        la_per_cell_m2: f64,
        reserve_g_c: f64,
        npp_history: Vec<f64>,
    ) -> Tree {
        let mut cells = CrownCells::for_species(Species::SugarMaple);
        let n = cells.n_cells();
        for i in 0..n {
            cells.leaf_area_m2[i] = la_per_cell_m2;
            cells.k_per_m[i] = 0.5;
        }
        Tree {
            id,
            species: Species::SugarMaple,
            x_m: 10.0,
            y_m: 10.0,
            crown_offset_m: [0.0, 0.0],
            height_m: 12.0,
            crown_base_m: 4.0,
            dbh_cm,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g,
            reserve_g_c: reserve_g_c,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![1.0; n], summer: vec![1.0; n], sky: vec![1.0; n] },
            npp_history_g_c: npp_history,
        }
    }

    #[test]
    fn rate_probability_round_trip_and_small_rate_precision() {
        for &lambda in &[0.0, 1e-9, 0.01, 0.1, 1.0, 5.0] {
            let p = rate_to_prob(lambda);
            assert!((prob_to_rate(p) - lambda).abs() < 1e-12 * (1.0 + lambda));
        }
        // expm1 keeps the tiny-rate probability accurate: P ≈ λ for small λ.
        let tiny = 1e-12;
        assert!((rate_to_prob(tiny) - tiny).abs() < 1e-20);
    }

    /// Tree history at `frac` times the tree's own annual maintenance cost, for 5 years.
    fn npp_at_maint_fraction(t: &Tree, p: &MortalityParams, frac: f64) -> Vec<f64> {
        vec![frac * maintenance_g_c_per_yr(t, p); 5]
    }

    #[test]
    fn healthy_tree_has_low_starvation_hazard() {
        let p = MortalityParams::default();
        // NPP equal to its maintenance cost, with a full reserve.
        let base = tree(1, 20.0, 0.0, vec![]);
        let hist = npp_at_maint_fraction(&base, &p, 1.0);
        let t = tree(1, 20.0, reserve_cap_g_c(20.0, &p), hist);
        assert!(starvation_rate(&t, &p) < 0.01);
    }

    #[test]
    fn large_tree_with_healthy_npp_does_not_starve() {
        let p = MortalityParams::default();
        // 60 cm DBH, a large crown, and half its cap in reserve. NPP is 1.5 times maintenance.
        let base = sized_tree(1, 60.0, 150_000.0, 4.0, 0.0, vec![]);
        let hist = npp_at_maint_fraction(&base, &p, 1.5);
        let t = sized_tree(1, 60.0, 150_000.0, 4.0, 0.5 * reserve_cap_g_c(60.0, &p), hist);
        let lambda = starvation_rate(&t, &p);
        assert!(lambda < 1e-3, "λ_starve {lambda}");
    }

    #[test]
    fn seedling_with_negative_npp_and_empty_reserve_starves() {
        let p = MortalityParams::default();
        // A 1 cm seedling with little tissue. It loses carbon equal to its maintenance cost
        // each year, and its reserve is empty.
        let base = sized_tree(1, 1.0, 5.0, 0.01, 0.0, vec![]);
        let hist = npp_at_maint_fraction(&base, &p, -1.0);
        let t = sized_tree(1, 1.0, 5.0, 0.01, 0.0, hist);
        let prob = annual_hazards(&t, &p).death_prob();
        assert!(prob > 0.99, "seedling death probability {prob}");
    }

    #[test]
    fn negative_npp_lowers_relative_npp_and_is_kept_in_history() {
        let p = MortalityParams::default();
        let base = tree(1, 20.0, 0.0, vec![]);
        let m = maintenance_g_c_per_yr(&base, &p);
        let t = tree(1, 20.0, 0.0, vec![m, -3.0 * m]);
        // Mean of +M and −3M is −M, so the relative NPP is −1.
        assert!((relative_npp(&t, &p) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn hazard_is_size_neutral_when_npp_and_reserve_scale_with_the_tree() {
        // Tree B has twice the DBH of tree A. Its sapwood and leaf area are four times
        // larger, so its maintenance cost and reserve cap are also four times larger. When
        // its NPP and reserve are in the same proportion to its own scale, the starvation
        // hazard must be identical.
        let p = MortalityParams::default();
        let cases = [(0.6, 0.4), (-0.3, 0.0), (1.5, 1.0), (0.0, 0.9)];
        for &(npp_frac, res_frac) in &cases {
            let a0 = sized_tree(1, 20.0, 8_000.0, 2.0, 0.0, vec![]);
            let a_hist = npp_at_maint_fraction(&a0, &p, npp_frac);
            let a = sized_tree(1, 20.0, 8_000.0, 2.0, res_frac * reserve_cap_g_c(20.0, &p), a_hist);

            let b0 = sized_tree(2, 40.0, 32_000.0, 8.0, 0.0, vec![]);
            let b_hist = npp_at_maint_fraction(&b0, &p, npp_frac);
            let b = sized_tree(2, 40.0, 32_000.0, 8.0, res_frac * reserve_cap_g_c(40.0, &p), b_hist);

            let ra = starvation_rate(&a, &p);
            let rb = starvation_rate(&b, &p);
            assert!(
                (ra - rb).abs() <= 1e-12 * (1.0 + ra.abs()),
                "npp {npp_frac}, reserve {res_frac}: small {ra}, large {rb}"
            );
        }
    }

    #[test]
    fn reserve_status_is_empty_at_zero_and_full_at_cap() {
        let p = MortalityParams::default();
        let empty = tree(1, 20.0, 0.0, vec![]);
        assert_eq!(reserve_status(&empty, &p), 1.0);
        let full = tree(2, 20.0, reserve_cap_g_c(20.0, &p), vec![]);
        assert!(reserve_status(&full, &p).abs() < 1e-12);
        let over = tree(3, 20.0, 10.0 * reserve_cap_g_c(20.0, &p), vec![]);
        assert_eq!(reserve_status(&over, &p), 0.0);
    }

    #[test]
    fn reserve_cap_matches_carbon_form() {
        // C_max = 2 · D² g C, the same as CarbonParams::default().
        let p = MortalityParams::default();
        assert!((reserve_cap_g_c(20.0, &p) - 800.0).abs() < 1e-12);
    }

    #[test]
    fn starvation_rises_as_growth_falls_and_reserve_empties() {
        let p = MortalityParams::default();
        let healthy = tree(1, 20.0, 1_000.0, vec![200.0; 5]);
        let low_growth = tree(2, 20.0, 1_000.0, vec![-50.0; 5]);
        let empty = tree(3, 20.0, 0.0, vec![200.0; 5]);
        let base = starvation_rate(&healthy, &p);
        assert!(starvation_rate(&low_growth, &p) > base);
        assert!(starvation_rate(&empty, &p) > base);
    }

    #[test]
    fn starving_tree_with_empty_reserve_dies_almost_surely() {
        let p = MortalityParams::default();
        let t = tree(1, 20.0, 0.0, vec![-200.0; 5]);
        let prob = annual_hazards(&t, &p).death_prob();
        assert!(prob > 0.99, "starving tree death probability {prob}");
    }

    #[test]
    fn starving_tree_dies_within_reserve_horizon() {
        // 20 cm DBH: reserve at its cap, 800 g C. Deficit 200 g C/yr, so the reserve lasts
        // H = 4 years. Track 10^4 trees with independent draws. Nearly all must be dead by H.
        let p = MortalityParams::default();
        let deficit = 200.0;
        let horizon = 4;
        let n = 10_000u32;
        let mut alive = 0usize;
        for id in 0..n {
            let mut t = tree(id, 20.0, reserve_cap_g_c(20.0, &p), vec![-deficit; 5]);
            let mut dead = false;
            for y in 0..horizon {
                let h = annual_hazards(&t, &p);
                if decide(SEED, YEAR + y, t.id, &h) != MortalityCause::None {
                    dead = true;
                    break;
                }
                t.reserve_g_c -= deficit;
            }
            if !dead {
                alive += 1;
            }
        }
        let frac_alive = alive as f64 / n as f64;
        assert!(frac_alive < 0.01, "{frac_alive} of trees survived the reserve horizon");
    }

    #[test]
    fn background_rate_is_recovered_within_five_percent() {
        let p = MortalityParams {
            background_rate_per_yr: 0.1,
            size_rate_at_ref_per_yr: 0.0,
            ..MortalityParams::default()
        };
        let h = Hazards { starvation: 0.0, background: background_rate(&p), size: 0.0 };
        let n = 100_000u32;
        let mut dead = 0usize;
        for id in 0..n {
            match decide(SEED, YEAR, id, &h) {
                MortalityCause::None => {}
                MortalityCause::Background => dead += 1,
                other => panic!("unexpected cause {other:?}"),
            }
        }
        let p_hat = dead as f64 / n as f64;
        let rate_hat = prob_to_rate(p_hat);
        let rel_err = (rate_hat - 0.1).abs() / 0.1;
        assert!(rel_err < 0.05, "recovered rate {rate_hat}, relative error {rel_err}");
    }

    #[test]
    fn size_rate_follows_power_law_and_reference() {
        let p = MortalityParams::default();
        let at_ref = size_rate(&tree(1, p.dbh_ref_cm, 500.0, vec![]), &p);
        assert!((at_ref - p.size_rate_at_ref_per_yr).abs() < 1e-15);
        let small = size_rate(&tree(2, 10.0, 500.0, vec![]), &p);
        let large = size_rate(&tree(3, 80.0, 500.0, vec![]), &p);
        assert!(large > at_ref && at_ref > small);
    }

    #[test]
    fn zero_hazard_never_kills() {
        let h = Hazards { starvation: 0.0, background: 0.0, size: 0.0 };
        for id in 0..1_000u32 {
            assert_eq!(decide(SEED, YEAR, id, &h), MortalityCause::None);
        }
    }

    #[test]
    fn cause_split_follows_hazard_shares() {
        // Starvation and size each carry half of λ_t, so deaths should split about evenly.
        let h = Hazards { starvation: 0.1, background: 0.0, size: 0.1 };
        let n = 100_000u32;
        let (mut s, mut z, mut b) = (0usize, 0usize, 0usize);
        for id in 0..n {
            match decide(SEED, YEAR, id, &h) {
                MortalityCause::Starvation => s += 1,
                MortalityCause::Size => z += 1,
                MortalityCause::Background => b += 1,
                MortalityCause::None => {}
            }
        }
        assert_eq!(b, 0);
        let share = s as f64 / (s + z) as f64;
        assert!((share - 0.5).abs() < 0.02, "starvation share {share}");
    }

    #[test]
    fn decisions_are_deterministic_per_counter() {
        let h = Hazards { starvation: 0.3, background: 0.05, size: 0.02 };
        for id in 0..200u32 {
            assert_eq!(decide(SEED, YEAR, id, &h), decide(SEED, YEAR, id, &h));
        }
    }

    #[test]
    fn default_params_validate() {
        assert!(MortalityParams::default().validate().is_ok());
        let bad = MortalityParams { background_rate_per_yr: -0.1, ..MortalityParams::default() };
        assert!(bad.validate().is_err());
        let bad_cap = MortalityParams { reserve_cap_coef: 0.0, ..MortalityParams::default() };
        assert!(bad_cap.validate().is_err());
        let bad_maint = MortalityParams { maint_g_c_per_g_dry_yr: -1.0, ..MortalityParams::default() };
        assert!(bad_maint.validate().is_err());
    }
}

impl MortalityParams {
    /// Mortality parameters from the registry. Names that are not in the registry
    /// take the `Default` value. The reserve, maintenance and background terms are
    /// set by `Settings::new` from the carbon and background parameters.
    pub fn from_params(p: &crate::params::Params) -> Result<MortalityParams, String> {
        let d = MortalityParams::default();
        Ok(MortalityParams {
            intercept: p.value_or("mort_intercept", d.intercept)?,
            growth_slope: p.value_or("mort_growth_slope", d.growth_slope)?,
            reserve_slope: p.value_or("mort_reserve_slope", d.reserve_slope)?,
            size_rate_at_ref_per_yr: p.value_or("mort_size_rate_at_ref", d.size_rate_at_ref_per_yr)?,
            dbh_ref_cm: p.value_or("mort_dbh_ref_cm", d.dbh_ref_cm)?,
            size_exponent: p.value_or("mort_size_exponent", d.size_exponent)?,
            ..d
        })
    }
}
