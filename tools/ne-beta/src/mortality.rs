//! Mortality hazard (T24, SPEC §7).
//!
//! Annual death probability is `P = 1 − exp(−λ)`, with
//! `λ_t = λ_starve + λ_bg + λ_size`.
//!
//! * `λ_starve` has the Kobe et al. (1995) shape: a logistic in growth,
//!   written here as a cumulative hazard. Let `η = a_sp + b · G + c · S`, where
//!   `G` is relative NPP history, `S` is reserve status, and `a_sp` is a
//!   species shade-tolerance intercept supplied by the caller. Then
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
    /// Reserve that counts as full, g C. Scales both `S` and `G`. [ph]
    pub reserve_ref_g_c: f64,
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
            reserve_ref_g_c: 1_000.0,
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
        if !(self.reserve_ref_g_c > 0.0) {
            return Err("reserve reference must be > 0".into());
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

/// Mean NPP over the tree's history, relative to the reserve reference (dimensionless).
/// Returns 0 when there is no history.
pub fn relative_npp(tree: &Tree, params: &MortalityParams) -> f64 {
    let h = &tree.npp_history_g_c;
    if h.is_empty() {
        return 0.0;
    }
    let mean = h.iter().sum::<f64>() / h.len() as f64;
    mean / params.reserve_ref_g_c
}

/// Reserve status `S = 1 − reserve / reference`, clamped to `[0, 1]`.
/// 0 means full, 1 means empty.
pub fn reserve_status(tree: &Tree, params: &MortalityParams) -> f64 {
    (1.0 - tree.reserve_g_c / params.reserve_ref_g_c).clamp(0.0, 1.0)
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
        let mut cells = CrownCells::for_species(Species::SugarMaple);
        let n = cells.n_cells();
        for i in 0..n {
            cells.leaf_area_m2[i] = 2.0;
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
            sapwood_dry_g: 8_000.0,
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

    #[test]
    fn healthy_tree_has_low_starvation_hazard() {
        let p = MortalityParams::default();
        // NPP 200 g C/yr against a 1000 g C reference, with a full reserve.
        let t = tree(1, 20.0, 1_000.0, vec![200.0; 5]);
        assert!(starvation_rate(&t, &p) < 0.01);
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
        // Reserve 1000 g C, deficit 200 g C/yr, so the reserve lasts H = 5 years.
        // Track 10^4 trees with independent draws. Nearly all must be dead by H.
        let p = MortalityParams::default();
        let deficit = 200.0;
        let horizon = 5;
        let n = 10_000u32;
        let mut alive = 0usize;
        for id in 0..n {
            let mut t = tree(id, 20.0, 1_000.0, vec![-deficit; 5]);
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
    }
}
