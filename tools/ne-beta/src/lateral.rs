//! Lateral crown growth (T23). SPEC §12 item 4.
//!
//! Each year the crown centre moves toward the side that received the most
//! light:
//!
//! `Δc = φ · e · g · (1 − (θ/θ_max)²)`
//!
//! with `g = Σ E_c û_c / Σ E_c` (the light-weighted unit direction), `e = max(ΔH, e_min)`,
//! and `θ` the trunk-lean angle of the crown centre from the stem base. The factor
//! is clamped at zero, and the centre is capped at lean `θ_max`, so it can never
//! move past the limit. φ, e_min and θ_max are placeholders (`[ph]`, SPEC §12
//! item 4, to be checked against Muth & Bazzaz 2002). They are parameters here,
//! not constants.
//!
//! Units: m, m yr⁻¹, degrees for the lean angle. Offsets and vectors are
//! `[east, north]` in m.

/// Parameters of the lateral rule. Placeholders until sourced (SPEC §12 item 4).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LateralParams {
    /// Plasticity φ, dimensionless. Placeholder 0.3.
    pub phi: f64,
    /// Floor on the height-growth term, m yr⁻¹. Placeholder 0.1.
    pub e_min_m_yr: f64,
    /// Maximum trunk-lean angle θ_max, degrees. Placeholder 10°.
    pub theta_max_deg: f64,
    /// Exponent of the lean penalty `1 − (θ/θ_max)^n`. 2 in the SPEC formula. `[ph]`
    pub penalty_exp: f64,
    /// Rim directions sampled for the lateral light (registry `lateral_sectors`). Default 8.
    pub sectors: usize,
}

impl Default for LateralParams {
    /// SPEC §12 item 4 placeholders: φ = 0.3, e_min = 0.1 m/yr, θ_max = 10°.
    fn default() -> Self {
        LateralParams { phi: 0.3, e_min_m_yr: 0.1, theta_max_deg: 10.0, penalty_exp: 2.0, sectors: 8 }
    }
}

impl LateralParams {
    /// Check the domains. φ and e_min must be ≥ 0; θ_max must lie in (0, 90).
    pub fn validate(&self) -> Result<(), String> {
        if !(self.phi.is_finite() && self.phi >= 0.0) {
            return Err("φ must be finite and ≥ 0".into());
        }
        if !(self.e_min_m_yr.is_finite() && self.e_min_m_yr >= 0.0) {
            return Err("e_min must be finite and ≥ 0".into());
        }
        if !(self.theta_max_deg.is_finite() && self.theta_max_deg > 0.0 && self.theta_max_deg < 90.0) {
            return Err("θ_max must lie in (0°, 90°)".into());
        }
        if self.sectors < 1 {
            return Err("lateral sectors must be at least 1".into());
        }
        Ok(())
    }
}

/// Light seen by one crown cell: absorbed light `E_c` and the unit horizontal
/// direction `û_c` from the crown centre toward that cell, as `[east, north]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightSide {
    /// Absorbed light in the cell, FSE m² (any consistent unit; only ratios matter).
    pub e: f64,
    /// Unit horizontal direction, `[east, north]`.
    pub dir: [f64; 2],
}

/// Light-weighted direction `g = Σ E_c û_c / Σ E_c`. The magnitude is at most 1.
/// Returns `[0, 0]` when the crown absorbs no light.
pub fn light_asymmetry(cells: &[LightSide]) -> [f64; 2] {
    let total: f64 = cells.iter().map(|c| c.e).sum();
    if !(total > 0.0) {
        return [0.0, 0.0];
    }
    let mut g = [0.0, 0.0];
    for c in cells {
        g[0] += c.e * c.dir[0];
        g[1] += c.e * c.dir[1];
    }
    [g[0] / total, g[1] / total]
}

/// Trunk-lean angle of the crown centre from the stem base, degrees:
/// `atan(|c| / H)`.
pub fn lean_angle_deg(offset_m: [f64; 2], height_m: f64) -> f64 {
    assert!(height_m.is_finite() && height_m > 0.0, "height must be finite and > 0");
    let horiz = offset_m[0].hypot(offset_m[1]);
    (horiz / height_m).atan().to_degrees()
}

/// The year's crown-centre displacement `Δc`, m, before the lean cap.
///
/// `offset_m` is the current crown centre relative to the stem base, `height_m`
/// the current height, `delta_h_m` the height growth this year (m), and `cells`
/// the light seen by the crown this year.
pub fn crown_shift_m(
    offset_m: [f64; 2],
    height_m: f64,
    delta_h_m: f64,
    cells: &[LightSide],
    params: &LateralParams,
) -> [f64; 2] {
    assert!(delta_h_m.is_finite(), "height growth must be finite");
    let theta = lean_angle_deg(offset_m, height_m);
    let theta_max = params.theta_max_deg;
    let penalty = (1.0 - (theta / theta_max).powf(params.penalty_exp)).max(0.0);
    let e = delta_h_m.max(params.e_min_m_yr);
    let g = light_asymmetry(cells);
    let k = params.phi * e * penalty;
    [k * g[0], k * g[1]]
}

/// Crown-centre offset after one year: the current offset plus `Δc`, capped so
/// the lean never exceeds `θ_max` (`|c| ≤ H · tan θ_max`).
pub fn advance_offset(
    offset_m: [f64; 2],
    height_m: f64,
    delta_h_m: f64,
    cells: &[LightSide],
    params: &LateralParams,
) -> [f64; 2] {
    assert!(params.validate().is_ok(), "invalid lateral parameters");
    assert!(height_m.is_finite() && height_m > 0.0, "height must be finite and > 0");
    let d = crown_shift_m(offset_m, height_m, delta_h_m, cells, params);
    let next = [offset_m[0] + d[0], offset_m[1] + d[1]];
    let max_len = height_m * params.theta_max_deg.to_radians().tan();
    let len = next[0].hypot(next[1]);
    if len <= max_len || len == 0.0 {
        next
    } else {
        let s = max_len / len;
        [next[0] * s, next[1] * s]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const P: LateralParams = LateralParams { phi: 0.3, e_min_m_yr: 0.1, theta_max_deg: 10.0, penalty_exp: 2.0, sectors: 8 };

    /// Eight cells around the crown. Those on the east side see a gap (light 1),
    /// those on the west side are shaded (light 0.1).
    fn gap_on_east() -> Vec<LightSide> {
        (0..8)
            .map(|i| {
                let a = (i as f64) * std::f64::consts::FRAC_PI_4;
                let dir = [a.cos(), a.sin()];
                // Threshold, not sign: cos(π/2) is a tiny positive number in floating point.
                let e = if dir[0] > 1e-9 { 1.0 } else { 0.1 };
                LightSide { e, dir }
            })
            .collect()
    }

    fn uniform_light() -> Vec<LightSide> {
        (0..8)
            .map(|i| {
                let a = (i as f64) * std::f64::consts::FRAC_PI_4;
                LightSide { e: 1.0, dir: [a.cos(), a.sin()] }
            })
            .collect()
    }

    #[test]
    fn asymmetry_points_at_the_light_and_is_bounded() {
        let g = light_asymmetry(&gap_on_east());
        assert!(g[0] > 0.0, "gap is east, so g should point east: {g:?}");
        assert!(g[1].abs() < 1e-12, "gap is symmetric in north-south: {g:?}");
        assert!(g[0].hypot(g[1]) <= 1.0 + 1e-12);
        // Uniform light gives no asymmetry.
        let u = light_asymmetry(&uniform_light());
        assert!(u[0].hypot(u[1]) < 1e-12);
        // No light gives no asymmetry and no division by zero.
        assert_eq!(light_asymmetry(&[]), [0.0, 0.0]);
    }

    #[test]
    fn height_term_has_an_e_min_floor() {
        // With zero height growth, e = e_min, so the crown still moves.
        let d0 = crown_shift_m([0.0, 0.0], 10.0, 0.0, &gap_on_east(), &P);
        let d_floor = crown_shift_m([0.0, 0.0], 10.0, 0.1, &gap_on_east(), &P);
        assert!(d0[0] > 0.0);
        assert!((d0[0] - d_floor[0]).abs() < 1e-12);
        // Faster height growth moves the crown further.
        let d_fast = crown_shift_m([0.0, 0.0], 10.0, 0.5, &gap_on_east(), &P);
        assert!(d_fast[0] > d0[0]);
    }

    #[test]
    fn penalty_is_three_quarters_at_half_theta_max() {
        // Lean at half θ_max: factor = 1 − (1/2)² = 3/4.
        let h = 10.0;
        let half_lean_offset = (P.theta_max_deg / 2.0).to_radians().tan() * h;
        let gap = gap_on_east();
        let f0 = crown_shift_m([0.0, 0.0], h, 1.0, &gap, &P)[0];
        let f1 = crown_shift_m([half_lean_offset, 0.0], h, 1.0, &gap, &P)[0];
        assert!((f1 / f0 - 0.75).abs() < 1e-9, "ratio {}", f1 / f0);
    }

    #[test]
    fn gap_edge_crown_moves_toward_gap_and_stops_at_theta_max() {
        let cells = gap_on_east();
        let h = 12.0;
        let mut offset = [0.0, 0.0];
        let mut last_theta = 0.0;
        let mut last_step = f64::INFINITY;
        for _ in 0..1000 {
            let next = advance_offset(offset, h, 0.4, &cells, &P);
            let theta = lean_angle_deg(next, h);
            // Never past the limit.
            assert!(theta <= P.theta_max_deg + 1e-9, "lean {theta} exceeds θ_max");
            // Non-decreasing lean, always toward the gap (east).
            assert!(theta >= last_theta - 1e-12);
            assert!(next[0] >= offset[0] - 1e-12);
            last_theta = theta;
            last_step = (next[0] - offset[0]).hypot(next[1] - offset[1]);
            offset = next;
        }
        // The penalty term approaches zero as θ → θ_max, so the lean converges to the limit.
        assert!((last_theta - P.theta_max_deg).abs() < 1e-3, "final lean {last_theta}");
        assert!(last_step < 1e-3, "movement should have stopped, last step {last_step}");
    }

    #[test]
    fn lean_cap_stops_the_crown_exactly_at_theta_max() {
        let cells = gap_on_east();
        let h = 12.0;
        // Start just inside the limit with a large step: the cap must hold the lean at θ_max.
        let start_lean = 9.9_f64.to_radians();
        let start = [h * start_lean.tan(), 0.0];
        let next = advance_offset(start, h, 10.0, &cells, &P);
        assert!((lean_angle_deg(next, h) - P.theta_max_deg).abs() < 1e-9);
        // At θ_max the factor is zero, so nothing moves.
        let at_limit = advance_offset(next, h, 10.0, &cells, &P);
        assert!((at_limit[0] - next[0]).hypot(at_limit[1] - next[1]) < 1e-12);
    }

    #[test]
    fn uniform_light_does_not_move_the_crown() {
        let next = advance_offset([0.0, 0.0], 10.0, 0.5, &uniform_light(), &P);
        assert!(next[0].hypot(next[1]) < 1e-12);
    }

    #[test]
    fn invalid_parameters_are_rejected() {
        assert!(LateralParams::default().validate().is_ok());
        assert!(LateralParams { phi: -0.1, ..P }.validate().is_err());
        assert!(LateralParams { theta_max_deg: 0.0, ..P }.validate().is_err());
        assert!(LateralParams { theta_max_deg: 90.0, ..P }.validate().is_err());
    }

    #[test]
    fn lean_angle_is_atan_of_offset_over_height() {
        let a = lean_angle_deg([1.0, 0.0], 1.0);
        assert!((a - 45.0).abs() < 1e-12);
        assert!(lean_angle_deg([0.0, 0.0], 5.0).abs() < 1e-12);
    }
}

impl LateralParams {
    /// Lateral-growth parameters from the registry (SPEC s12 item 4).
    pub fn from_params(p: &crate::params::Params) -> Result<LateralParams, String> {
        let d = LateralParams::default();
        Ok(LateralParams {
            phi: p.value_or("lateral_phi", d.phi)?,
            e_min_m_yr: p.value_or("lateral_e_min", d.e_min_m_yr)?,
            theta_max_deg: p.value_or("theta_max", d.theta_max_deg)?,
            penalty_exp: p.value_or("lateral_penalty_exp", d.penalty_exp)?,
            sectors: lateral_sectors(p, d.sectors)?,
        })
    }
}

/// Registry `lateral_sectors` as a whole number of rim directions, at least 1.
fn lateral_sectors(p: &crate::params::Params, default: usize) -> Result<usize, String> {
    let v = p.value_or("lateral_sectors", default as f64)?;
    if !(v.is_finite() && v >= 1.0 && v.fract() == 0.0) {
        return Err(format!("lateral_sectors must be a whole number >= 1, got {v}"));
    }
    Ok(v as usize)
}
