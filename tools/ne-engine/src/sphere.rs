//! Crown-envelope light model (CPU): each crown is an ellipsoid, and the sun is traced with rays.
//!
//! Geometry: crown base = height × (1 − CR), crown length = height × CR, so crown ratio sets the
//! crown base (a pasture tree with a high crown ratio reaches low; a forest tree sits high on a
//! bare trunk). Horizontal radius is half the forest-grown crown width (source 01) where the
//! species has one, else the Beaudet radius (0.1 × DBH cm). Vertical half-length is half the crown
//! length. A sphere is the special case where the two match.
//!
//! Light: for each crown and each sun sample, a ray runs from the crown centre toward the sun.
//! Transmittance = exp(−Σ k_m × chord), where chord is the path length inside each crown the ray
//! crosses, and k_m is the extinction per metre. Wrap: each tree is copied to its 8 neighbours in
//! the torus, so a ray can cross a block edge. Crowns are found by a bounding-volume hierarchy
//! (median split), so a ray does not test every crown.
//!
//! Placeholders (constants): k per metre for deciduous and evergreen crowns, leaf-on months,
//! latitude. Not modelled: crown shape beyond ellipsoids, crown density within the crown, trunk.

use crate::constants::*;
use crate::light::{sun_samples, CrownLight, LEAF_ON_MONTHS};
use crate::Tree;

/// Ellipsoidal crown envelope, metres. Centre (x, y, zc); horizontal radius r; vertical half-length hz.
#[derive(Clone, Copy, Debug)]
pub struct Envelope {
    pub x: f64,
    pub y: f64,
    pub zc: f64,
    pub r: f64,
    pub hz: f64,
}

/// Crown envelope for one tree. `wrap` maps the position into a block of that side (metres).
pub fn envelope(t: &Tree, wrap: Option<f64>) -> Envelope {
    let h = t.height * 0.3048;
    let beaudet_r = CROWN_RADIUS_COEF * t.dbh * 2.54;
    let (len, r) = match t.cr {
        Some(cr) => {
            let len = (cr / 100.0).clamp(0.0, 1.0) * h;
            let r = t.fcw.map(|w| 0.5 * w * 0.3048).unwrap_or(beaudet_r);
            (len, r)
        }
        None => (CROWN_DEPTH_COEF * h, beaudet_r),
    };
    let base = h - len;
    let (mut x, mut y) = (t.x * 0.3048, t.y * 0.3048);
    if let Some(l) = wrap {
        x = x.rem_euclid(l);
        y = y.rem_euclid(l);
    }
    Envelope { x, y, zc: base + 0.5 * len, r, hz: 0.5 * len }
}

/// One crown copy in the tracing set.
#[derive(Clone, Copy, Debug)]
pub struct Shade {
    pub owner: usize,
    /// true for the tree's own copy at zero shift (excluded for that tree's own rays)
    pub own: bool,
    pub env: Envelope,
    pub k_m: f64,
    pub evergreen: bool,
}

#[derive(Clone, Copy, Debug)]
struct Node {
    min: [f64; 3],
    max: [f64; 3],
    /// Leaf: range in `order`. Inner: left child index; right child is left + 1 only if built so.
    kind: NodeKind,
}

#[derive(Clone, Copy, Debug)]
enum NodeKind {
    Leaf { start: usize, count: usize },
    Inner { left: usize, right: usize },
}

/// Bounding-volume hierarchy over crown copies (median split on the widest axis).
pub struct Bvh {
    shades: Vec<Shade>,
    order: Vec<usize>,
    nodes: Vec<Node>,
}

fn env_bounds(e: &Envelope) -> ([f64; 3], [f64; 3]) {
    (
        [e.x - e.r, e.y - e.r, e.zc - e.hz],
        [e.x + e.r, e.y + e.r, e.zc + e.hz],
    )
}

impl Bvh {
    pub fn build(shades: Vec<Shade>) -> Self {
        let mut bvh = Bvh { order: (0..shades.len()).collect(), shades, nodes: Vec::new() };
        if !bvh.shades.is_empty() {
            let n = bvh.shades.len();
            bvh.build_range(0, n);
        }
        bvh
    }

    fn build_range(&mut self, start: usize, end: usize) -> usize {
        // bounds of the range
        let mut min = [f64::INFINITY; 3];
        let mut max = [f64::NEG_INFINITY; 3];
        for &i in &self.order[start..end] {
            let (lo, hi) = env_bounds(&self.shades[i].env);
            for a in 0..3 {
                min[a] = min[a].min(lo[a]);
                max[a] = max[a].max(hi[a]);
            }
        }
        let idx = self.nodes.len();
        const LEAF_MAX: usize = 4;
        if end - start <= LEAF_MAX {
            self.nodes.push(Node { min, max, kind: NodeKind::Leaf { start, count: end - start } });
            return idx;
        }
        // split on widest axis at the median centre
        let axis = (0..3)
            .max_by(|&a, &b| (max[a] - min[a]).partial_cmp(&(max[b] - min[b])).unwrap())
            .unwrap();
        let shades = &self.shades;
        self.order[start..end].sort_by(|&a, &b| {
            let ca = centre(&shades[a].env)[axis];
            let cb = centre(&shades[b].env)[axis];
            ca.partial_cmp(&cb).unwrap()
        });
        let mid = start + (end - start) / 2;
        // reserve this node, then build children
        self.nodes.push(Node { min, max, kind: NodeKind::Leaf { start: 0, count: 0 } });
        let left = self.build_range(start, mid);
        let right = self.build_range(mid, end);
        self.nodes[idx].kind = NodeKind::Inner { left, right };
        idx
    }

    /// Accumulate optical depth along the ray from `o` in unit direction `d`, for tree `owner`.
    /// Returns (tau_all, tau_evergreen_only). Crowns of `owner` at zero shift are skipped.
    pub fn optical_depth(&self, o: [f64; 3], d: [f64; 3], owner: usize) -> (f64, f64) {
        let mut tau_all = 0.0;
        let mut tau_ev = 0.0;
        if self.nodes.is_empty() {
            return (0.0, 0.0);
        }
        let mut stack = vec![0usize];
        while let Some(ni) = stack.pop() {
            let node = self.nodes[ni];
            if !ray_hits_box(o, d, node.min, node.max) {
                continue;
            }
            match node.kind {
                NodeKind::Leaf { start, count } => {
                    for &si in &self.order[start..start + count] {
                        let s = &self.shades[si];
                        if s.own && s.owner == owner {
                            continue;
                        }
                        let chord = ray_ellipsoid_chord(o, d, &s.env);
                        if chord > 0.0 {
                            let tau = s.k_m * chord;
                            tau_all += tau;
                            if s.evergreen {
                                tau_ev += tau;
                            }
                        }
                    }
                }
                NodeKind::Inner { left, right } => {
                    stack.push(left);
                    stack.push(right);
                }
            }
        }
        (tau_all, tau_ev)
    }
}

fn centre(e: &Envelope) -> [f64; 3] {
    [e.x, e.y, e.zc]
}

fn ray_hits_box(o: [f64; 3], d: [f64; 3], min: [f64; 3], max: [f64; 3]) -> bool {
    let mut tmin = 0.0f64;
    let mut tmax = f64::INFINITY;
    for a in 0..3 {
        if d[a].abs() < 1e-12 {
            if o[a] < min[a] || o[a] > max[a] {
                return false;
            }
        } else {
            let t1 = (min[a] - o[a]) / d[a];
            let t2 = (max[a] - o[a]) / d[a];
            let (lo, hi) = if t1 < t2 { (t1, t2) } else { (t2, t1) };
            tmin = tmin.max(lo);
            tmax = tmax.min(hi);
            if tmin > tmax {
                return false;
            }
        }
    }
    true
}

/// Length of the ray segment (t >= 0) inside an ellipsoid, metres. `d` is a unit vector.
pub fn ray_ellipsoid_chord(o: [f64; 3], d: [f64; 3], e: &Envelope) -> f64 {
    let a = [e.r, e.r, e.hz.max(1e-6)];
    let p = [o[0] - e.x, o[1] - e.y, o[2] - e.zc];
    let qa = (d[0] / a[0]).powi(2) + (d[1] / a[1]).powi(2) + (d[2] / a[2]).powi(2);
    let qb = 2.0 * (p[0] * d[0] / (a[0] * a[0]) + p[1] * d[1] / (a[1] * a[1]) + p[2] * d[2] / (a[2] * a[2]));
    let qc = (p[0] / a[0]).powi(2) + (p[1] / a[1]).powi(2) + (p[2] / a[2]).powi(2) - 1.0;
    let disc = qb * qb - 4.0 * qa * qc;
    if disc <= 0.0 || qa <= 0.0 {
        return 0.0;
    }
    let sq = disc.sqrt();
    let t1 = (-qb - sq) / (2.0 * qa);
    let t2 = (-qb + sq) / (2.0 * qa);
    let lo = t1.max(0.0);
    (t2 - lo).max(0.0)
}

/// Sun-traced light for every tree: rays from each crown centre toward each sun sample.
pub fn relative_light_sphere(trees: &[Tree], wrap: Option<f64>) -> Vec<CrownLight> {
    let n = trees.len();
    let side = wrap.unwrap_or(0.0);
    let offsets: Vec<(f64, f64)> = if wrap.is_some() {
        let mut v = Vec::with_capacity(9);
        for i in -1..=1 {
            for j in -1..=1 {
                v.push((i as f64 * side, j as f64 * side));
            }
        }
        v
    } else {
        vec![(0.0, 0.0)]
    };

    let envs: Vec<Envelope> = trees.iter().map(|t| envelope(t, wrap)).collect();
    let mut shades = Vec::with_capacity(n * offsets.len());
    for (owner, t) in trees.iter().enumerate() {
        let ev = EVERGREEN[t.species];
        let k_m = if ev { K_PER_M_EVERGREEN } else { K_PER_M_DECIDUOUS };
        for &(dx, dy) in &offsets {
            let mut env = envs[owner];
            env.x += dx;
            env.y += dy;
            shades.push(Shade {
                owner,
                own: dx == 0.0 && dy == 0.0,
                env,
                k_m,
                evergreen: ev,
            });
        }
    }
    let bvh = Bvh::build(shades);

    let samples = sun_samples();
    let mut sum_on = vec![0.0f64; n];
    let mut sum_off = vec![0.0f64; n];
    let (mut n_on, mut n_off) = (0usize, 0usize);
    for s in &samples {
        let leaf_on = LEAF_ON_MONTHS.contains(&s.month);
        if leaf_on {
            n_on += 1;
        } else {
            n_off += 1;
        }
        let ca = s.alt_rad.cos();
        let d = [s.toward_sun.0 * ca, s.toward_sun.1 * ca, s.alt_rad.sin()];
        for i in 0..n {
            let e = envs[i];
            let o = [e.x, e.y, e.zc];
            let (tau_all, tau_ev) = bvh.optical_depth(o, d, i);
            if leaf_on {
                sum_on[i] += (-tau_all).exp();
            } else {
                sum_off[i] += (-tau_ev).exp();
            }
        }
    }
    let total = (n_on + n_off) as f64;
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
