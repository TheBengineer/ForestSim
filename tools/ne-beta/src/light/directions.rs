//! Direction sets for the three light passes (SPEC §2 and §12 items 8 and 9).
//!
//! - **Spring (leaf-off):** two sun directions, SE and SW at solar-noon altitude on
//!   21 March. Each carries half the day's spring weight.
//! - **Summer (leaf-on, May to September):** a stratified sample of the sun path.
//!   Strata are month × 20-minute bins of the daylight arc (about three per hour),
//!   with one jittered sample per stratum. Stratification makes the set about 200
//!   directions for the five months.
//! - **Sky (overcast):** 46 Fibonacci directions on the upper hemisphere, weighted
//!   by the standard overcast sky (SOC), and rotated by a random azimuth each year.
//!
//! Weights are in FSE per m² of ground (see [`Direction`]). The diffuse share is
//! applied here, once: the summer and spring sun weights carry `1 − f_d` and the
//! sky weights carry `f_d`. Light models must not apply it again.
//!
//! The sun weight of a stratum is the exact integral of `sin α dt` over it, in
//! hours, times the scale. This is the SPEC's `sin(α) × Δt` weight, integrated
//! over the stratum, so the set sums to the analytic season total with no
//! jitter-induced error.
//!
//! Solar geometry uses local solar time, with no equation of time or longitude
//! correction. The declination is Cooper's formula at the day of year.

use std::f64::consts::PI;

use super::{Direction, Pass, PerPass};
use crate::rng::{u01, Stream};

/// Sky directions per year (SPEC §2.3, BLOCKERS §8).
pub const SKY_DIRECTIONS: usize = 46;
/// Leaf-on months, 1 = January (SPEC §2.2: May to September).
pub const SUMMER_MONTHS: [u32; 5] = [5, 6, 7, 8, 9];
/// Summer strata per hour of daylight (20-minute bins).
pub const SUMMER_STRATA_PER_HOUR: usize = 3;
/// Day of year of 21 March in a non-leap year (SPEC §2.1 default date).
pub const SPRING_DOY: u32 = 80;

/// Cumulative days before each month in a non-leap year.
const DAYS_BEFORE_MONTH: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

/// Light budget and geometry for the direction sets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirConfig {
    /// Latitude, degrees north (SPEC §1: 44).
    pub latitude_deg: f64,
    /// Global light per unit of `∫ sin α dt` (dt in hours), FSE per m² of ground.
    /// The season's whole global light is `scale · Σ_month ∫ sin α dt`.
    pub scale: f64,
    /// Diffuse share `f_d` of global light, in `[0, 1]` (SPEC §12 item 8).
    pub diffuse_share: f64,
}

impl DirConfig {
    /// A config. Panics unless `scale ≥ 0` and `diffuse_share` is in `[0, 1]`.
    pub fn new(latitude_deg: f64, scale: f64, diffuse_share: f64) -> Self {
        assert!(scale.is_finite() && scale >= 0.0, "scale must be finite and ≥ 0");
        assert!(
            (0.0..=1.0).contains(&diffuse_share),
            "diffuse share must be in [0, 1]"
        );
        assert!(latitude_deg.abs() < 90.0, "latitude must be inside (−90, 90)");
        DirConfig {
            latitude_deg,
            scale,
            diffuse_share,
        }
    }
}

/// Solar declination (radians) on day of year `doy` (Cooper 1969).
fn declination(doy: u32) -> f64 {
    (23.45f64.to_radians()) * (2.0 * PI * (284.0 + doy as f64) / 365.0).sin()
}

/// Mid-month day of year for a 1-based month (the 15th).
fn mid_month_doy(month: u32) -> u32 {
    DAYS_BEFORE_MONTH[month as usize - 1] + 15
}

/// Half the daylight arc, radians of hour angle: `arccos(−tan φ tan δ)`.
fn half_day_angle(lat: f64, dec: f64) -> f64 {
    (-lat.tan() * dec.tan()).clamp(-1.0, 1.0).acos()
}

/// `∫ sin α dt` over solar hour angles `[h1, h2]` (radians), dt in hours.
/// Positive over the daylight arc. `dt = (12/π) dH` because 1 h = 15° = π/12.
fn sin_alt_hours(lat: f64, dec: f64, h1: f64, h2: f64) -> f64 {
    (12.0 / PI)
        * (lat.sin() * dec.sin() * (h2 - h1) + lat.cos() * dec.cos() * (h2.sin() - h1.sin()))
}

/// Unit vector (east, north, up) to the sun at hour angle `h` (radians, 0 = noon).
fn sun_vector(lat: f64, dec: f64, h: f64) -> [f64; 3] {
    [
        -dec.cos() * h.sin(),
        lat.cos() * dec.sin() - lat.sin() * dec.cos() * h.cos(),
        lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos(),
    ]
}

/// Daily `∫ sin α dt` (hours) on the spring date.
fn spring_day_integral(cfg: &DirConfig) -> f64 {
    let lat = cfg.latitude_deg.to_radians();
    let dec = declination(SPRING_DOY);
    let h0 = half_day_angle(lat, dec);
    sin_alt_hours(lat, dec, -h0, h0)
}

/// Season `∫ sin α dt` (hours), summed over the summer months at mid-month.
fn summer_season_integral(cfg: &DirConfig) -> f64 {
    let lat = cfg.latitude_deg.to_radians();
    SUMMER_MONTHS
        .iter()
        .map(|&m| {
            let dec = declination(mid_month_doy(m));
            let h0 = half_day_angle(lat, dec);
            sin_alt_hours(lat, dec, -h0, h0)
        })
        .sum()
}

/// Analytic season totals per pass, FSE per m² of ground:
/// spring `(1 − f_d) · scale · I_spring`, summer `(1 − f_d) · scale · I_summer`,
/// sky `f_d · scale · I_summer`, where `I` are the `∫ sin α dt` integrals.
pub fn analytic_totals(cfg: &DirConfig) -> PerPass<f64> {
    let direct = 1.0 - cfg.diffuse_share;
    PerPass {
        spring: direct * cfg.scale * spring_day_integral(cfg),
        summer: direct * cfg.scale * summer_season_integral(cfg),
        sky: cfg.diffuse_share * cfg.scale * summer_season_integral(cfg),
    }
}

/// Spring leaf-off pass: two sun directions, SE and SW (azimuth ±45° from south),
/// at solar-noon altitude on 21 March. Each carries half the day's spring weight.
pub fn spring_pass(cfg: &DirConfig) -> Vec<Direction> {
    let lat = cfg.latitude_deg.to_radians();
    let dec = declination(SPRING_DOY);
    // Solar-noon altitude: 90° − φ + δ.
    let alt = PI / 2.0 - lat + dec;
    let half_weight = 0.5 * analytic_totals(cfg).spring;
    [45.0f64, -45.0]
        .iter()
        .map(|&az_deg| {
            let (h, th) = (alt, az_deg.to_radians());
            Direction {
                dir: [h.cos() * th.sin(), -h.cos() * th.cos(), h.sin()],
                weight: half_weight,
                pass: Pass::Spring,
            }
        })
        .collect()
}

/// Summer leaf-on pass: one jittered sample per month × 20-minute stratum.
/// The stratum weight is its exact `(1 − f_d) · scale · ∫ sin α dt`. The jitter
/// is drawn from the sun-jitter stream keyed by `(seed, year, stratum)`.
pub fn summer_pass(cfg: &DirConfig, seed: u64, year: i32) -> Vec<Direction> {
    let lat = cfg.latitude_deg.to_radians();
    let direct = 1.0 - cfg.diffuse_share;
    let mut out = Vec::new();
    let mut stratum: u64 = 0;
    for &month in &SUMMER_MONTHS {
        let dec = declination(mid_month_doy(month));
        let h0 = half_day_angle(lat, dec);
        let hours = 2.0 * h0 * 12.0 / PI;
        let n = (hours * SUMMER_STRATA_PER_HOUR as f64).ceil().max(1.0) as usize;
        let width = 2.0 * h0 / n as f64;
        for k in 0..n {
            let lo = -h0 + k as f64 * width;
            let hi = lo + width;
            let u = u01(seed, Stream::SunJitter, year, stratum, 0);
            let h = lo + u * (hi - lo);
            let weight = direct * cfg.scale * sin_alt_hours(lat, dec, lo, hi);
            out.push(Direction {
                dir: sun_vector(lat, dec, h),
                weight,
                pass: Pass::Summer,
            });
            stratum += 1;
        }
    }
    out
}

/// Sky (overcast) pass: 46 Fibonacci directions on the upper hemisphere.
///
/// Points are equal-area in `z = sin α` (`z_i = (i + ½)/N`), azimuths follow the
/// golden angle, and the whole set is rotated by a random azimuth drawn from the
/// sky-rotation stream for `(seed, year)`. The SOC weight of a point is
/// `∝ L(θ) cos θ = z (1 + 2z)`, normalised so the weights sum to `f_d · scale · I`.
pub fn sky_pass(cfg: &DirConfig, seed: u64, year: i32) -> Vec<Direction> {
    let total = analytic_totals(cfg).sky;
    let rotation = 2.0 * PI * u01(seed, Stream::SkyRotation, year, 0, 0);
    let golden = PI * (3.0 - 5.0f64.sqrt());
    let n = SKY_DIRECTIONS;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let z = (i as f64 + 0.5) / n as f64;
            z * (1.0 + 2.0 * z)
        })
        .collect();
    let raw_sum: f64 = raw.iter().sum();
    (0..n)
        .map(|i| {
            let z = (i as f64 + 0.5) / n as f64;
            let r = (1.0 - z * z).sqrt();
            let psi = i as f64 * golden + rotation;
            Direction {
                dir: [r * psi.cos(), r * psi.sin(), z],
                weight: total * raw[i] / raw_sum,
                pass: Pass::Sky,
            }
        })
        .collect()
}

/// All directions for one year: spring, then summer, then sky.
pub fn year_directions(cfg: &DirConfig, seed: u64, year: i32) -> Vec<Direction> {
    let mut out = spring_pass(cfg);
    out.extend(summer_pass(cfg, seed, year));
    out.extend(sky_pass(cfg, seed, year));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> DirConfig {
        DirConfig::new(44.0, 1.0, 0.3)
    }

    fn sum_weights(dirs: &[Direction]) -> f64 {
        dirs.iter().map(|d| d.weight).sum()
    }

    /// Midpoint-rule integral of sin α dt over the full day, in hours, from the
    /// altitude computed by [`sun_vector`] (independent of the closed form).
    fn numeric_day_integral(lat_deg: f64, doy: u32) -> f64 {
        let lat = lat_deg.to_radians();
        let dec = declination(doy);
        let n = 200_000;
        let dh = 2.0 * PI / n as f64;
        let mut s = 0.0;
        for i in 0..n {
            let h = -PI + (i as f64 + 0.5) * dh;
            s += sun_vector(lat, dec, h)[2].max(0.0) * dh;
        }
        s * 12.0 / PI
    }

    #[test]
    fn closed_form_day_integral_matches_numeric() {
        for &doy in &[80u32, 135, 166, 196, 227, 258] {
            let exact = {
                let lat = 44f64.to_radians();
                let dec = declination(doy);
                let h0 = half_day_angle(lat, dec);
                sin_alt_hours(lat, dec, -h0, h0)
            };
            let num = numeric_day_integral(44.0, doy);
            assert!(
                (exact - num).abs() / num < 1e-7,
                "doy {doy}: closed {exact} vs numeric {num}"
            );
        }
    }

    #[test]
    fn spring_pass_is_two_noon_suns_at_half_weight() {
        let c = cfg();
        let dirs = spring_pass(&c);
        assert_eq!(dirs.len(), 2);
        let totals = analytic_totals(&c);
        assert!((sum_weights(&dirs) - totals.spring).abs() <= 1e-9 * totals.spring);
        assert_eq!(dirs[0].weight, dirs[1].weight);

        // Solar-noon altitude on 21 March at 44° N, about 46°.
        let alt_deg = dirs[0].dir[2].asin().to_degrees();
        assert!((alt_deg - 45.6).abs() < 0.2, "altitude {alt_deg}");
        assert!((alt_deg - (90.0 - 44.0 + declination(SPRING_DOY).to_degrees())).abs() < 1e-9);

        // SE (east > 0, south) and SW (east < 0, south), both to the south.
        assert!(dirs[0].dir[0] > 0.0 && dirs[0].dir[1] < 0.0);
        assert!(dirs[1].dir[0] < 0.0 && dirs[1].dir[1] < 0.0);
        assert!((dirs[0].dir[0] + dirs[1].dir[0]).abs() < 1e-12);
        for d in &dirs {
            assert!((norm(d.dir) - 1.0).abs() < 1e-12);
            assert_eq!(d.pass, Pass::Spring);
        }
    }

    #[test]
    fn summer_weights_sum_to_analytic_season_total() {
        let c = cfg();
        let dirs = summer_pass(&c, 2026, 10);
        let analytic = (1.0 - c.diffuse_share) * c.scale * {
            let lat = 44f64.to_radians();
            SUMMER_MONTHS
                .iter()
                .map(|&m| {
                    let dec = declination(mid_month_doy(m));
                    let h0 = half_day_angle(lat, dec);
                    sin_alt_hours(lat, dec, -h0, h0)
                })
                .sum::<f64>()
        };
        // Independent numeric check of the season integral (midpoint, per month).
        let numeric: f64 = SUMMER_MONTHS
            .iter()
            .map(|&m| numeric_day_integral(44.0, mid_month_doy(m)))
            .sum::<f64>()
            * (1.0 - c.diffuse_share)
            * c.scale;
        assert!((sum_weights(&dirs) - analytic).abs() / analytic < 1e-3);
        assert!((analytic - numeric).abs() / analytic < 1e-6, "{analytic} vs {numeric}");
        assert!(dirs.len() >= 180 && dirs.len() <= 240, "count {}", dirs.len());
        for d in &dirs {
            assert!(d.dir[2] > 0.0, "sun below horizon");
            assert!((norm(d.dir) - 1.0).abs() < 1e-12);
            assert!(d.weight > 0.0);
            assert_eq!(d.pass, Pass::Summer);
        }
    }

    #[test]
    fn same_seed_same_set_and_different_seed_keeps_weights() {
        let c = cfg();
        let a = summer_pass(&c, 7, 3);
        let b = summer_pass(&c, 7, 3);
        assert_eq!(a, b, "same seed must give the same set");

        let other = summer_pass(&c, 8, 3);
        assert_eq!(a.len(), other.len());
        for (x, y) in a.iter().zip(&other) {
            assert_eq!(x.weight, y.weight, "strata and weights must not depend on the seed");
        }
        assert!(
            a.iter().zip(&other).any(|(x, y)| x.dir != y.dir),
            "a different seed must move the jitter"
        );
    }

    #[test]
    fn sky_weights_sum_to_diffuse_share_and_match_soc_quadrature() {
        let c = cfg();
        let dirs = sky_pass(&c, 11, 4);
        assert_eq!(dirs.len(), SKY_DIRECTIONS);
        let totals = analytic_totals(&c);
        assert!((sum_weights(&dirs) - totals.sky).abs() / totals.sky < 1e-12);
        // Diffuse is applied once: summer plus sky equals the global season total.
        let global = c.scale * {
            let lat = 44f64.to_radians();
            SUMMER_MONTHS
                .iter()
                .map(|&m| {
                    let dec = declination(mid_month_doy(m));
                    let h0 = half_day_angle(lat, dec);
                    sin_alt_hours(lat, dec, -h0, h0)
                })
                .sum::<f64>()
        };
        assert!((totals.summer + totals.sky - global).abs() / global < 1e-12);
        for d in &dirs {
            assert!(d.dir[2] > 0.0 && d.weight > 0.0);
            assert!((norm(d.dir) - 1.0).abs() < 1e-12);
            assert_eq!(d.pass, Pass::Sky);
        }
        // The SOC integrand z(1 + 2z) on equal-area points integrates to 7/6.
        let raw_sum: f64 = (0..SKY_DIRECTIONS)
            .map(|i| {
                let z = (i as f64 + 0.5) / SKY_DIRECTIONS as f64;
                z * (1.0 + 2.0 * z) / SKY_DIRECTIONS as f64
            })
            .sum();
        assert!((raw_sum - 7.0 / 6.0).abs() / (7.0 / 6.0) < 1e-3);
    }

    #[test]
    fn different_seed_changes_only_the_sky_rotation() {
        let c = cfg();
        let (s1, s2) = (sky_pass(&c, 1, 5), sky_pass(&c, 2, 5));
        // Same altitudes and weights point by point; azimuth offset constant.
        let offset_of = |a: &Direction, b: &Direction| {
            let pa = a.dir[1].atan2(a.dir[0]);
            let pb = b.dir[1].atan2(b.dir[0]);
            (pb - pa).rem_euclid(2.0 * PI)
        };
        let first = offset_of(&s1[0], &s2[0]);
        for (a, b) in s1.iter().zip(&s2) {
            assert_eq!(a.dir[2], b.dir[2]);
            assert_eq!(a.weight, b.weight);
            let off = offset_of(a, b);
            let diff = (off - first).abs().min(2.0 * PI - (off - first).abs());
            assert!(diff < 1e-9, "offset changed: {off} vs {first}");
        }
        assert!(first.abs() > 1e-6, "rotation should not be zero");

        // A different year moves the rotation too.
        let y6 = sky_pass(&c, 1, 6);
        assert!(s1.iter().zip(&y6).any(|(a, b)| a.dir != b.dir));
        // The same seed and year reproduce the set exactly.
        assert_eq!(sky_pass(&c, 1, 5), s1);
    }

    #[test]
    fn zero_diffuse_share_moves_all_light_to_the_sun() {
        let c = DirConfig::new(44.0, 2.0, 0.0);
        let dirs = year_directions(&c, 3, 1);
        let sky_sum: f64 = dirs
            .iter()
            .filter(|d| d.pass == Pass::Sky)
            .map(|d| d.weight)
            .sum();
        assert_eq!(sky_sum, 0.0);
        let t = analytic_totals(&c);
        assert_eq!(t.sky, 0.0);
        assert!(t.summer > 0.0 && t.spring > 0.0);
    }

    fn norm(v: [f64; 3]) -> f64 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }
}
