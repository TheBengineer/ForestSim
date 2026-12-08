//! Light layer (off by default). Relative light at each crown from the crowns of taller trees
//! that overlap it in plan (or that cast a shadow onto it, in sun mode).
//!
//! Modes:
//! - `Flat`: every taller crown that overlaps in plan shades the tree (no sun direction).
//!   Beer-Lambert on plan cover: exp(-sum k_j * overlap_ij).
//! - `Sun`: each taller crown casts a shadow on the receiving crown's height, displaced away
//!   from the sun by (height difference) / tan(altitude). Sun altitude and azimuth come from
//!   mid-month dates and three solar hours at LATITUDE_DEG (placeholder latitude).
//!
//! Seasons: crowns of deciduous species shade only in LEAF_ON_MONTHS (placeholder). A deciduous
//! tree grows only in leaf-on months, so its growth light is the leaf-on mean. An evergreen tree
//! grows all year, so its growth light is the annual mean.
//!
//! Wrap: distances use the minimum image in a torus of side `wrap_len_m`. The batch layout puts
//! each stand's block origin at a multiple of the block side, so `rem_euclid` maps coordinates
//! into the block.
//!
//! Placeholders (see constants): shade-response exponents, evergreen k, leaf-on months, latitude.
//! Cost: O(n^2) per sample per cycle; Sun mode uses 36 samples, so it is about 36× Flat mode.

use crate::constants::*;
use crate::Tree;

/// Light mode for the growth run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LightMode {
    #[default]
    Off,
    Flat,
    Sun,
    /// Crown ellipsoids and ray-traced sun (CPU, BVH). See `sphere`.
    Sphere,
    /// Direct sun at a fixed summer altitude (SUMMER_SUN_ALT_DEG), from three azimuths across the
    /// day, leaf-on only. Shadows are cast on the torus, so a tree at one edge shades the floor
    /// at the other (see `Options::wrap`).
    Summer,
}

#[derive(Clone, Copy, Debug)]
pub struct CrownLight {
    /// Relative light at the crown while leaves are on (1 = full sun).
    pub leaf_on: f64,
    /// Relative light while leaves are off (evergreen shade only).
    pub leaf_off: f64,
    /// Relative light that drives growth for this species (see module docs).
    pub growth: f64,
}

/// Area of intersection of two circles, m2.
fn lens_area(d: f64, r1: f64, r2: f64) -> f64 {
    if d >= r1 + r2 {
        return 0.0;
    }
    if d <= (r1 - r2).abs() {
        let r = r1.min(r2);
        return std::f64::consts::PI * r * r;
    }
    let a1 = ((d * d + r1 * r1 - r2 * r2) / (2.0 * d * r1)).clamp(-1.0, 1.0).acos();
    let a2 = ((d * d + r2 * r2 - r1 * r1) / (2.0 * d * r2)).clamp(-1.0, 1.0).acos();
    let k = 0.5 * ((-d + r1 + r2) * (d + r1 - r2) * (d - r1 + r2) * (d + r1 + r2)).max(0.0).sqrt();
    r1 * r1 * a1 + r2 * r2 * a2 - k
}

/// Difference a - b, minimum image in a torus of length `wrap` when given. Offsets are at most
/// about one block side, so a single branch replaces a modulo (same result for |d| < 1.5 L).
#[inline]
fn delta(a: f64, b: f64, wrap: Option<f64>) -> f64 {
    let mut d = a - b;
    if let Some(l) = wrap {
        let h = 0.5 * l;
        if d > h {
            d -= l;
            if d > h {
                d -= l * (d / l).round();
            }
        } else if d < -h {
            d += l;
            if d < -h {
                d -= l * (d / l).round();
            }
        }
    }
    d
}

/// Crown geometry in metres: (centre x, centre y, height, crown radius, crown mid height).
fn geom(t: &Tree, wrap: Option<f64>) -> (f64, f64, f64, f64, f64) {
    let h = t.height * 0.3048;
    let r = CROWN_RADIUS_COEF * t.dbh * 2.54;
    let mid = h * (1.0 - CROWN_DEPTH_COEF / 2.0);
    let (mut x, mut y) = (t.x * 0.3048, t.y * 0.3048);
    if let Some(l) = wrap {
        x = x.rem_euclid(l);
        y = y.rem_euclid(l);
    }
    (x, y, h, r, mid)
}

/// Sun position for one sample: unit horizontal vector toward the sun (east, north) and
/// cot(altitude), so a shadow falls (height difference) × cot(altitude) away from the sun.
#[derive(Clone, Copy, Debug)]
pub struct SunSample {
    pub toward_sun: (f64, f64),
    pub cot_alt: f64,
    /// Sun altitude, radians.
    pub alt_rad: f64,
    pub month: u32,
}

/// Placeholder latitude (the plan's 45° N; the island's latitude is not chosen).
pub const LATITUDE_DEG: f64 = 45.0;
/// Solar hours sampled each day (local solar time).
pub const SUN_HOURS: [f64; 3] = [9.0, 12.0, 15.0];
/// Leaf-on months (May to September), a placeholder for the leaf-on window.
pub const LEAF_ON_MONTHS: [u32; 5] = [5, 6, 7, 8, 9];

/// Sun samples: mid-month for each month, at SUN_HOURS. Samples with the sun below the horizon
/// are dropped.
pub fn sun_samples() -> Vec<SunSample> {
    let lat = LATITUDE_DEG.to_radians();
    let cum = [0.0, 31.0, 59.0, 90.0, 120.0, 151.0, 181.0, 212.0, 243.0, 273.0, 304.0, 334.0];
    let mut out = Vec::new();
    for month in 1..=12u32 {
        let day = cum[(month - 1) as usize] + 15.0; // mid-month day of year
        let decl = 23.44f64.to_radians() * (2.0 * std::f64::consts::PI / 365.0 * (284.0 + day)).sin();
        for &h in SUN_HOURS.iter() {
            let ha = (15.0 * (h - 12.0)).to_radians();
            let sin_alt = lat.sin() * decl.sin() + lat.cos() * decl.cos() * ha.cos();
            let alt = sin_alt.asin();
            if alt <= 0.0 {
                continue;
            }
            // azimuth measured from south, westward (standard), converted to from north, clockwise
            let az_sw = ha.sin().atan2(ha.cos() * lat.sin() - decl.tan() * lat.cos());
            let az_n = az_sw + std::f64::consts::PI;
            out.push(SunSample {
                toward_sun: (az_n.sin(), az_n.cos()),
                cot_alt: 1.0 / alt.tan(),
                alt_rad: alt,
                month,
            });
        }
    }
    out
}

/// Shadow overlap of shader `j` on receiver `i` for a sun sample: the shader's crown projected
/// onto the receiver's mid-height, as a fraction of the receiver's crown area.
pub fn shadow_overlap(
    recv: (f64, f64, f64),          // receiver x, y, crown radius (m)
    shader: (f64, f64, f64, f64),   // shader x, y, height (m), crown radius (m)
    recv_mid: f64,
    sun: &SunSample,
    wrap: Option<f64>,
) -> f64 {
    let (xi, yi, ri) = recv;
    let (xj, yj, hj, rj) = shader;
    let drop = (hj - recv_mid).max(0.0) * sun.cot_alt;
    // shadow centre: away from the sun
    let sx = xj - drop * sun.toward_sun.0;
    let sy = yj - drop * sun.toward_sun.1;
    let dx = delta(sx, xi, wrap);
    let dy = delta(sy, yi, wrap);
    let reach = ri + rj;
    let d2 = dx * dx + dy * dy;
    // reject before the square root and the lens formula: most pairs do not overlap
    if d2 >= reach * reach {
        return 0.0;
    }
    let area = lens_area(d2.sqrt(), ri, rj);
    (area / (std::f64::consts::PI * ri * ri)).min(1.0)
}

/// Relative light for every tree in the stand.
pub fn relative_light(trees: &[Tree], mode: LightMode, wrap: Option<f64>) -> Vec<CrownLight> {
    match mode {
        LightMode::Off => Vec::new(),
        LightMode::Flat => relative_light_flat(trees, wrap),
        LightMode::Sun => relative_light_sun(trees, wrap),
        LightMode::Sphere => crate::sphere::relative_light_sphere(trees, wrap),
        LightMode::Summer => relative_light_sun_with(trees, wrap, &summer_samples(), true),
    }
}

/// Sun altitude for the summer light, degrees. New England midsummer noon is near 70; the
/// working value is 60, as the viewer's brief asks.
pub const SUMMER_SUN_ALT_DEG: f64 = 60.0;
/// Azimuths from due south sampled across the summer day, degrees (west positive).
pub const SUMMER_SUN_AZ_DEG: [f64; 3] = [-45.0, 0.0, 45.0];

/// Summer sun samples: the fixed altitude at each azimuth, all leaf-on.
pub fn summer_samples() -> Vec<SunSample> {
    let alt = SUMMER_SUN_ALT_DEG.to_radians();
    SUMMER_SUN_AZ_DEG
        .iter()
        .map(|&az_s| {
            // from north, clockwise: south is 180 degrees
            let az_n = (180.0 + az_s).to_radians();
            SunSample {
                toward_sun: (az_n.sin(), az_n.cos()),
                cot_alt: 1.0 / alt.tan(),
                alt_rad: alt,
                month: LEAF_ON_MONTHS[0],
            }
        })
        .collect()
}

fn relative_light_flat(trees: &[Tree], wrap: Option<f64>) -> Vec<CrownLight> {
    let g: Vec<(f64, f64, f64, f64, f64)> = trees.iter().map(|t| geom(t, wrap)).collect();
    let mut out = Vec::with_capacity(trees.len());
    // Crowns only overlap when their centres are closer than the sum of their radii, which is
    // at most twice the largest radius. A grid of that cell size finds every neighbour in the
    // 3 x 3 cells around a tree, so the search is near-linear. A wrapped (torus) run keeps the
    // full search, since its neighbours can lie across the edge.
    let max_r = g.iter().map(|x| x.3).fold(0.0f64, f64::max);
    let cell = (2.0 * max_r).max(1e-6);
    let mut grid: std::collections::HashMap<(i64, i64), Vec<usize>> = std::collections::HashMap::new();
    if wrap.is_none() {
        for (j, gj) in g.iter().enumerate() {
            let key = ((gj.0 / cell).floor() as i64, (gj.1 / cell).floor() as i64);
            grid.entry(key).or_default().push(j);
        }
    }
    let all: Vec<usize> = (0..trees.len()).collect();
    for (i, t) in trees.iter().enumerate() {
        let (xi, yi, _hi, ri, mid_i) = g[i];
        let mut s_on = 0.0f64;
        let mut s_off = 0.0f64;
        let owned: Vec<usize>;
        let candidates: &[usize] = if wrap.is_none() {
            let cx = (xi / cell).floor() as i64;
            let cy = (yi / cell).floor() as i64;
            let mut v = Vec::new();
            for dx in -1..=1 {
                for dy in -1..=1 {
                    if let Some(list) = grid.get(&(cx + dx, cy + dy)) {
                        v.extend_from_slice(list);
                    }
                }
            }
            owned = v;
            &owned
        } else {
            &all
        };
        for &j in candidates {
            let tj = &trees[j];
            if j == i {
                continue;
            }
            let (xj, yj, hj, rj, _) = g[j];
            // only crowns that reach above this tree's crown middle shade it
            if hj <= mid_i {
                continue;
            }
            let dx = delta(xj, xi, wrap);
            let dy = delta(yj, yi, wrap);
            let d = (dx * dx + dy * dy).sqrt();
            let area = lens_area(d, ri, rj);
            if area <= 0.0 {
                continue;
            }
            let overlap = (area / (std::f64::consts::PI * ri * ri)).min(1.0);
            let kj = if EVERGREEN[tj.species] { K_EVERGREEN } else { K_DECIDUOUS };
            s_on += kj * overlap;
            if EVERGREEN[tj.species] {
                s_off += kj * overlap;
            }
        }
        let leaf_on = (-s_on).exp();
        let leaf_off = (-s_off).exp();
        let growth = if EVERGREEN[t.species] {
            LEAF_ON_FRACTION * leaf_on + (1.0 - LEAF_ON_FRACTION) * leaf_off
        } else {
            leaf_on
        };
        out.push(CrownLight { leaf_on, leaf_off, growth });
    }
    out
}

fn relative_light_sun(trees: &[Tree], wrap: Option<f64>) -> Vec<CrownLight> {
    relative_light_sun_with(trees, wrap, &sun_samples(), false)
}

/// Shadow light averaged over the given sun samples. `all_leaf_on`: every sample is in the
/// leaf-on season (the summer light), so the leaf-off terms are not used.
fn relative_light_sun_with(trees: &[Tree], wrap: Option<f64>, samples: &[SunSample], all_leaf_on: bool) -> Vec<CrownLight> {
    let g: Vec<(f64, f64, f64, f64, f64)> = trees.iter().map(|t| geom(t, wrap)).collect();
    let n = trees.len();
    let mut sum_on = vec![0.0f64; n]; // leaf-on months: all shaders
    let mut sum_off = vec![0.0f64; n]; // leaf-off months: evergreen shaders only
    let mut n_on = 0usize;
    let mut n_off = 0usize;
    for sun in samples {
        let leaf_on = all_leaf_on || LEAF_ON_MONTHS.contains(&sun.month);
        if leaf_on {
            n_on += 1;
        } else {
            n_off += 1;
        }
        for i in 0..n {
            let (xi, yi, _hi, ri, mid_i) = g[i];
            let mut s_all = 0.0f64;
            let mut s_ev = 0.0f64;
            for j in 0..n {
                if j == i {
                    continue;
                }
                let (xj, yj, hj, rj, _) = g[j];
                if hj <= mid_i {
                    continue;
                }
                let ov = shadow_overlap((xi, yi, ri), (xj, yj, hj, rj), mid_i, sun, wrap);
                if ov <= 0.0 {
                    continue;
                }
                let kj = if EVERGREEN[trees[j].species] { K_EVERGREEN } else { K_DECIDUOUS };
                s_all += kj * ov;
                if EVERGREEN[trees[j].species] {
                    s_ev += kj * ov;
                }
            }
            if leaf_on {
                sum_on[i] += (-s_all).exp();
            } else {
                sum_off[i] += (-s_ev).exp();
            }
        }
    }
    let total = (n_on + n_off) as f64;
    if all_leaf_on {
        // summer only: the evergreen growth light is the leaf-on mean (no winter samples)
        return (0..n).map(|i| {
            let leaf_on = if n_on > 0 { sum_on[i] / n_on as f64 } else { 1.0 };
            CrownLight { leaf_on, leaf_off: 1.0, growth: leaf_on }
        }).collect();
    }
    (0..n)
        .map(|i| {
            let leaf_on = if n_on > 0 { sum_on[i] / n_on as f64 } else { 1.0 };
            let leaf_off = if n_off > 0 { sum_off[i] / n_off as f64 } else { 1.0 };
            let growth = if EVERGREEN[trees[i].species] {
                (sum_on[i] + sum_off[i]) / total
            } else {
                leaf_on
            };
            CrownLight { leaf_on, leaf_off, growth }
        })
        .collect()
}

/// Growth multiplier from relative light, per species (placeholder curve, see constants).
pub fn growth_multiplier(species: usize, rel_light: f64) -> f64 {
    rel_light.max(0.0).powf(SHADE_EXPONENT[species])
}
