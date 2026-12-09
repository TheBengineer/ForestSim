//! Analytic ray chords through crown volumes (SPEC §12 items 2 and 12).
//!
//! A [`Ray`] is `p(t) = o + t·d` with `d` a unit vector, so every `t` is a
//! distance in metres. Deciduous crowns are ellipsoids split into equal-volume
//! shells and height slices; hemlock crowns are finite cones split into slices.
//! Chords are exact (quadratic roots, no marching). [`partition`] cuts a chord
//! at the shell and slice planes, so each [`Segment`] lies in one cell, and the
//! segment lengths sum to the chord length (closure to rounding).
//!
//! [`crown_geometry`] is the one place that turns a [`Tree`] into its crown
//! volume, and [`Crown::cell_volumes`] gives the volume of each crown cell, so
//! leaf area density per cell is `leaf_area_m2 / volume`.

use crate::species::Species;
use crate::state::Tree;
use std::f64::consts::PI;

/// Crown shape of one tree, in block coordinates (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Crown {
    /// Deciduous crown: an ellipsoid (all species except hemlock).
    Ellipsoid(Ellipsoid),
    /// Hemlock crown: a finite cone with its apex at the tree top.
    Cone(Cone),
}

/// Crown geometry of `tree`, or `None` when the crown has no volume (height not
/// above the crown base, or zero crown radius).
///
/// The crown centre is the stem base plus `crown_offset_m`. An ellipsoid spans
/// `[crown_base, height]` vertically with horizontal semi-axis `crown_radius_m`.
/// A hemlock cone has its base disc at `crown_base` with radius `crown_radius_m`
/// and its apex at `height`.
pub fn crown_geometry(tree: &Tree) -> Option<Crown> {
    let (cx, cy) = tree.crown_centre_m();
    let base = tree.crown_base_m;
    let top = tree.height_m;
    let r = tree.crown_radius_m;
    if !(base.is_finite() && top.is_finite() && r.is_finite() && top > base && r > 0.0) {
        return None;
    }
    Some(match tree.species {
        Species::EasternHemlock => Crown::Cone(Cone::new([cx, cy, top], base, r)),
        _ => Crown::Ellipsoid(Ellipsoid::new([cx, cy, 0.5 * (base + top)], r, 0.5 * (top - base))),
    })
}

impl Crown {
    /// Crown volume, m³: `4/3 π a² c` for an ellipsoid, `π r² h / 3` for a cone.
    pub fn volume_m3(&self) -> f64 {
        match self {
            Crown::Ellipsoid(e) => 4.0 / 3.0 * PI * e.horiz_m * e.horiz_m * e.vert_m,
            Crown::Cone(c) => PI * c.base_r_m * c.base_r_m * (c.apex[2] - c.base_z_m) / 3.0,
        }
    }

    /// Volume of each crown cell, m³, shell-major (index = `shell * n_slice + slice`,
    /// the same layout as `CrownCells`).
    ///
    /// Ellipsoid shells are the equal-volume shells of [`shell_scale`], and slices
    /// are equal-height bands as in [`slice_index`]. Cell volumes are computed
    /// exactly from the cross-section area `π a² (S − u²)`, where `u` is the
    /// normalised height and `S` the squared shell scale. The values sum to
    /// [`Crown::volume_m3`] to rounding.
    ///
    /// A cone has one shell (`n_shell` must be 1), with equal-height slices. Its
    /// slice volumes are `V · (t_lo³ − t_hi³)`, where `t` is the normalised
    /// distance below the apex.
    ///
    /// Panics if either count is zero, or if a cone is asked for more than one shell.
    pub fn cell_volumes(&self, n_shell: usize, n_slice: usize) -> Vec<f64> {
        assert!(n_shell >= 1 && n_slice >= 1, "shell and slice counts must be >= 1");
        let n = n_slice as f64;
        match self {
            Crown::Ellipsoid(e) => {
                let scale = PI * e.horiz_m * e.horiz_m * e.vert_m;
                let mut out = vec![0.0; n_shell * n_slice];
                for k in 0..n_shell {
                    let s_out = shell_scale(k, n_shell).powi(2);
                    let s_in = if k == 0 { 0.0 } else { shell_scale(k - 1, n_shell).powi(2) };
                    for j in 0..n_slice {
                        let u1 = -1.0 + 2.0 * j as f64 / n;
                        let u2 = -1.0 + 2.0 * (j + 1) as f64 / n;
                        let area_int = clipped_parabola_integral(s_out, u1, u2)
                            - clipped_parabola_integral(s_in, u1, u2);
                        out[k * n_slice + j] = scale * area_int;
                    }
                }
                out
            }
            Crown::Cone(_) => {
                assert_eq!(n_shell, 1, "a cone crown has one shell");
                let total = self.volume_m3();
                (0..n_slice)
                    .map(|j| {
                        // Normalised distance below the apex at the slice bottom and top.
                        let t_lo = 1.0 - j as f64 / n;
                        let t_hi = 1.0 - (j + 1) as f64 / n;
                        total * (t_lo.powi(3) - t_hi.powi(3))
                    })
                    .collect()
            }
        }
    }
}

/// `∫_{u1}^{u2} max(0, s − u²) du` for `s ≥ 0`, exact.
fn clipped_parabola_integral(s: f64, u1: f64, u2: f64) -> f64 {
    if s <= 0.0 {
        return 0.0;
    }
    let r = s.sqrt();
    let lo = u1.max(-r);
    let hi = u2.min(r);
    if hi <= lo {
        return 0.0;
    }
    s * (hi - lo) - (hi * hi * hi - lo * lo * lo) / 3.0
}

/// Ray `p(t) = o + t·d`, with `d` a unit vector (metres along the ray).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ray {
    /// Origin, m.
    pub o: [f64; 3],
    /// Unit direction (east, north, up). Points from the crown toward the sky.
    pub d: [f64; 3],
}

impl Ray {
    /// A ray from `o` along `d`. `d` is normalised; panics if it is zero or not finite.
    pub fn new(o: [f64; 3], d: [f64; 3]) -> Self {
        let n = norm(d);
        assert!(n.is_finite() && n > 0.0, "ray direction must be finite and non-zero");
        Ray {
            o,
            d: [d[0] / n, d[1] / n, d[2] / n],
        }
    }

    /// Point at parameter `t`, m.
    pub fn at(&self, t: f64) -> [f64; 3] {
        [
            self.o[0] + t * self.d[0],
            self.o[1] + t * self.d[1],
            self.o[2] + t * self.d[2],
        ]
    }
}

/// Ellipsoid crown: centre, horizontal and vertical semi-axes, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ellipsoid {
    /// Centre, m.
    pub centre: [f64; 3],
    /// Horizontal semi-axis, m (crown width / 2).
    pub horiz_m: f64,
    /// Vertical semi-axis, m ((crown top − crown base) / 2).
    pub vert_m: f64,
}

impl Ellipsoid {
    /// An ellipsoid. Panics unless both semi-axes are positive and finite.
    pub fn new(centre: [f64; 3], horiz_m: f64, vert_m: f64) -> Self {
        assert!(horiz_m > 0.0 && horiz_m.is_finite(), "horizontal semi-axis must be > 0");
        assert!(vert_m > 0.0 && vert_m.is_finite(), "vertical semi-axis must be > 0");
        Ellipsoid {
            centre,
            horiz_m,
            vert_m,
        }
    }

    /// The same ellipsoid scaled about its centre by `s` (a shell boundary when `s < 1`).
    pub fn scaled(&self, s: f64) -> Self {
        Ellipsoid::new(self.centre, self.horiz_m * s, self.vert_m * s)
    }

    /// Crown base and top, m: `(centre_z − vert, centre_z + vert)`.
    pub fn z_range(&self) -> (f64, f64) {
        (self.centre[2] - self.vert_m, self.centre[2] + self.vert_m)
    }

    /// Normalised quadric at `p`: below or equal to 1 inside the ellipsoid.
    pub fn level(&self, p: [f64; 3]) -> f64 {
        let dx = p[0] - self.centre[0];
        let dy = p[1] - self.centre[1];
        let dz = p[2] - self.centre[2];
        (dx * dx + dy * dy) / (self.horiz_m * self.horiz_m) + dz * dz / (self.vert_m * self.vert_m)
    }

    /// Parameter interval `[t0, t1]` of the ray inside the ellipsoid. `t` may be
    /// negative (the interval is not clipped to the forward ray). `None` if the
    /// line misses the ellipsoid.
    pub fn chord(&self, ray: &Ray) -> Option<(f64, f64)> {
        let h2 = self.horiz_m * self.horiz_m;
        let v2 = self.vert_m * self.vert_m;
        let p = [
            ray.o[0] - self.centre[0],
            ray.o[1] - self.centre[1],
            ray.o[2] - self.centre[2],
        ];
        let d = ray.d;
        let a = (d[0] * d[0] + d[1] * d[1]) / h2 + d[2] * d[2] / v2;
        let b = 2.0 * ((p[0] * d[0] + p[1] * d[1]) / h2 + p[2] * d[2] / v2);
        let c = (p[0] * p[0] + p[1] * p[1]) / h2 + p[2] * p[2] / v2 - 1.0;
        // a > 0 for a unit direction, so the solution set is one interval.
        match le_zero_pieces(a, b, c).as_slice().first() {
            Some(&(t0, t1)) if t0.is_finite() && t1.is_finite() => Some((t0, t1)),
            _ => None,
        }
    }
}

/// Finite cone crown, apex up: apex point, base height and base radius, m.
/// Radius at height `z` is `base_r · (apex_z − z) / (apex_z − base_z)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cone {
    /// Apex point, m. Its height is the crown top.
    pub apex: [f64; 3],
    /// Height of the base plane, m (crown base).
    pub base_z_m: f64,
    /// Radius of the base disc, m.
    pub base_r_m: f64,
}

impl Cone {
    /// A cone. Panics unless `apex_z > base_z > -inf`, `base_r > 0`, all finite.
    pub fn new(apex: [f64; 3], base_z_m: f64, base_r_m: f64) -> Self {
        assert!(base_z_m.is_finite() && apex.iter().all(|v| v.is_finite()), "cone must be finite");
        assert!(apex[2] > base_z_m, "apex must be above the base plane");
        assert!(base_r_m > 0.0 && base_r_m.is_finite(), "base radius must be > 0");
        Cone {
            apex,
            base_z_m,
            base_r_m,
        }
    }

    /// Slope `m = base_r / height`, so the radius at height z is `m · (apex_z − z)`.
    pub fn slope(&self) -> f64 {
        self.base_r_m / (self.apex[2] - self.base_z_m)
    }

    /// Parameter interval `[t0, t1]` of the ray inside the finite cone (base disc
    /// included, upper nappe excluded). `t` may be negative. `None` if the line
    /// misses the cone.
    ///
    /// Inside the double cone: `a t² + b t + c ≤ 0` with, for `ō = o − apex` in x
    /// and y, `w = apex_z − o_z` and `m` the slope:
    /// `a = dx² + dy² − m² dz²`, `b = 2(ōx dx + ōy dy + m² w dz)`,
    /// `c = ōx² + ōy² − m² w²` (BLOCKERS_OPUS §12). The finite cone is the part of
    /// the double cone with `base_z ≤ z ≤ apex_z`, so the slab is intersected in.
    pub fn chord(&self, ray: &Ray) -> Option<(f64, f64)> {
        let m2 = self.slope() * self.slope();
        let ox = ray.o[0] - self.apex[0];
        let oy = ray.o[1] - self.apex[1];
        let w = self.apex[2] - ray.o[2];
        let [dx, dy, dz] = ray.d;
        let a = dx * dx + dy * dy - m2 * dz * dz;
        let b = 2.0 * (ox * dx + oy * dy + m2 * w * dz);
        let c = ox * ox + oy * oy - m2 * w * w;

        // Slab: base_z ≤ o_z + t dz ≤ apex_z.
        let slab = if dz.abs() < 1e-12 {
            if ray.o[2] >= self.base_z_m && ray.o[2] <= self.apex[2] {
                (f64::NEG_INFINITY, f64::INFINITY)
            } else {
                return None;
            }
        } else {
            let t_base = (self.base_z_m - ray.o[2]) / dz;
            let t_apex = (self.apex[2] - ray.o[2]) / dz;
            (t_base.min(t_apex), t_base.max(t_apex))
        };

        // The set is convex, so at most one piece survives the slab. Keep the hull
        // of any survivors (a guard against rounding at a tangent).
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for &piece in le_zero_pieces(a, b, c).as_slice() {
            if let Some((t0, t1)) = clip(piece, slab) {
                lo = lo.min(t0);
                hi = hi.max(t1);
            }
        }
        if lo <= hi && lo.is_finite() && hi.is_finite() {
            Some((lo, hi))
        } else {
            None
        }
    }
}

/// One piece of a ray's path inside a crown cell.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Segment {
    /// Start parameter, m along the ray.
    pub t0: f64,
    /// End parameter, m along the ray (`t1 > t0`).
    pub t1: f64,
    /// Shell index, 0 = innermost. Always 0 for cones.
    pub shell: u8,
    /// Height slice index, 0 = bottom.
    pub slice: u8,
}

impl Segment {
    /// Length, m (the ray is unit, so `t` is distance).
    pub fn length(&self) -> f64 {
        self.t1 - self.t0
    }

    /// Flat cell index, shell-major (matches `CrownCells::index`).
    pub fn cell(&self, n_slice: u8) -> usize {
        self.shell as usize * n_slice as usize + self.slice as usize
    }
}

/// Scale of shell `k` (0-based) of `n_shell` equal-volume shells:
/// `((k + 1) / n_shell)^(1/3)`. The outermost shell has scale 1.
pub fn shell_scale(k: usize, n_shell: usize) -> f64 {
    assert!(n_shell >= 1 && k < n_shell, "shell index out of range");
    (((k + 1) as f64) / (n_shell as f64)).cbrt()
}

/// Parameters `t` where the ray crosses the horizontal planes that divide
/// `[z_lo, z_hi]` into `n_slice` equal slices (the `n_slice − 1` interior planes).
/// Empty for a horizontal ray.
pub fn slice_cuts(z_lo: f64, z_hi: f64, n_slice: u8, ray: &Ray) -> Vec<f64> {
    assert!(n_slice >= 1 && z_hi > z_lo, "slices need n ≥ 1 and z_hi > z_lo");
    let dz = ray.d[2];
    if dz.abs() < 1e-12 {
        return Vec::new();
    }
    (1..n_slice)
        .map(|k| {
            let zk = z_lo + (z_hi - z_lo) * k as f64 / n_slice as f64;
            (zk - ray.o[2]) / dz
        })
        .collect()
}

/// Slice index of height `z` in `[z_lo, z_hi]` (clamped to the range).
pub fn slice_index(z: f64, z_lo: f64, z_hi: f64, n_slice: u8) -> u8 {
    let f = ((z - z_lo) / (z_hi - z_lo) * n_slice as f64).floor();
    f.clamp(0.0, n_slice as f64 - 1.0) as u8
}

/// Split the chord `[t0, t1]` at the cut parameters. Cuts outside the chord are
/// ignored. Returns the non-empty pieces in order; their lengths sum to `t1 − t0`
/// (telescoping, so the closure error is rounding only).
pub fn partition(chord: (f64, f64), cuts: &[f64]) -> Vec<(f64, f64)> {
    let (t0, t1) = chord;
    let mut pts = Vec::with_capacity(cuts.len() + 2);
    pts.push(t0);
    let mut inner: Vec<f64> = cuts.iter().copied().filter(|&c| c > t0 && c < t1).collect();
    inner.sort_by(|a, b| a.partial_cmp(b).expect("cut parameters must not be NaN"));
    pts.extend(inner);
    pts.push(t1);
    pts.windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| (w[0], w[1]))
        .collect()
}

/// Segments of a ray through an ellipsoid crown, cut at the shell surfaces and
/// the slice planes. Each segment gets its shell (smallest scale whose surface
/// contains its midpoint) and its slice (midpoint height). Empty if the ray misses.
pub fn ellipsoid_segments(e: &Ellipsoid, ray: &Ray, n_shell: u8, n_slice: u8) -> Vec<Segment> {
    let mut cuts = Vec::new();
    let mut out = Vec::new();
    ellipsoid_segments_into(e, ray, n_shell, n_slice, &mut cuts, &mut out);
    out
}

/// [`ellipsoid_segments`] into `out`, with `cuts` as scratch. Both are cleared first,
/// so a caller can reuse them for every ray. The arithmetic is the same as the
/// allocating form, in the same order.
pub fn ellipsoid_segments_into(
    e: &Ellipsoid,
    ray: &Ray,
    n_shell: u8,
    n_slice: u8,
    cuts: &mut Vec<f64>,
    out: &mut Vec<Segment>,
) {
    out.clear();
    cuts.clear();
    let outer = match e.chord(ray) {
        Some(c) => c,
        None => return,
    };
    let n_sh = n_shell as usize;
    assert!(n_sh >= 1, "shell index out of range");
    // The outermost shell is the crown itself, so only inner shells add cuts.
    for k in 0..n_sh - 1 {
        if let Some((s0, s1)) = e.scaled(shell_scale(k, n_sh)).chord(ray) {
            cuts.push(s0);
            cuts.push(s1);
        }
    }
    let (z_lo, z_hi) = e.z_range();
    push_slice_cuts(z_lo, z_hi, n_slice, ray, cuts);
    for_each_piece(outer, cuts, |t0, t1| {
        let mid = 0.5 * (t0 + t1);
        let p = ray.at(mid);
        let level = e.level(p);
        let shell = (0..n_sh)
            .position(|k| {
                let s = shell_scale(k, n_sh);
                level <= s * s
            })
            .unwrap_or(n_sh - 1) as u8;
        let slice = slice_index(p[2], z_lo, z_hi, n_slice);
        out.push(Segment { t0, t1, shell, slice });
    });
}

/// Segments of a ray through a cone crown, cut at the slice planes (one shell).
/// Empty if the ray misses.
pub fn cone_segments(cone: &Cone, ray: &Ray, n_slice: u8) -> Vec<Segment> {
    let mut cuts = Vec::new();
    let mut out = Vec::new();
    cone_segments_into(cone, ray, n_slice, &mut cuts, &mut out);
    out
}

/// [`cone_segments`] into `out`, with `cuts` as scratch. Both are cleared first.
pub fn cone_segments_into(cone: &Cone, ray: &Ray, n_slice: u8, cuts: &mut Vec<f64>, out: &mut Vec<Segment>) {
    out.clear();
    cuts.clear();
    let outer = match cone.chord(ray) {
        Some(c) => c,
        None => return,
    };
    let z_lo = cone.base_z_m;
    let z_hi = cone.apex[2];
    push_slice_cuts(z_lo, z_hi, n_slice, ray, cuts);
    for_each_piece(outer, cuts, |t0, t1| {
        let mid = 0.5 * (t0 + t1);
        let z = ray.at(mid)[2];
        out.push(Segment {
            t0,
            t1,
            shell: 0,
            slice: slice_index(z, z_lo, z_hi, n_slice),
        });
    });
}

/// Append the slice-plane cuts of [`slice_cuts`] to `out`.
fn push_slice_cuts(z_lo: f64, z_hi: f64, n_slice: u8, ray: &Ray, out: &mut Vec<f64>) {
    assert!(n_slice >= 1 && z_hi > z_lo, "slices need n ≥ 1 and z_hi > z_lo");
    let dz = ray.d[2];
    if dz.abs() < 1e-12 {
        return;
    }
    for k in 1..n_slice {
        let zk = z_lo + (z_hi - z_lo) * k as f64 / n_slice as f64;
        out.push((zk - ray.o[2]) / dz);
    }
}

/// Call `f` on each non-empty piece of the chord split at `cuts`, in order. Same pieces
/// as [`partition`]. `cuts` is sorted in place (it is scratch).
fn for_each_piece(chord: (f64, f64), cuts: &mut Vec<f64>, mut f: impl FnMut(f64, f64)) {
    let (t0, t1) = chord;
    cuts.retain(|&c| c > t0 && c < t1);
    cuts.sort_by(|a, b| a.partial_cmp(b).expect("cut parameters must not be NaN"));
    let mut prev = t0;
    for &t in cuts.iter().chain(std::iter::once(&t1)) {
        if t > prev {
            f(prev, t);
        }
        prev = t;
    }
}

/// Euclidean norm.
fn norm(v: [f64; 3]) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// Real roots of `a t² + b t + c` (with `a ≠ 0`), sorted, using the cancellation-free
/// form. `None` if the discriminant is negative.
fn quadratic_roots(a: f64, b: f64, c: f64) -> Option<(f64, f64)> {
    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }
    let q = -0.5 * (b + b.signum() * disc.sqrt());
    if q == 0.0 {
        // b = 0 and disc = 0, so c = 0: double root at zero.
        return Some((0.0, 0.0));
    }
    let r1 = q / a;
    let r2 = c / q;
    Some(if r1 <= r2 { (r1, r2) } else { (r2, r1) })
}

/// Solution set of `a t² + b t + c ≤ 0` as at most two closed intervals. Infinite
/// ends are allowed. The degenerate linear and whole-line cases are handled.
/// Up to two intervals, as returned by [`le_zero_pieces`]. No heap allocation.
#[derive(Clone, Copy, Debug)]
struct Pieces {
    n: usize,
    p: [(f64, f64); 2],
}

impl Pieces {
    fn as_slice(&self) -> &[(f64, f64)] {
        &self.p[..self.n]
    }
}

#[cfg(test)]
fn le_zero(a: f64, b: f64, c: f64) -> Vec<(f64, f64)> {
    le_zero_pieces(a, b, c).as_slice().to_vec()
}

/// The set `{t : a t² + b t + c ≤ 0}` as at most two intervals, sorted. Same arithmetic
/// as the list form, without allocating.
fn le_zero_pieces(a: f64, b: f64, c: f64) -> Pieces {
    let none = Pieces { n: 0, p: [(0.0, 0.0); 2] };
    let one = |x: f64, y: f64| Pieces { n: 1, p: [(x, y), (0.0, 0.0)] };
    let two = |x: f64, y: f64, z: f64, w: f64| Pieces { n: 2, p: [(x, y), (z, w)] };
    if a == 0.0 {
        if b == 0.0 {
            return if c <= 0.0 { one(f64::NEG_INFINITY, f64::INFINITY) } else { none };
        }
        let r = -c / b;
        return if b > 0.0 { one(f64::NEG_INFINITY, r) } else { one(r, f64::INFINITY) };
    }
    match quadratic_roots(a, b, c) {
        None => {
            if a > 0.0 {
                none
            } else {
                one(f64::NEG_INFINITY, f64::INFINITY)
            }
        }
        Some((r1, r2)) => {
            if a > 0.0 {
                one(r1, r2)
            } else {
                two(f64::NEG_INFINITY, r1, r2, f64::INFINITY)
            }
        }
    }
}

/// Intersection of two closed intervals, if non-empty.
fn clip(a: (f64, f64), b: (f64, f64)) -> Option<(f64, f64)> {
    let lo = a.0.max(b.0);
    let hi = a.1.min(b.1);
    if lo <= hi {
        Some((lo, hi))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    fn close(a: f64, b: f64, tol: f64) -> bool {
        (a - b).abs() <= tol
    }

    /// Hand-chosen hemlock cone: apex (3, 4, 20), base 6 m, base radius 3.5 m.
    fn hemlock() -> Cone {
        Cone::new([3.0, 4.0, 20.0], 6.0, 3.5)
    }

    /// Brute-force march of the forward ray through the cone, the same test as
    /// `clump_cone.py` (inside if z in [base, apex] and r ≤ R(z)). Returns the length.
    fn march_cone(cone: &Cone, ray: &Ray, step: f64) -> f64 {
        let mut n = 0usize;
        let mut t = 0.0;
        while t < 60.0 {
            let p = ray.at(t);
            let z = p[2];
            if z >= cone.base_z_m && z <= cone.apex[2] {
                let frac = (cone.apex[2] - z) / (cone.apex[2] - cone.base_z_m);
                let r2 = (p[0] - cone.apex[0]).powi(2) + (p[1] - cone.apex[1]).powi(2);
                if r2 <= (cone.base_r_m * frac).powi(2) {
                    n += 1;
                }
            }
            t += step;
        }
        n as f64 * step
    }

    /// Forward-only (t ≥ 0) length of an analytic chord.
    fn forward_len(chord: Option<(f64, f64)>) -> f64 {
        match chord {
            None => 0.0,
            Some((t0, t1)) => (t1 - t0.max(0.0)).max(0.0),
        }
    }

    #[test]
    fn quadratic_roots_are_sorted_and_stable() {
        // (t - 1)(t - 3) = t² - 4t + 3.
        assert_eq!(quadratic_roots(1.0, -4.0, 3.0), Some((1.0, 3.0)));
        // Cancellation case: roots 1e-8 and 1e8 with b = -(1e8 + 1e-8).
        let (r1, r2) = quadratic_roots(1.0, -(1e8 + 1e-8), 1.0).unwrap();
        assert!(close(r1, 1e-8, 1e-16), "small root {r1}");
        assert!(close(r2, 1e8, 1e-6), "large root {r2}");
        assert_eq!(quadratic_roots(1.0, 0.0, 1.0), None);
    }

    #[test]
    fn le_zero_covers_linear_and_negative_leading_cases() {
        assert_eq!(le_zero(0.0, 2.0, -4.0), vec![(f64::NEG_INFINITY, 2.0)]);
        assert_eq!(le_zero(0.0, -2.0, -4.0), vec![(-2.0, f64::INFINITY)]);
        assert!(le_zero(0.0, 0.0, 1.0).is_empty());
        // -t² - 1 ≤ 0 holds everywhere (negative discriminant, a < 0).
        assert_eq!(le_zero(-1.0, 0.0, -1.0), vec![(f64::NEG_INFINITY, f64::INFINITY)]);
        // -t² + 1 ≤ 0 holds for |t| ≥ 1.
        assert_eq!(
            le_zero(-1.0, 0.0, 1.0),
            vec![(f64::NEG_INFINITY, -1.0), (1.0, f64::INFINITY)]
        );
        // t² - 1 ≤ 0 holds on [-1, 1].
        assert_eq!(le_zero(1.0, 0.0, -1.0), vec![(-1.0, 1.0)]);
    }

    #[test]
    fn ellipsoid_axis_chords_are_exact() {
        let sphere = Ellipsoid::new([0.0, 0.0, 0.0], 1.0, 1.0);
        // Along x from outside: the diameter, 2 m, entered at x = -1.
        let r = Ray::new([-5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let (t0, t1) = sphere.chord(&r).unwrap();
        assert!(close(t0, 4.0, EPS) && close(t1, 6.0, EPS));
        // From the centre: the chord straddles t = 0.
        let r = Ray::new([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let (t0, t1) = sphere.chord(&r).unwrap();
        assert!(close(t0, -1.0, EPS) && close(t1, 1.0, EPS));

        // Semi-axes (2, 1, 3) centred at (1, 2, 3): vertical through the centre
        // gives 2 × 3 = 6 m, horizontal along x gives 2 × 2 = 4 m.
        let e = Ellipsoid::new([1.0, 2.0, 3.0], 2.0, 3.0);
        let (a, b) = e.chord(&Ray::new([1.0, 2.0, -10.0], [0.0, 0.0, 1.0])).unwrap();
        assert!(close(b - a, 6.0, EPS));
        let (a, b) = e.chord(&Ray::new([-10.0, 2.0, 3.0], [1.0, 0.0, 0.0])).unwrap();
        assert!(close(b - a, 4.0, EPS));
    }

    #[test]
    fn ellipsoid_miss_and_tangent() {
        let sphere = Ellipsoid::new([0.0, 0.0, 0.0], 1.0, 1.0);
        assert!(sphere.chord(&Ray::new([-5.0, 1.5, 0.0], [1.0, 0.0, 0.0])).is_none());
        // Tangent ray gives a zero-length chord, not a miss.
        let (a, b) = sphere.chord(&Ray::new([-5.0, 1.0, 0.0], [1.0, 0.0, 0.0])).unwrap();
        assert!(close(a, b, 1e-12));
    }

    #[test]
    fn cone_vertical_axis_chord_is_crown_depth() {
        let c = hemlock();
        // Ray on the axis from below the base: the full height, 20 − 6 = 14 m.
        let r = Ray::new([3.0, 4.0, 0.0], [0.0, 0.0, 1.0]);
        let (t0, t1) = c.chord(&r).unwrap();
        assert!(close(t0, 6.0, EPS) && close(t1, 20.0, EPS));
        // From inside the crown going up: z_a − o_z = 20 − 12 = 8 m forward.
        let r = Ray::new([3.0, 4.0, 12.0], [0.0, 0.0, 1.0]);
        let (t0, t1) = c.chord(&r).unwrap();
        assert!(close(t1 - t0, 14.0, EPS));
        assert!(close(forward_len(Some((t0, t1))), 8.0, EPS));
    }

    #[test]
    fn cone_horizontal_chord_is_exact() {
        let c = hemlock();
        // At height 10 the radius is 3.5 × (20 − 10)/14 = 2.5 m. A horizontal ray
        // along x through the axis crosses the full diameter: 5 m.
        let r = Ray::new([-10.0, 4.0, 10.0], [1.0, 0.0, 0.0]);
        let (t0, t1) = c.chord(&r).unwrap();
        assert!(close(t1 - t0, 5.0, EPS));
        // Entry at x = 3 − 2.5 = 0.5, so t0 = 10.5 (o at x = −10 → 10.5 m along).
        assert!(close(t0, 10.5, EPS), "t0 = {t0}");
        // Above the apex (z = 21) and below the base (z = 5): nothing.
        assert!(c.chord(&Ray::new([-10.0, 4.0, 21.0], [1.0, 0.0, 0.0])).is_none());
        assert!(c.chord(&Ray::new([-10.0, 4.0, 5.0], [1.0, 0.0, 0.0])).is_none());
    }

    #[test]
    fn cone_chord_matches_march_on_oblique_rays() {
        let c = hemlock();
        // Hand-chosen floor-to-sky rays (altitude, azimuth from south in degrees).
        let cases = [
            ([3.0, 4.0, 0.0], 50.0, 30.0),
            ([1.2, 6.5, 0.0], 40.0, -60.0),
            ([8.0, 1.0, 2.0], 62.0, 110.0),
            ([3.5, 4.0, 9.0], 25.0, 0.0),
            ([0.0, 0.0, 0.0], 70.0, -150.0),
        ];
        for (o, alt, az) in cases {
            let (h, th) = (f64::to_radians(alt), f64::to_radians(az));
            let d = [h.cos() * th.sin(), -h.cos() * th.cos(), h.sin()];
            let r = Ray::new(o, d);
            let analytic = forward_len(c.chord(&r));
            let marched = march_cone(&c, &r, 1e-3);
            assert!(
                (analytic - marched).abs() <= 0.01,
                "ray {o:?} alt {alt} az {az}: analytic {analytic:.4} vs march {marched:.4}"
            );
        }
    }

    #[test]
    fn cone_segments_partition_and_slices() {
        let c = hemlock();
        let r = Ray::new([3.0, 4.0, 0.0], [0.0, 0.0, 1.0]);
        let segs = cone_segments(&c, &r, 4);
        // Four slices of 14/4 = 3.5 m each along the axis.
        assert_eq!(segs.len(), 4);
        for (k, s) in segs.iter().enumerate() {
            assert_eq!(s.slice as usize, k);
            assert_eq!(s.shell, 0);
            assert!(close(s.length(), 3.5, EPS));
        }
    }

    #[test]
    fn ellipsoid_shells_on_axis_match_scaled_radii() {
        // Unit sphere, 3 shells × 1 slice, vertical ray through the centre. The
        // innermost shell has half-height λ0 = 3^(-1/3), the middle λ1 = (2/3)^(1/3).
        let s = Ellipsoid::new([0.0, 0.0, 0.0], 1.0, 1.0);
        let r = Ray::new([0.0, 0.0, -2.0], [0.0, 0.0, 1.0]);
        let segs = ellipsoid_segments(&s, &r, 3, 1);
        let mut by_shell = [0.0f64; 3];
        for seg in &segs {
            by_shell[seg.shell as usize] += seg.length();
        }
        let l0 = shell_scale(0, 3);
        let l1 = shell_scale(1, 3);
        assert!(close(by_shell[0], 2.0 * l0, 1e-9), "{by_shell:?}");
        assert!(close(by_shell[1], 2.0 * (l1 - l0), 1e-9), "{by_shell:?}");
        assert!(close(by_shell[2], 2.0 * (1.0 - l1), 1e-9), "{by_shell:?}");
        assert!(close(by_shell.iter().sum::<f64>(), 2.0, 1e-9));
    }

    #[test]
    fn ellipsoid_slices_split_height_evenly() {
        let s = Ellipsoid::new([0.0, 0.0, 0.0], 1.0, 1.0);
        let r = Ray::new([0.0, 0.0, -2.0], [0.0, 0.0, 1.0]);
        let segs = ellipsoid_segments(&s, &r, 1, 4);
        let mut by_slice = [0.0f64; 4];
        for seg in &segs {
            by_slice[seg.slice as usize] += seg.length();
        }
        for v in by_slice {
            assert!(close(v, 0.5, 1e-9), "{by_slice:?}");
        }
    }

    /// Small deterministic generator for random test rays (no crates).
    fn lcg(state: &mut u64) -> f64 {
        *state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((*state >> 11) as f64) / ((1u64 << 53) as f64)
    }

    #[test]
    fn per_ray_closure_is_exact_for_ellipsoids_and_cones() {
        let mut s = 12345u64;
        let e = Ellipsoid::new([5.0, 5.0, 10.0], 2.5, 4.0);
        let c = hemlock();
        let mut hits = 0;
        for _ in 0..5000 {
            let o = [
                lcg(&mut s) * 30.0 - 5.0,
                lcg(&mut s) * 30.0 - 5.0,
                lcg(&mut s) * 25.0 - 2.0,
            ];
            let dir = [
                lcg(&mut s) * 2.0 - 1.0,
                lcg(&mut s) * 2.0 - 1.0,
                lcg(&mut s) * 2.0 - 1.0,
            ];
            if norm(dir) < 1e-3 {
                continue;
            }
            let r = Ray::new(o, dir);

            if let Some(chord) = e.chord(&r) {
                let segs = ellipsoid_segments(&e, &r, 3, 4);
                let sum: f64 = segs.iter().map(Segment::length).sum();
                assert!(close(sum, chord.1 - chord.0, 1e-9), "ellipsoid closure {sum}");
                for seg in &segs {
                    assert!((seg.shell as usize) < 3 && (seg.slice as usize) < 4);
                    let mid = r.at(0.5 * (seg.t0 + seg.t1));
                    assert!(e.level(mid) <= 1.0 + 1e-9, "segment outside crown");
                }
                hits += 1;
            }
            if let Some(chord) = c.chord(&r) {
                let segs = cone_segments(&c, &r, 4);
                let sum: f64 = segs.iter().map(Segment::length).sum();
                assert!(close(sum, chord.1 - chord.0, 1e-9), "cone closure {sum}");
                hits += 1;
            }
        }
        assert!(hits > 500, "too few hits to test closure ({hits})");
    }

    /// A tree with the given species and crown, cells from the species default.
    fn crown_tree(species: crate::species::Species, base: f64, height: f64, radius: f64) -> crate::state::Tree {
        use crate::state::{CrownCells, Tree};
        let cells = CrownCells::for_species(species);
        let n = cells.n_cells();
        Tree {
            id: 1,
            species,
            x_m: 10.0,
            y_m: 20.0,
            crown_offset_m: [0.5, -0.25],
            height_m: height,
            crown_base_m: base,
            dbh_cm: 20.0,
            crown_radius_m: radius,
            cells,
            stem_dry_g: 1.0,
            sapwood_dry_g: 0.5,
            reserve_g_c: 0.0,
            born_year: 1990,
            lagged_light: crate::light::PerPass {
                spring: vec![0.0; n],
                summer: vec![0.0; n],
                sky: vec![0.0; n],
            },
            npp_history_g_c: Vec::new(),
        }
    }

    #[test]
    fn crown_geometry_shape_and_placement() {
        use crate::species::Species;
        let maple = crown_tree(Species::SugarMaple, 4.0, 12.0, 2.5);
        match crown_geometry(&maple) {
            Some(Crown::Ellipsoid(e)) => {
                assert!(close(e.centre[0], 10.5, EPS) && close(e.centre[1], 19.75, EPS));
                assert!(close(e.centre[2], 8.0, EPS));
                assert!(close(e.horiz_m, 2.5, EPS) && close(e.vert_m, 4.0, EPS));
            }
            other => panic!("expected ellipsoid, got {other:?}"),
        }
        let hem = crown_tree(Species::EasternHemlock, 6.0, 20.0, 3.5);
        match crown_geometry(&hem) {
            Some(Crown::Cone(c)) => {
                assert!(close(c.apex[2], 20.0, EPS) && close(c.base_z_m, 6.0, EPS));
                assert!(close(c.base_r_m, 3.5, EPS));
            }
            other => panic!("expected cone, got {other:?}"),
        }
        // No volume: zero radius or height not above the base.
        assert_eq!(crown_geometry(&crown_tree(Species::SugarMaple, 4.0, 12.0, 0.0)), None);
        assert_eq!(crown_geometry(&crown_tree(Species::EasternHemlock, 12.0, 12.0, 2.0)), None);
    }

    #[test]
    fn cell_volumes_sum_to_crown_volume() {
        use crate::species::Species;
        let cases = [
            crown_tree(Species::SugarMaple, 4.0, 12.0, 2.5),
            crown_tree(Species::RedOak, 1.0, 17.0, 4.2),
            crown_tree(Species::WhitePine, 0.0, 9.0, 1.1),
            crown_tree(Species::EasternHemlock, 6.0, 20.0, 3.5),
        ];
        for tree in &cases {
            let crown = crown_geometry(tree).expect("crown has volume");
            let total = crown.volume_m3();
            let (ns, nl) = (tree.cells.n_shell as usize, tree.cells.n_slice as usize);
            // Also check other shell and slice counts for ellipsoids.
            let counts: Vec<(usize, usize)> = match crown {
                Crown::Ellipsoid(_) => vec![(ns, nl), (1, 1), (3, 4), (5, 7)],
                Crown::Cone(_) => vec![(1, nl), (1, 1), (1, 9)],
            };
            for (n_shell, n_slice) in counts {
                let v = crown.cell_volumes(n_shell, n_slice);
                assert_eq!(v.len(), n_shell * n_slice);
                assert!(v.iter().all(|&x| x >= 0.0 && x.is_finite()));
                let sum: f64 = v.iter().sum();
                assert!(
                    (sum - total).abs() <= 1e-6 * total,
                    "{:?} shells {n_shell} slices {n_slice}: sum {sum} vs volume {total}",
                    tree.species
                );
            }
        }
    }

    #[test]
    fn ellipsoid_cell_volumes_match_numerical_integration() {
        use crate::species::Species;
        let tree = crown_tree(Species::RedOak, 1.0, 17.0, 4.2);
        let crown = crown_geometry(&tree).unwrap();
        let Crown::Ellipsoid(e) = crown else { panic!("expected ellipsoid") };
        let (n_shell, n_slice) = (3usize, 4usize);
        let v = crown.cell_volumes(n_shell, n_slice);
        // Midpoint rule in height over the crown, counting the shell by level.
        let steps = 200_000usize;
        let du = 2.0 / steps as f64;
        let mut num = vec![0.0; n_shell * n_slice];
        for i in 0..steps {
            let u = -1.0 + (i as f64 + 0.5) * du;
            let z = e.centre[2] + e.vert_m * u;
            let j = slice_index(z, e.z_range().0, e.z_range().1, n_slice as u8) as usize;
            for k in 0..n_shell {
                let s = shell_scale(k, n_shell);
                let hi = (s * s - u * u).max(0.0);
                let lo = if k == 0 {
                    0.0
                } else {
                    let s0 = shell_scale(k - 1, n_shell);
                    (s0 * s0 - u * u).max(0.0)
                };
                num[k * n_slice + j] += std::f64::consts::PI * e.horiz_m * e.horiz_m * e.vert_m * (hi - lo) * du;
            }
        }
        for (a, b) in v.iter().zip(&num) {
            assert!((a - b).abs() <= 1e-6 * v.iter().sum::<f64>(), "analytic {a} vs numeric {b}");
        }
    }

    #[test]
    fn ellipsoid_shells_have_equal_volume() {
        use crate::species::Species;
        let crown = crown_geometry(&crown_tree(Species::SugarMaple, 4.0, 12.0, 2.5)).unwrap();
        let (n_shell, n_slice) = (3usize, 4usize);
        let v = crown.cell_volumes(n_shell, n_slice);
        let per_shell = crown.volume_m3() / n_shell as f64;
        for k in 0..n_shell {
            let shell_sum: f64 = v[k * n_slice..(k + 1) * n_slice].iter().sum();
            assert!((shell_sum - per_shell).abs() <= 1e-9 * per_shell, "shell {k}: {shell_sum}");
        }
    }

    #[test]
    fn hemlock_cone_volume_matches_formula() {
        use crate::species::Species;
        // Apex at 20 m, base at 6 m, base radius 3.5 m: V = π · 3.5² · 14 / 3.
        let tree = crown_tree(Species::EasternHemlock, 6.0, 20.0, 3.5);
        let crown = crown_geometry(&tree).unwrap();
        let expected = PI * 3.5 * 3.5 * 14.0 / 3.0;
        assert!((crown.volume_m3() - expected).abs() <= 1e-9 * expected);
        // Four slices: the top slice is the small cone above 3/4 of the height, V/64.
        let v = crown.cell_volumes(1, 4);
        assert!((v[3] - expected / 64.0).abs() <= 1e-9 * expected);
        // Bottom slice: V (1 − (3/4)³) = 37/64 V.
        assert!((v[0] - expected * 37.0 / 64.0).abs() <= 1e-9 * expected);
        let sum: f64 = v.iter().sum();
        assert!((sum - expected).abs() <= 1e-6 * expected);
    }

    #[test]
    #[should_panic(expected = "one shell")]
    fn cone_rejects_multiple_shells() {
        use crate::species::Species;
        let crown = crown_geometry(&crown_tree(Species::EasternHemlock, 6.0, 20.0, 3.5)).unwrap();
        let _ = crown.cell_volumes(3, 4);
    }
}
