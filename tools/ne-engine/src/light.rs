//! Light layer (off by default). Relative light at each crown from the crowns of taller trees
//! that overlap it in plan. Beer-Lambert on plan cover: exp(-sum k_j * overlap_ij).
//!
//! Two seasons: leaf-on (all crowns cast shade) and leaf-off (only evergreen crowns cast shade).
//! A deciduous tree grows only in leaf-on months, so its growth light is the leaf-on value; an
//! evergreen tree grows all year, so its growth light is the annual mean.
//!
//! Placeholders, see constants: shade-response exponents, evergreen k, leaf-on fraction. Not
//! modelled yet: direction of sun (azimuth), edge wrap, and crown density within the crown.
//! Cost is O(n^2) per cycle per stand; fine for a block of ~1,600 stems, to be replaced by a
//! spatial grid if needed.

use crate::constants::*;
use crate::Tree;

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

/// Crown geometry in metres: (centre x, centre y, height, crown radius, crown mid height).
fn geom(t: &Tree) -> (f64, f64, f64, f64, f64) {
    let h = t.height * 0.3048;
    let r = CROWN_RADIUS_COEF * t.dbh * 2.54;
    let mid = h * (1.0 - CROWN_DEPTH_COEF / 2.0);
    (t.x * 0.3048, t.y * 0.3048, h, r, mid)
}

/// Relative light for every tree in the stand.
pub fn relative_light(trees: &[Tree]) -> Vec<CrownLight> {
    let g: Vec<(f64, f64, f64, f64, f64)> = trees.iter().map(geom).collect();
    let mut out = Vec::with_capacity(trees.len());
    for (i, t) in trees.iter().enumerate() {
        let (xi, yi, _hi, ri, mid_i) = g[i];
        let mut s_on = 0.0f64;
        let mut s_off = 0.0f64;
        for (j, tj) in trees.iter().enumerate() {
            if j == i {
                continue;
            }
            let (xj, yj, hj, rj, _) = g[j];
            // only crowns that reach above this tree's crown middle shade it
            if hj <= mid_i {
                continue;
            }
            let d = ((xi - xj).powi(2) + (yi - yj).powi(2)).sqrt();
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

/// Growth multiplier from relative light, per species (placeholder curve, see constants).
pub fn growth_multiplier(species: usize, rel_light: f64) -> f64 {
    rel_light.max(0.0).powf(SHADE_EXPONENT[species])
}
