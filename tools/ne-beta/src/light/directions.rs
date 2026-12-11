//! Direction sets for the three light passes (SPEC §2 and §12 items 8 and 9).
//!
//! - **Spring (leaf-off):** two sun directions, SE and SW at solar-noon altitude on
//!   21 March. The pass period runs from 21 March to leaf-out (`leaf_on_doy`). The
//!   two directions carry the whole period's global light, half each (Q30: the
//!   spring pass is the whole leaf-off light, so it has no `1 − f_d` factor).
//! - **Summer (leaf-on, May to September):** a stratified sample of the sun path.
//!   Strata are month × 20-minute bins of the daylight arc (about three per hour),
//!   clipped to the part above the sun floor ([`SUN_MIN_ALT_DEG`], 2°). Each stratum
//!   gets one jittered sample inside its clipped range. Each month's weight is the
//!   exact integral over its days above the floor, so months count by their length.
//! - **Sky (overcast):** 46 Fibonacci directions on the upper hemisphere, weighted
//!   by the standard overcast sky (SOC), and rotated by a random azimuth each year.
//!   Points with `z < ` [`SKY_MIN_Z`] (0.05) are dropped, and the rest keep their
//!   weights (no renormalisation). The sky is leaf-on light: it carries `f_d` of the
//!   leaf-on global light.
//!
//! Units: a [`Direction`] weight is mol PAR per m² of ground, summed over the pass
//! period (Q32). The scale `scale` converts `∫ sin α dt` (hours) to mol PAR, once,
//! here. Light models and carbon must not apply it again. The diffuse share is also
//! applied here, once: leaf-on sun carries `1 − f_d` and the sky carries `f_d`.
//!
//! Season totals are sums over calendar days of the daily `∫ sin α dt`. Each day's
//! integral is exact (closed form), so a pass total equals the sum of its daily
//! totals with no jitter-induced or mid-month error. Within a month the stratum
//! weights split the month's exact total in proportion to the stratum's share of the
//! mid-month daylight arc.
//!
//! Solar geometry uses local solar time, with no equation of time or longitude
//! correction. The declination is Cooper's formula at the day of year.

use std::f64::consts::PI;
use std::ops::Range;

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
/// Default leaf-out day of year, the first day of May (non-leap year). `[ph]`:
/// Hubbard Brook phenology is not yet read (registry `leaf_on_doy`). The leaf-on
/// season starts with the summer months, so the spring period cannot run past it.
pub const LEAF_ON_DOY: u32 = 121;

/// Production sun floor, degrees: summer directions below this altitude are not
/// sampled. Mirrors the registry row `sun_min_alt_deg`.
pub const SUN_MIN_ALT_DEG: f64 = 2.0;
/// Production sky floor: sky points with `z = sin α` below this are dropped. Mirrors
/// the registry row `sky_min_z`.
pub const SKY_MIN_Z: f64 = 0.05;

/// Days in each month in a non-leap year.
const DAYS_IN_MONTH: [u32; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
/// Cumulative days before each month in a non-leap year.
const DAYS_BEFORE_MONTH: [u32; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];

/// Light budget and geometry for the direction sets.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DirConfig {
    /// Latitude, degrees north (SPEC §1: 44).
    pub latitude_deg: f64,
    /// PAR per unit of `∫ sin α dt`: mol PAR m⁻² per sin-α hour. `[ph, NSRDB]`.
    /// The season's global light is `scale · Σ_day ∫ sin α dt` over the leaf-on
    /// and spring days.
    pub scale: f64,
    /// Diffuse share `f_d` of leaf-on global light, in `[0, 1]` (SPEC §12 item 8).
    pub diffuse_share: f64,
    /// Leaf-out day of year. The spring pass runs from [`SPRING_DOY`] up to this
    /// day (exclusive). Must lie in `(SPRING_DOY, LEAF_ON_DOY]`.
    pub leaf_on_doy: u32,
    /// Sun floor, degrees of altitude. Summer sun below it is clipped out.
    /// Default [`SUN_MIN_ALT_DEG`] (registry `sun_min_alt_deg`).
    pub sun_min_alt_deg: f64,
    /// Sky floor: sky points with `z = sin α` below it are dropped. Default
    /// [`SKY_MIN_Z`] (registry `sky_min_z`).
    pub sky_min_z: f64,
    /// Sky directions per year (registry `sky_directions`). Default [`SKY_DIRECTIONS`].
    pub sky_directions: usize,
    /// Summer strata per hour of daylight (registry `summer_strata_per_hour`). Default
    /// [`SUMMER_STRATA_PER_HOUR`].
    pub strata_per_hour: usize,
}

impl DirConfig {
    /// A config with the default leaf-out day. Panics unless `scale ≥ 0` and
    /// `diffuse_share` is in `[0, 1]`.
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
            leaf_on_doy: LEAF_ON_DOY,
            sun_min_alt_deg: SUN_MIN_ALT_DEG,
            sky_min_z: SKY_MIN_Z,
            sky_directions: SKY_DIRECTIONS,
            strata_per_hour: SUMMER_STRATA_PER_HOUR,
        }
    }

    /// Set the sun floor and the sky floor. Panics unless `sun_min_alt_deg` is in
    /// `[0, 90)` and `sky_min_z` is in `[0, 1)`.
    pub fn with_floors(mut self, sun_min_alt_deg: f64, sky_min_z: f64) -> Self {
        assert!((0.0..90.0).contains(&sun_min_alt_deg), "sun floor must be in [0, 90) degrees");
        assert!((0.0..1.0).contains(&sky_min_z), "sky floor must be in [0, 1)");
        self.sun_min_alt_deg = sun_min_alt_deg;
        self.sky_min_z = sky_min_z;
        self
    }

    /// Set the sky direction count and the summer strata per hour. Panics unless both
    /// are at least 1.
    pub fn with_counts(mut self, sky_directions: usize, strata_per_hour: usize) -> Self {
        assert!(sky_directions >= 1 && strata_per_hour >= 1, "direction counts must be >= 1");
        self.sky_directions = sky_directions;
        self.strata_per_hour = strata_per_hour;
        self
    }

    /// Set the leaf-out day. Panics unless `SPRING_DOY < doy ≤ LEAF_ON_DOY`: the
    /// summer months start on [`LEAF_ON_DOY`], so a later leaf-out would make the
    /// spring and leaf-on periods overlap.
    pub fn with_leaf_on_doy(mut self, doy: u32) -> Self {
        assert!(
            SPRING_DOY < doy && doy <= LEAF_ON_DOY,
            "leaf-on day must be in ({SPRING_DOY}, {LEAF_ON_DOY}]"
        );
        self.leaf_on_doy = doy;
        self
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

/// Days of year of a 1-based month, as a half-open range.
fn month_days(month: u32) -> Range<u32> {
    let start = DAYS_BEFORE_MONTH[month as usize - 1] + 1;
    start..start + DAYS_IN_MONTH[month as usize - 1]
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

/// Daily `∫ sin α dt` (hours) on day of year `doy`.
fn daily_integral(lat_deg: f64, doy: u32) -> f64 {
    let lat = lat_deg.to_radians();
    let dec = declination(doy);
    let h0 = half_day_angle(lat, dec);
    sin_alt_hours(lat, dec, -h0, h0)
}

/// Sum of the daily `∫ sin α dt` (hours) over the days in `days`.
fn integral_over(cfg: &DirConfig, days: Range<u32>) -> f64 {
    days.map(|d| daily_integral(cfg.latitude_deg, d)).sum()
}

/// Spring pass period: 21 March up to leaf-out.
fn spring_days(cfg: &DirConfig) -> Range<u32> {
    SPRING_DOY..cfg.leaf_on_doy
}

/// Leaf-on season: the days of the summer months.
fn summer_days() -> impl Iterator<Item = u32> {
    SUMMER_MONTHS.iter().flat_map(|&m| month_days(m))
}

/// Half-width (radians of hour angle) of the part of a day with the sun at or above
/// the sun floor, clipped to the daylight arc. `None` if the sun never reaches the
/// floor on that declination. Altitude falls as `|H|` grows, so the set is `|H| ≤ L`.
fn floor_half_angle(cfg: &DirConfig, dec: f64) -> Option<f64> {
    let lat = cfg.latitude_deg.to_radians();
    let min_alt = cfg.sun_min_alt_deg.to_radians();
    // sin α = sin φ sin δ + cos φ cos δ cos H ≥ sin(min_alt)  ⇔  cos H ≥ c.
    let c = (min_alt.sin() - lat.sin() * dec.sin()) / (lat.cos() * dec.cos());
    if c >= 1.0 {
        return None;
    }
    Some(c.max(-1.0).acos().min(half_day_angle(lat, dec)))
}

/// `∫ sin α dt` (hours) over the part of day `doy` with the sun at or above the floor.
fn daily_above_floor(cfg: &DirConfig, doy: u32) -> f64 {
    let lat = cfg.latitude_deg.to_radians();
    let dec = declination(doy);
    floor_half_angle(cfg, dec).map_or(0.0, |l| sin_alt_hours(lat, dec, -l, l))
}

/// Sum of [`daily_above_floor`] over the days in `days`.
fn above_floor_over(cfg: &DirConfig, days: Range<u32>) -> f64 {
    days.map(|d| daily_above_floor(cfg, d)).sum()
}

/// `∫ sin α dt` (hours) over the leaf-on season above the sun floor.
fn summer_season_integral(cfg: &DirConfig) -> f64 {
    summer_days().map(|d| daily_above_floor(cfg, d)).sum()
}

/// Sky mass before the floor: `f_d · scale · Σ_summer-days ∫ sin α dt`, the total
/// that the 46-point SOC quadrature is scaled to. The floor is applied to points, not
/// to this mass.
fn sky_mass(cfg: &DirConfig) -> f64 {
    let leaf_on: f64 = summer_days().map(|d| daily_integral(cfg.latitude_deg, d)).sum();
    cfg.diffuse_share * cfg.scale * leaf_on
}

/// Fraction of the SOC weight `z(1 + 2z)` on `z ∈ [z_min, 1]`, continuous form.
/// `∫₀¹ z(1 + 2z) dz = 7/6`, and the antiderivative is `z²/2 + 2z³/3`.
fn soc_tail_fraction(z_min: f64) -> f64 {
    1.0 - (3.0 * z_min * z_min + 4.0 * z_min.powi(3)) / 7.0
}

/// Share of the leaf-on daylight hours that fall in the spring pass period. Used to
/// scale the spring light-saturated photosynthesis (see the carbon module).
pub fn spring_daylight_share(cfg: &DirConfig) -> f64 {
    let daylight = |d: u32| {
        let dec = declination(d);
        2.0 * half_day_angle(cfg.latitude_deg.to_radians(), dec) * 12.0 / PI
    };
    let spring: f64 = spring_days(cfg).map(daylight).sum();
    let summer: f64 = summer_days().map(daylight).sum();
    spring / summer
}

/// Analytic season totals per pass, mol PAR per m² of ground over each pass period:
/// spring `scale · Σ_spring-days ∫ sin α dt` (no diffuse factor, Q30),
/// summer `(1 − f_d) · scale · Σ_summer-days ∫ sin α dt` above the sun floor,
/// sky `f_d · scale · Σ_summer-days ∫ sin α dt` times the SOC share on `z ≥ sky_min_z`.
/// The floors remove light, so summer plus sky is the leaf-on global light less the
/// excluded share (about 0.2%).
pub fn analytic_totals(cfg: &DirConfig) -> PerPass<f64> {
    let direct = 1.0 - cfg.diffuse_share;
    let leaf_on = summer_season_integral(cfg);
    PerPass {
        spring: cfg.scale * integral_over(cfg, spring_days(cfg)),
        summer: direct * cfg.scale * leaf_on,
        sky: sky_mass(cfg) * soc_tail_fraction(cfg.sky_min_z),
    }
}

/// Spring leaf-off pass: two sun directions, SE and SW (azimuth ±45° from south),
/// at solar-noon altitude on 21 March. Each carries half the spring period's light.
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

/// One summer stratum: a hour-angle range `[lo, hi]` (radians) after clipping to the
/// sun floor, and its id for the jitter stream.
#[derive(Clone, Copy, Debug)]
struct Stratum {
    lo: f64,
    hi: f64,
    id: u64,
}

/// Strata of one month, and the number of stratum ids the month uses.
///
/// The bins are 20-minute bins of the full mid-month daylight arc. Each bin is clipped
/// to the part above the sun floor. A bin with nothing left is dropped. Ids run from
/// `first_id` over every bin, dropped or not, so a dropped bin does not shift the
/// jitter of the bins after it.
fn month_strata(cfg: &DirConfig, month: u32, first_id: u64) -> (Vec<Stratum>, u64) {
    let dec = declination(mid_month_doy(month));
    let h0 = half_day_angle(cfg.latitude_deg.to_radians(), dec);
    let hours = 2.0 * h0 * 12.0 / PI;
    let n = (hours * cfg.strata_per_hour as f64).ceil().max(1.0) as usize;
    let width = 2.0 * h0 / n as f64;
    let mut out = Vec::new();
    if let Some(lim) = floor_half_angle(cfg, dec) {
        for k in 0..n {
            let raw_lo = -h0 + k as f64 * width;
            let lo = raw_lo.max(-lim);
            let hi = (raw_lo + width).min(lim);
            if hi > lo {
                out.push(Stratum {
                    lo,
                    hi,
                    id: first_id + k as u64,
                });
            }
        }
    }
    (out, n as u64)
}

/// Summer leaf-on pass: one jittered sample per month × 20-minute stratum, clipped to
/// the sun floor ([`SUN_MIN_ALT_DEG`]).
///
/// A month's total is `(1 − f_d) · scale · Σ_days ∫ sin α dt` over its days, counting
/// only the part of each day above the floor. Within the month the total is split
/// across strata in proportion to each stratum's share of the mid-month daylight arc
/// above the floor. Weights are exact and do not depend on the seed. The jitter is
/// drawn from the sun-jitter stream keyed by `(seed, year, stratum)`.
pub fn summer_pass(cfg: &DirConfig, seed: u64, year: i32) -> Vec<Direction> {
    let lat = cfg.latitude_deg.to_radians();
    let direct = 1.0 - cfg.diffuse_share;
    let mut out = Vec::new();
    let mut first_id = 0u64;
    for &month in &SUMMER_MONTHS {
        let dec = declination(mid_month_doy(month));
        let (strata, bins) = month_strata(cfg, month, first_id);
        first_id += bins;
        let month_total = direct * cfg.scale * above_floor_over(cfg, month_days(month));
        let mid_day = floor_half_angle(cfg, dec).map_or(0.0, |l| sin_alt_hours(lat, dec, -l, l));
        assert!(
            month_total == 0.0 || mid_day > 0.0,
            "month {month}: sun never reaches the floor on mid-month, but the month has light"
        );
        for s in strata {
            let u = u01(seed, Stream::SunJitter, year, s.id, 0);
            let h = s.lo + u * (s.hi - s.lo);
            let share = sin_alt_hours(lat, dec, s.lo, s.hi) / mid_day;
            out.push(Direction {
                dir: sun_vector(lat, dec, h),
                weight: month_total * share,
                pass: Pass::Summer,
            });
        }
    }
    out
}

/// Sky (overcast) pass: `cfg.sky_directions` Fibonacci directions on the upper
/// hemisphere (46 by default), less the points with `z < sky_min_z`.
///
/// Points are equal-area in `z = sin α` (`z_i = (i + ½)/N`), azimuths follow the
/// golden angle, and the whole set is rotated by a random azimuth drawn from the
/// sky-rotation stream for `(seed, year)`. The SOC weight of a point is
/// `∝ L(θ) cos θ = z (1 + 2z)`, normalised by the full 46-point sum, so the weights
/// sum to `f_d · scale · I` times the kept share. Dropped points are not renormalised.
pub fn sky_pass(cfg: &DirConfig, seed: u64, year: i32) -> Vec<Direction> {
    let total = sky_mass(cfg);
    let rotation = 2.0 * PI * u01(seed, Stream::SkyRotation, year, 0, 0);
    let golden = PI * (3.0 - 5.0f64.sqrt());
    let n = cfg.sky_directions;
    let raw: Vec<f64> = (0..n)
        .map(|i| {
            let z = (i as f64 + 0.5) / n as f64;
            z * (1.0 + 2.0 * z)
        })
        .collect();
    let raw_sum: f64 = raw.iter().sum();
    (0..n)
        .filter_map(|i| {
            let z = (i as f64 + 0.5) / n as f64;
            if z < cfg.sky_min_z {
                return None;
            }
            let r = (1.0 - z * z).sqrt();
            let psi = i as f64 * golden + rotation;
            Some(Direction {
                dir: [r * psi.cos(), r * psi.sin(), z],
                weight: total * raw[i] / raw_sum,
                pass: Pass::Sky,
            })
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
            let exact = daily_integral(44.0, doy);
            let num = numeric_day_integral(44.0, doy);
            assert!(
                (exact - num).abs() / num < 1e-7,
                "doy {doy}: closed {exact} vs numeric {num}"
            );
        }
    }

    #[test]
    fn above_floor_day_integral_matches_numeric() {
        // Midpoint rule over the hour angle, keeping only samples at or above the
        // floor. The step discontinuity at the floor limits the rule to about 1e-5.
        let c = cfg();
        let floor = SUN_MIN_ALT_DEG.to_radians().sin();
        for &doy in &[135u32, 196, 258] {
            let lat = 44f64.to_radians();
            let dec = declination(doy);
            let n = 400_000;
            let dh = 2.0 * PI / n as f64;
            let mut s = 0.0;
            for i in 0..n {
                let h = -PI + (i as f64 + 0.5) * dh;
                let alt_sin = sun_vector(lat, dec, h)[2];
                if alt_sin >= floor {
                    s += alt_sin * dh;
                }
            }
            let num = s * 12.0 / PI;
            let exact = daily_above_floor(&c, doy);
            assert!((exact - num).abs() / num < 1e-5, "doy {doy}: {exact} vs {num}");
            assert!(exact < daily_integral(44.0, doy));
        }
    }

    #[test]
    fn no_direction_below_either_floor() {
        let c = cfg();
        let sun_floor = SUN_MIN_ALT_DEG.to_radians().sin();
        for year in 1..=3 {
            for d in summer_pass(&c, 77, year) {
                assert!(d.dir[2] >= sun_floor - 1e-12, "sun altitude below floor: {}", d.dir[2]);
            }
            for d in sky_pass(&c, 77, year) {
                assert!(d.dir[2] >= SKY_MIN_Z, "sky z below floor: {}", d.dir[2]);
            }
        }
        // Spring sun is at solar noon, far above either floor.
        assert!(spring_pass(&c).iter().all(|d| d.dir[2] > sun_floor));
    }

    #[test]
    fn strata_drop_only_when_nothing_is_left() {
        // Every surviving stratum has a non-empty clipped range inside the floor.
        let c = cfg();
        let mut first_id = 0;
        for &m in &SUMMER_MONTHS {
            let (strata, bins) = month_strata(&c, m, first_id);
            first_id += bins;
            assert!(bins >= strata.len() as u64);
            assert!(!strata.is_empty(), "month {m} lost all strata");
            for s in &strata {
                assert!(s.hi > s.lo);
            }
        }
    }

    #[test]
    fn spring_pass_is_two_noon_suns_at_half_period_light() {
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
    fn spring_total_is_sum_of_daily_totals_over_the_period() {
        let c = cfg();
        let daily: f64 = (SPRING_DOY..c.leaf_on_doy)
            .map(|d| c.scale * daily_integral(44.0, d))
            .sum();
        let dirs = spring_pass(&c);
        assert!((sum_weights(&dirs) - daily).abs() / daily < 1e-12);
    }

    #[test]
    fn spring_carries_full_global_light_no_diffuse_factor() {
        // Q30: the spring pass is the whole leaf-off light, so f_d does not change it.
        let lo = analytic_totals(&DirConfig::new(44.0, 1.0, 0.0)).spring;
        let hi = analytic_totals(&DirConfig::new(44.0, 1.0, 0.5)).spring;
        assert_eq!(lo, hi);
    }

    #[test]
    fn spring_period_runs_to_leaf_out() {
        let early = DirConfig::new(44.0, 1.0, 0.3).with_leaf_on_doy(100);
        let late = DirConfig::new(44.0, 1.0, 0.3);
        let gap: f64 = (100..late.leaf_on_doy).map(|d| daily_integral(44.0, d)).sum();
        let diff = analytic_totals(&late).spring - analytic_totals(&early).spring;
        assert!((diff - gap).abs() / gap < 1e-12);
    }

    #[test]
    #[should_panic]
    fn leaf_out_after_summer_start_panics() {
        let _ = DirConfig::new(44.0, 1.0, 0.3).with_leaf_on_doy(LEAF_ON_DOY + 1);
    }

    #[test]
    fn summer_weights_equal_the_sum_of_daily_totals() {
        let c = cfg();
        let dirs = summer_pass(&c, 2026, 10);
        // Sum of daily totals over every leaf-on day above the sun floor, with the
        // diffuse share removed.
        let daily: f64 = summer_days()
            .map(|d| (1.0 - c.diffuse_share) * c.scale * daily_above_floor(&c, d))
            .sum();
        assert!((sum_weights(&dirs) - daily).abs() / daily < 1e-12);
        assert!(dirs.len() >= 180 && dirs.len() <= 240, "count {}", dirs.len());
        for d in &dirs {
            assert!(d.dir[2] > 0.0, "sun below horizon");
            assert!((norm(d.dir) - 1.0).abs() < 1e-12);
            assert!(d.weight > 0.0);
            assert_eq!(d.pass, Pass::Summer);
        }
    }

    #[test]
    fn summer_days_have_exact_integrals_matching_numeric() {
        // Spot-check the exact per-day integrals against the midpoint rule.
        for &m in &SUMMER_MONTHS {
            let d = mid_month_doy(m);
            let num = numeric_day_integral(44.0, d);
            assert!((daily_integral(44.0, d) - num).abs() / num < 1e-7, "month {m}");
        }
    }

    #[test]
    fn months_are_weighted_by_their_days() {
        // Each month's strata sum to its exact days-based total above the floor. A
        // 30-day month and a 31-day month at similar daylight must not weigh the same.
        let c = cfg();
        let dirs = summer_pass(&c, 1, 1);
        let mut idx = 0;
        let mut first_id = 0;
        for &m in &SUMMER_MONTHS {
            let (strata, bins) = month_strata(&c, m, first_id);
            first_id += bins;
            let n = strata.len();
            let got: f64 = dirs[idx..idx + n].iter().map(|d| d.weight).sum();
            let want = (1.0 - c.diffuse_share) * c.scale * above_floor_over(&c, month_days(m));
            assert!((got - want).abs() / want < 1e-12, "month {m}: {got} vs {want}");
            idx += n;
        }
        assert_eq!(idx, dirs.len());
        // Day counts: July has 31 days, June 30.
        assert_eq!(month_days(7).len(), 31);
        assert_eq!(month_days(6).len(), 30);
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
    fn sky_weights_match_the_analytic_integral_above_the_floor() {
        let c = cfg();
        let dirs = sky_pass(&c, 11, 4);
        // Points with z = 0.0109 and 0.0326 are dropped; the rest are kept.
        assert_eq!(dirs.len(), SKY_DIRECTIONS - 2);
        let totals = analytic_totals(&c);
        // Discrete kept sum against the continuous SOC integral above z = 0.05, 0.1%.
        assert!((sum_weights(&dirs) - totals.sky).abs() / totals.sky < 1e-3);
        // Diffuse is applied once: summer plus sky is the leaf-on global light less
        // the share the two floors exclude (about 0.2%, never more).
        let global = c.scale * summer_days().map(|d| daily_integral(44.0, d)).sum::<f64>();
        let kept = totals.summer + totals.sky;
        assert!(kept <= global && kept >= 0.995 * global, "kept {kept} vs global {global}");
        for d in &dirs {
            assert!(d.dir[2] >= SKY_MIN_Z && d.weight > 0.0);
            assert!((norm(d.dir) - 1.0).abs() < 1e-12);
            assert_eq!(d.pass, Pass::Sky);
        }
        // Not renormalised: the first kept point (i = 2) keeps its full 46-point weight.
        let raw: Vec<f64> = (0..SKY_DIRECTIONS)
            .map(|i| {
                let z = (i as f64 + 0.5) / SKY_DIRECTIONS as f64;
                z * (1.0 + 2.0 * z)
            })
            .collect();
        let raw_sum: f64 = raw.iter().sum();
        let want_first = sky_mass(&c) * raw[2] / raw_sum;
        assert!((dirs[0].weight - want_first).abs() <= 1e-12 * want_first);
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

    #[test]
    fn spring_daylight_share_is_a_fraction_of_leaf_on_hours() {
        let share = spring_daylight_share(&cfg());
        assert!(share > 0.0 && share < 1.0, "share {share}");
    }

    #[test]
    fn scale_is_linear_in_all_pass_weights() {
        // One scale, applied once: doubling it doubles every pass weight.
        let a = year_directions(&DirConfig::new(44.0, 1.0, 0.3), 9, 2);
        let b = year_directions(&DirConfig::new(44.0, 2.0, 0.3), 9, 2);
        for (x, y) in a.iter().zip(&b) {
            assert!((y.weight - 2.0 * x.weight).abs() <= 1e-12 * y.weight.max(1e-30));
        }
    }

    fn norm(v: [f64; 3]) -> f64 {
        (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
    }
}
