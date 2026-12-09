//! C2: exact orthographic fragment buffer (T15; BUILD_PLAN R1 candidate, R2 option A).
//!
//! For each direction the floor is covered by parallel orthographic rays, one per
//! floor cell (centre of the cell, on the ground plane, along `dir`). Every crown
//! cell is cut into exact fragments (analytic chords split at shell and slice
//! planes, from [`crate::geom`]). Each fragment is written to the pixel (ray) it
//! crosses, so a pixel's buffer is the depth-ordered list of cell segments on that
//! ray.
//!
//! Attribution per pixel is event-sorted k-share mixing (R2 option A, the same
//! rule as R0): the depth axis is split at every fragment boundary. In each
//! interval, the active cells share the light absorbed there in proportion to
//! `k_j / Σk`, and the transmittance falls by `exp(−Σk · len)`. This is exact for
//! each ray, so the only approximation is the ground sampling.
//!
//! Torus: a crown is imaged at every block shift whose shadow reaches the block,
//! so low-sun shadows that wrap past the edge are counted (SPEC §12 item 9).
//!
//! Ray grid and floor grid are separate (WAVE3 W3). Rays start at the centres of a
//! grid of spacing `cfg.ray_m`; each carries `weight × ray_area` of the direction's
//! light. Each floor cell (`cfg.floor_cell_m`) collects the rays whose centres lie in
//! it, so `cfg.floor_cell_m` must be an integer multiple of `cfg.ray_m`.
//!
//! Units are absolute mol PAR per pass (WAVE3 Q11, Settled first). `absorbed` and
//! `entering` are per tree cell; `transmitted` is per block. Energy closes exactly:
//! Σ absorbed + Σ transmitted = incident × area, all in mol.
//!
//! Entering (WAVE3 Q28): for each ray, the light at each point where it enters a
//! cell is added, summed over separate crossings. This matches R0.
//!
//! Spring transparency (WAVE3 W2): in the spring (leaf-off) pass a crown of a
//! deciduous species has extinction zero, so it does not shade the floor.
//! Conifers keep their extinction in every pass.

use super::{cell_offsets, incident_per_pass, ordered_fold, Direction, FloorGrid, LightConfig, LightModel, LightResult, Pass, PerPass, Sums};
use crate::geom::{cone_segments_into, crown_geometry, ellipsoid_segments_into, Cone, Crown, Ellipsoid, Ray, Segment};
use crate::state::Stand;

/// Candidate C2, the exact orthographic fragment buffer. Stateless.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct C2Fragment;

/// One crown-cell segment on one ray.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fragment {
    /// Ray index, row-major over the ray grid (`iy * n_rays + ix`).
    pixel: u32,
    /// Segment start along the ray, m (`t0 < t1`).
    t0: f64,
    /// Segment end along the ray, m.
    t1: f64,
    /// Global absorbed/entering index (`offsets[tree] + cell`).
    cell: u32,
    /// Extinction of the cell, m⁻¹.
    k: f64,
}

/// Axis-aligned box `[x0, x1] × [y0, y1] × [z0, z1]`, m.
#[derive(Clone, Copy, Debug)]
struct Boxed {
    x: [f64; 2],
    y: [f64; 2],
    z: [f64; 2],
}

/// Bounding box of a crown.
fn crown_box(crown: &Crown) -> Boxed {
    match *crown {
        Crown::Ellipsoid(e) => {
            let (z0, z1) = e.z_range();
            Boxed {
                x: [e.centre[0] - e.horiz_m, e.centre[0] + e.horiz_m],
                y: [e.centre[1] - e.horiz_m, e.centre[1] + e.horiz_m],
                z: [z0, z1],
            }
        }
        Crown::Cone(c) => Boxed {
            x: [c.apex[0] - c.base_r_m, c.apex[0] + c.base_r_m],
            y: [c.apex[1] - c.base_r_m, c.apex[1] + c.base_r_m],
            z: [c.base_z_m, c.apex[2]],
        },
    }
}

/// Crown translated by `(sx, sy)` m.
fn shifted(crown: &Crown, sx: f64, sy: f64) -> Crown {
    match *crown {
        Crown::Ellipsoid(e) => Crown::Ellipsoid(Ellipsoid::new(
            [e.centre[0] + sx, e.centre[1] + sy, e.centre[2]],
            e.horiz_m,
            e.vert_m,
        )),
        Crown::Cone(c) => Crown::Cone(Cone::new(
            [c.apex[0] + sx, c.apex[1] + sy, c.apex[2]],
            c.base_z_m,
            c.base_r_m,
        )),
    }
}

/// Ground-plane box of ray origins whose rays (direction `d`, `d_z > 0`) hit `b`.
/// A ray through height `p_z` starts at `p_h − p_z · d_h / d_z` on the ground, so the
/// extremes are the corners of `b`. The result is a superset of the true shadow.
fn shadow_box(b: &Boxed, s: [f64; 2]) -> ([f64; 2], [f64; 2]) {
    let mut x = [f64::INFINITY, f64::NEG_INFINITY];
    let mut y = [f64::INFINITY, f64::NEG_INFINITY];
    for &px in &b.x {
        for &pz in &b.z {
            let ox = px - pz * s[0];
            x[0] = x[0].min(ox);
            x[1] = x[1].max(ox);
        }
    }
    for &py in &b.y {
        for &pz in &b.z {
            let oy = py - pz * s[1];
            y[0] = y[0].min(oy);
            y[1] = y[1].max(oy);
        }
    }
    (x, y)
}

/// Integer range `[lo, hi]` of floor cells whose centres lie in `[a0, a1]` (m),
/// clipped to `0..n`. `None` when empty.
fn cell_range(a0: f64, a1: f64, cell: f64, n: usize) -> Option<(usize, usize)> {
    let lo = (a0 / cell - 0.5).ceil().max(0.0);
    let hi = (a1 / cell - 0.5).floor().min((n - 1) as f64);
    if !(lo.is_finite() && hi.is_finite()) || lo > hi {
        return None;
    }
    Some((lo as usize, hi as usize))
}

/// Ray grid for a floor grid: `(rays per floor cell along one side, rays per block side)`.
/// Panics unless the floor cell is an integer multiple (at least 1) of the ray spacing.
fn ray_grid(side_m: f64, cell_m: f64, ray_m: f64) -> (usize, usize) {
    assert!(ray_m.is_finite() && ray_m > 0.0, "ray spacing must be finite and > 0");
    let ratio = cell_m / ray_m;
    assert!(
        (ratio - ratio.round()).abs() < 1e-9 && ratio.round() >= 1.0,
        "floor cell {cell_m} m must be an integer multiple of ray spacing {ray_m} m"
    );
    let n_rays = (side_m / ray_m).round() as usize;
    (ratio.round() as usize, n_rays)
}

/// Block shifts `n` (integers) such that `[a0, a1] + n·side` meets `[0, side)`.
fn wrap_range(a0: f64, a1: f64, side: f64) -> std::ops::RangeInclusive<i64> {
    let lo = (-a1 / side).ceil() as i64;
    let hi = ((side - a0) / side).floor() as i64;
    lo..=hi
}

/// Event-sorted k-share mixing along one pixel's fragments.
///
/// Adds the per-cell absorbed and entering light for a ray carrying `scale` (weight
/// × cell area), and returns the transmittance that reaches the floor. `times` is a
/// scratch buffer, reused between calls.
fn mix_pixel(frags: &[Fragment], scale: f64, absorbed: &mut [f64], entering: &mut [f64], times: &mut Vec<f64>) -> f64 {
    if frags.is_empty() {
        return 1.0;
    }
    // Every fragment boundary, sun side first (largest t is nearest the light).
    times.clear();
    times.extend(frags.iter().flat_map(|f| [f.t0, f.t1]));
    times.sort_by(|a, b| b.partial_cmp(a).expect("fragment parameters must not be NaN"));
    times.dedup();
    let times: &[f64] = times;

    let mut light = 1.0;
    for (i, &top) in times.iter().enumerate() {
        // Entering light: a fragment's top is where its cell begins on this ray.
        for f in frags.iter().filter(|f| f.t1 == top) {
            entering[f.cell as usize] += scale * light;
        }
        let Some(&bottom) = times.get(i + 1) else {
            break;
        };
        let len = top - bottom;
        let covers = |f: &&Fragment| f.t0 <= bottom && f.t1 >= top;
        let k_sum: f64 = frags.iter().filter(covers).map(|f| f.k).sum();
        if k_sum > 0.0 {
            let att = (-k_sum * len).exp();
            let took = light * (1.0 - att);
            for f in frags.iter().filter(covers) {
                absorbed[f.cell as usize] += scale * took * f.k / k_sum;
            }
            light *= att;
        }
    }
    light
}

/// Directions per work unit in C2. One direction is the finest unit that keeps the
/// summation order fixed, so every direction can run on its own worker. The bytes
/// differ from the old 16-direction blocks at the last bit, and do not depend on the
/// thread count.
pub const C2_UNIT: usize = 1;

/// Reusable buffers for one worker, so the per-ray loop does not allocate.
#[derive(Default)]
struct Scratch {
    frags: Vec<Fragment>,
    times: Vec<f64>,
    cuts: Vec<f64>,
    segs: Vec<Segment>,
}

thread_local! {
    /// One set of buffers per worker thread, reused across directions and years.
    static SCRATCH: std::cell::RefCell<Scratch> = std::cell::RefCell::new(Scratch::default());
}

/// Stand-wide data for one C2 call, built once and shared by every block.
struct Prep<'a> {
    stand: &'a Stand,
    cfg: &'a LightConfig,
    side: f64,
    /// Floor cells per side.
    n: usize,
    /// Floor cells per ray cell along one side, and ray cells per block side.
    ratio: usize,
    nr: usize,
    offsets: Vec<usize>,
    len: usize,
    crowns: Vec<Option<(Crown, u8, u8)>>,
}

impl<'a> Prep<'a> {
    fn new(stand: &'a Stand, cfg: &'a LightConfig) -> Self {
        let side = stand.site.block_side_m;
        let n = FloorGrid::new(side, cfg.floor_cell_m).n;
        let (ratio, nr) = ray_grid(side, cfg.floor_cell_m, cfg.ray_m);
        for t in &stand.trees {
            // Crowns must not wrap onto themselves on the torus (SPEC §12 item 9).
            assert!(
                t.crown_radius_m < side / 2.0,
                "crown radius {} m must be below half the block side {side} m",
                t.crown_radius_m
            );
        }
        let offsets = cell_offsets(&stand.trees);
        let len = *offsets.last().unwrap_or(&0);
        // Crowns, with their cell grids, built once per call.
        let crowns: Vec<Option<(Crown, u8, u8)>> = stand
            .trees
            .iter()
            .map(|t| crown_geometry(t).map(|c| (c, t.cells.n_shell, t.cells.n_slice)))
            .collect();
        for (crown, ns, _) in crowns.iter().flatten() {
            if matches!(crown, Crown::Cone(_)) {
                assert_eq!(*ns, 1, "a cone crown has one shell");
            }
        }
        Prep { stand, cfg, side, n, ratio, nr, offsets, len, crowns }
    }

    /// Sums over one block of directions, added in direction order.
    fn block_sums(&self, dirs: &[Direction], scratch: &mut Scratch) -> Sums {
        let (stand, cfg, side, nr) = (self.stand, self.cfg, self.side, self.nr);
        let cell = cfg.floor_cell_m;
        let cell_area = cell * cell;
        let ray = cfg.ray_m;
        let ray_area = ray * ray;
        let npix = nr * nr;
        let n = self.n;
        let (ratio, offsets, crowns) = (self.ratio, &self.offsets, &self.crowns);
        let mut acc = Sums::zeros(n * n, self.len);
        let Scratch { frags, times, cuts, segs } = scratch;

        for d in dirs {
            let w = d.weight;
            let pass_floor = acc.floor.get_mut(d.pass);
            let norm = (d.dir[0] * d.dir[0] + d.dir[1] * d.dir[1] + d.dir[2] * d.dir[2]).sqrt();
            // No crown light below the horizon. The ground still receives the weight.
            if !(norm.is_finite() && norm > 0.0) || d.dir[2] / norm <= 1e-12 {
                for v in pass_floor.iter_mut() {
                    *v += w;
                }
                continue;
            }
            let u = [d.dir[0] / norm, d.dir[1] / norm, d.dir[2] / norm];
            let s = [u[0] / u[2], u[1] / u[2]];

            // Fragments of every crown image that any ray can reach.
            frags.clear();
            for (ti, tree) in stand.trees.iter().enumerate() {
                let Some((crown, ns, nsl)) = &crowns[ti] else {
                    continue;
                };
                // Spring is leaf-off: deciduous crowns are transparent (WAVE3 W2).
                let leaf_off = d.pass == Pass::Spring && !tree.species.is_conifer();
                let base = crown_box(crown);
                let (bx, by) = shadow_box(&base, s);
                let (xs, ys) = if cfg.torus {
                    (wrap_range(bx[0], bx[1], side), wrap_range(by[0], by[1], side))
                } else {
                    (0..=0, 0..=0)
                };
                for nx in xs {
                    for ny in ys.clone() {
                        let sx = nx as f64 * side;
                        let sy = ny as f64 * side;
                        let Some((ix0, ix1)) = cell_range(bx[0] + sx, bx[1] + sx, ray, nr) else {
                            continue;
                        };
                        let Some((iy0, iy1)) = cell_range(by[0] + sy, by[1] + sy, ray, nr) else {
                            continue;
                        };
                        let img = shifted(crown, sx, sy);
                        for iy in iy0..=iy1 {
                            for ix in ix0..=ix1 {
                                let o = [(ix as f64 + 0.5) * ray, (iy as f64 + 0.5) * ray, 0.0];
                                let r = Ray::new(o, u);
                                match &img {
                                    Crown::Ellipsoid(e) => ellipsoid_segments_into(e, &r, *ns, *nsl, cuts, segs),
                                    Crown::Cone(c) => cone_segments_into(c, &r, *nsl, cuts, segs),
                                };
                                let pixel = (iy * nr + ix) as u32;
                                for seg in segs.iter() {
                                    if seg.t1 <= 0.0 {
                                        continue;
                                    }
                                    let local = seg.cell(*nsl);
                                    let g = offsets[ti] + local;
                                    frags.push(Fragment {
                                        pixel,
                                        t0: seg.t0.max(0.0),
                                        t1: seg.t1,
                                        cell: g as u32,
                                        k: if leaf_off { 0.0 } else { tree.cells.k_per_m[local] },
                                    });
                                }
                            }
                        }
                    }
                }
            }
            frags.sort_by_key(|f| f.pixel);

            // Attribute each ray's depth-ordered fragments. Each ray carries
            // `w × ray_area` of absorbable flux, and its floor share goes to the
            // floor cell that contains it, as a per-m² value.
            let scale = w * ray_area;
            let pass_abs = acc.absorbed.get_mut(d.pass);
            let pass_ent = acc.entering.get_mut(d.pass);
            let mut start = 0;
            for pix in 0..npix {
                let mut end = start;
                while end < frags.len() && frags[end].pixel as usize == pix {
                    end += 1;
                }
                let t_floor = mix_pixel(&frags[start..end], scale, pass_abs, pass_ent, times);
                let (iy, ix) = (pix / nr, pix % nr);
                let floor_idx = (iy / ratio) * n + ix / ratio;
                pass_floor[floor_idx] += w * t_floor * ray_area / cell_area;
                start = end;
            }
        }
        acc
    }

    /// The light result from the summed blocks.
    fn finish(self, dirs: &[Direction], sums: Sums) -> LightResult {
        let cell_area = self.cfg.floor_cell_m * self.cfg.floor_cell_m;
        let mut floor = FloorGrid::new(self.side, self.cfg.floor_cell_m);
        floor.values = sums.floor;
        let incident = incident_per_pass(dirs);
        let transmitted = PerPass {
            spring: floor.values.spring.iter().sum::<f64>() * cell_area,
            summer: floor.values.summer.iter().sum::<f64>() * cell_area,
            sky: floor.values.sky.iter().sum::<f64>() * cell_area,
        };
        LightResult {
            n_trees: self.stand.trees.len(),
            offsets: self.offsets,
            absorbed: sums.absorbed,
            entering: sums.entering,
            floor,
            incident,
            transmitted,
        }
    }
}

impl LightModel for C2Fragment {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        self.compute_threads(stand, dirs, cfg, 1)
    }

    /// Direction blocks run on `threads` workers. Block sums are added in block order,
    /// so the result is the same bytes for any thread count.
    fn compute_threads(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig, threads: usize) -> LightResult {
        let prep = Prep::new(stand, cfg);
        let blocks: Vec<&[Direction]> = dirs.chunks(C2_UNIT).collect();
        let sums = ordered_fold(
            blocks.len(),
            threads,
            |b| SCRATCH.with(|sc| prep.block_sums(blocks[b], &mut sc.borrow_mut())),
            |mut a, b| {
                a.add(&b);
                a
            },
        )
        .unwrap_or_else(|| Sums::zeros(prep.n * prep.n, prep.len));
        prep.finish(dirs, sums)
    }
}

/// Sums of one work unit (a block of directions, [`C2_UNIT`] = 1 in production), as
/// `compute_threads` computes them for that unit. Used to run one year's light
/// distributed across callers; fold the results in direction order and pass the total
/// to [`finish_light`].
pub fn unit_sums(stand: &Stand, cfg: &LightConfig, dirs: &[Direction]) -> Sums {
    let prep = Prep::new(stand, cfg);
    SCRATCH.with(|sc| prep.block_sums(dirs, &mut sc.borrow_mut()))
}

/// The light result from summed work units: the same finish step as `compute_threads`.
/// `dirs` are all the year's directions, in the order they were summed.
pub fn finish_light(stand: &Stand, cfg: &LightConfig, dirs: &[Direction], sums: Sums) -> LightResult {
    Prep::new(stand, cfg).finish(dirs, sums)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::Species;
    use crate::state::{CrownCells, Site, Tree};

    /// A one-cell ellipsoid crown (1 shell, 1 slice) with extinction `k` and a
    /// 2.5 m horizontal semi-axis, vertical semi-axis 4 m, centred at (x, y, 8).
    fn one_cell_tree(id: u32, x: f64, y: f64, k: f64, species: Species) -> Tree {
        let mut cells = CrownCells::new(1, 1);
        cells.leaf_area_m2[0] = 10.0;
        cells.k_per_m[0] = k;
        Tree {
            id,
            species,
            x_m: x,
            y_m: y,
            crown_offset_m: [0.0, 0.0],
            height_m: 12.0,
            crown_base_m: 4.0,
            dbh_cm: 15.0,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: 500.0,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![0.0], summer: vec![0.0], sky: vec![0.0] },
            npp_history_g_c: Vec::new(),
        }
    }

    fn stand_with(trees: Vec<Tree>) -> Stand {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees = trees;
        stand
    }

    fn overhead() -> [Direction; 1] {
        [Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Sky }]
    }

    /// Exact absorbed light (mol PAR) of an ellipsoid with uniform extinction `k`
    /// under an overhead sun with unit weight:
    /// `∫∫ (1 − e^{−k·L(ρ)}) dA`, where `L(ρ) = 2 v sqrt(1 − ρ²/a²)`.
    /// Substituting `u = ρ/a` and `s = sqrt(1 − u²)` gives `2π a² (1/2 − (1 − e^{−β}(1 + β))/β²)`
    /// with `β = 2 k v`.
    fn analytic_overhead_absorbed(a: f64, v: f64, k: f64) -> f64 {
        let beta = 2.0 * k * v;
        let inner = 0.5 - (1.0 - (-beta).exp() * (1.0 + beta)) / (beta * beta);
        2.0 * std::f64::consts::PI * a * a * inner
    }

    #[test]
    fn single_crown_matches_analytic_overhead_value() {
        // Centre z = (12 + 4)/2 = 8, vertical semi-axis 4, horizontal 2.5.
        let (a, v, k) = (2.5, 4.0, 0.6);
        let stand = stand_with(vec![one_cell_tree(1, 32.0, 32.0, k, Species::SugarMaple)]);
        // Rays at the floor cell spacing, so this checks the attribution alone.
        let cfg = LightConfig { ray_m: 0.0625, ..LightConfig::with_defaults(0.0625, true) };
        let res = C2Fragment.compute(&stand, &overhead(), &cfg);
        let got: f64 = res.absorbed.sky.iter().sum();
        let want = analytic_overhead_absorbed(a, v, k);
        // The residual is midpoint quadrature across the crown edge: it is 1.7e-2,
        // 5.6e-3, 2.3e-3 and 4.9e-4 at 0.5, 0.25, 0.125 and 0.0625 m, so the
        // fragment attribution itself is exact.
        let rel = (got - want).abs() / want;
        assert!(rel < 1e-3, "got {got}, analytic {want}, rel {rel}");
        assert!(res.energy_residual().sky.abs() < 1e-9);
        assert_eq!(res.check_cells(), Ok(()));
    }

    #[test]
    fn coincident_crowns_share_light_by_k_and_sum_to_doubled_k() {
        // Two identical crowns at one spot share each interval's light in proportion
        // to k, so their total equals one crown with 2k, exactly (same ray grid).
        let k = 0.4;
        let cfg = LightConfig::with_defaults(0.5, true);
        let pair = C2Fragment.compute(
            &stand_with(vec![
                one_cell_tree(1, 20.0, 20.0, k, Species::SugarMaple),
                one_cell_tree(2, 20.0, 20.0, k, Species::SugarMaple),
            ]),
            &overhead(),
            &cfg,
        );
        let double = C2Fragment.compute(
            &stand_with(vec![one_cell_tree(1, 20.0, 20.0, 2.0 * k, Species::SugarMaple)]),
            &overhead(),
            &cfg,
        );
        let a = pair.absorbed.sky[0];
        let b = pair.absorbed.sky[1];
        let total_double: f64 = double.absorbed.sky.iter().sum();
        assert!((a - b).abs() < 1e-12, "equal k gives equal shares: {a} vs {b}");
        assert!((a + b - total_double).abs() < 1e-9, "pair {} vs double {total_double}", a + b);
        assert!(pair.energy_residual().sky.abs() < 1e-9);
    }

    /// Twenty crowns of mixed geometry on the default block, deterministic.
    fn twenty_crown_stand() -> Stand {
        let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((state >> 11) as f64) / ((1u64 << 53) as f64)
        };
        let mut trees = Vec::new();
        for id in 0..20u32 {
            let species = if id % 4 == 3 { Species::EasternHemlock } else { Species::SugarMaple };
            let x = next() * 64.0;
            let y = next() * 64.0;
            let mut t = one_cell_tree(id, x, y, 0.5, species);
            t.height_m = 8.0 + 10.0 * next();
            t.crown_base_m = 0.5 + 3.0 * next();
            t.crown_radius_m = 1.5 + 2.5 * next();
            t.cells = CrownCells::for_species(species);
            for i in 0..t.cells.n_cells() {
                t.cells.leaf_area_m2[i] = 2.0;
                t.cells.k_per_m[i] = 0.3 + 0.4 * next();
            }
            let n = t.cells.n_cells();
            t.lagged_light = PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] };
            trees.push(t);
        }
        stand_with(trees)
    }

    fn scene_dirs() -> Vec<Direction> {
        vec![
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            // Low sun: the shadow wraps past the block edge.
            Direction { dir: [0.9, -0.2, 0.25], weight: 0.5, pass: Pass::Summer },
            Direction { dir: [-0.3, 0.4, 0.87], weight: 0.5, pass: Pass::Summer },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.4, pass: Pass::Sky },
            Direction { dir: [0.5, 0.5, 0.7], weight: 0.6, pass: Pass::Sky },
        ]
    }

    #[test]
    fn twenty_crowns_close_energy_per_pass_and_cells_are_consistent() {
        let stand = twenty_crown_stand();
        let cfg = LightConfig::with_defaults(1.0, true);
        let res = C2Fragment.compute(&stand, &scene_dirs(), &cfg);
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9, "spring residual {}", r.spring);
        assert!(r.summer.abs() < 1e-9, "summer residual {}", r.summer);
        assert!(r.sky.abs() < 1e-9, "sky residual {}", r.sky);
        assert_eq!(res.check_cells(), Ok(()));
        // Crowns absorb something in the scene, so the test is not vacuous.
        assert!(res.absorbed.summer.iter().sum::<f64>() > 0.0);
    }

    #[test]
    fn torus_shift_by_block_side_is_invariant() {
        // A crown moved by one block side is the same crown on the torus.
        let cfg = LightConfig::with_defaults(1.0, true);
        let a = C2Fragment.compute(
            &stand_with(vec![one_cell_tree(1, 1.0, 30.0, 0.5, Species::SugarMaple)]),
            &scene_dirs(),
            &cfg,
        );
        let b = C2Fragment.compute(
            &stand_with(vec![one_cell_tree(1, 65.0, 30.0, 0.5, Species::SugarMaple)]),
            &scene_dirs(),
            &cfg,
        );
        for pass in Pass::ALL {
            let x: f64 = a.absorbed.get(pass).iter().sum();
            let y: f64 = b.absorbed.get(pass).iter().sum();
            assert!((x - y).abs() < 1e-12);
        }
    }

    /// Every value of a result as bit patterns, so comparing the vectors compares bytes.
    fn result_bits(res: &LightResult) -> Vec<u64> {
        let mut out = Vec::new();
        for p in [&res.absorbed, &res.entering, &res.floor.values] {
            for v in [&p.spring, &p.summer, &p.sky] {
                out.extend(v.iter().map(|x| x.to_bits()));
            }
        }
        for v in [&res.transmitted, &res.incident] {
            out.extend([v.spring, v.summer, v.sky].iter().map(|x| x.to_bits()));
        }
        out
    }

    #[test]
    fn c2_bytes_are_identical_for_one_and_eight_threads() {
        let stand = twenty_crown_stand();
        // 40 directions, one work unit each (C2_UNIT), all three passes, sun and sky.
        let dirs: Vec<Direction> = (0..40)
            .map(|i| {
                let az = (i as f64 * 37.0).to_radians();
                let alt = (8.0 + (i % 7) as f64 * 12.0).to_radians();
                let pass = match i % 3 {
                    0 => Pass::Spring,
                    1 => Pass::Summer,
                    _ => Pass::Sky,
                };
                Direction {
                    dir: [alt.cos() * az.cos(), alt.cos() * az.sin(), alt.sin()],
                    weight: 0.1 + (i % 5) as f64 * 0.05,
                    pass,
                }
            })
            .collect();
        let cfg = LightConfig::with_defaults(1.0, true);
        let one = C2Fragment.compute_threads(&stand, &dirs, &cfg, 1);
        let eight = C2Fragment.compute_threads(&stand, &dirs, &cfg, 8);
        assert_eq!(result_bits(&one), result_bits(&eight), "C2 bytes differ between 1 and 8 threads");
        assert_eq!(result_bits(&one), result_bits(&C2Fragment.compute(&stand, &dirs, &cfg)), "threaded and serial C2 differ");
        assert!(one.energy_residual().summer.abs() < 1e-9);
    }

    /// The 40-direction scene of the test above, shared with the distributed path.
    fn scene_40() -> Vec<Direction> {
        (0..40)
            .map(|i| {
                let az = (i as f64 * 37.0).to_radians();
                let alt = (8.0 + (i % 7) as f64 * 12.0).to_radians();
                let pass = match i % 3 {
                    0 => Pass::Spring,
                    1 => Pass::Summer,
                    _ => Pass::Sky,
                };
                Direction {
                    dir: [alt.cos() * az.cos(), alt.cos() * az.sin(), alt.sin()],
                    weight: 0.1 + (i % 5) as f64 * 0.05,
                    pass,
                }
            })
            .collect()
    }

    #[test]
    fn flat_len_matches_to_flat_and_round_trips() {
        let stand = twenty_crown_stand();
        let cfg = LightConfig::with_defaults(1.0, true);
        let dirs = scene_40();
        let n = FloorGrid::new(stand.site.block_side_m, cfg.floor_cell_m).n;
        let n_floor = n * n;
        let n_cells = *cell_offsets(&stand.trees).last().unwrap();
        let sums = unit_sums(&stand, &cfg, &dirs[..3]);
        let flat = sums.to_flat();
        assert_eq!(flat.len(), Sums::flat_len(n_floor, n_cells));
        assert_eq!(Sums::flat_len(n_floor, n_cells), 3 * n_floor + 6 * n_cells);
        let back = Sums::from_flat(n_floor, n_cells, &flat);
        assert_eq!(back.to_flat(), flat);
        let bits = |s: &Sums| s.to_flat().iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
        assert_eq!(bits(&back), bits(&sums));
    }

    #[test]
    #[should_panic(expected = "flat sums")]
    fn from_flat_rejects_wrong_length() {
        let _ = Sums::from_flat(4, 2, &[0.0; 5]);
    }

    #[test]
    fn distributed_units_match_compute_threads_bits() {
        let stand = twenty_crown_stand();
        let dirs = scene_40();
        let cfg = LightConfig::with_defaults(1.0, true);
        let n = FloorGrid::new(stand.site.block_side_m, cfg.floor_cell_m).n;
        let n_floor = n * n;
        let n_cells = *cell_offsets(&stand.trees).last().unwrap();

        // Fold one direction at a time, in order, through the flat form.
        let mut total: Option<Sums> = None;
        for d in &dirs {
            let unit = unit_sums(&stand, &cfg, std::slice::from_ref(d));
            let unit = Sums::from_flat(n_floor, n_cells, &unit.to_flat());
            total = Some(match total {
                None => unit,
                Some(mut acc) => {
                    acc.add(&unit);
                    acc
                }
            });
        }
        let distributed = finish_light(&stand, &cfg, &dirs, total.expect("directions"));

        let one = C2Fragment.compute_threads(&stand, &dirs, &cfg, 1);
        let eight = C2Fragment.compute_threads(&stand, &dirs, &cfg, 8);
        assert_eq!(result_bits(&distributed), result_bits(&one), "distributed C2 differs from 1 thread");
        assert_eq!(result_bits(&distributed), result_bits(&eight), "distributed C2 differs from 8 threads");
    }

    #[test]
    fn wrapped_shadow_is_counted_across_the_edge() {
        // Crown at x = 1 m. Sun from the east at altitude about 18°: the rays from
        // floor cells near x = 40 pass through the crown's image at x = 65, which
        // lies past the block edge. Only the torus sees that shadow.
        let dirs = [Direction { dir: [0.9, 0.0, 0.3], weight: 1.0, pass: Pass::Summer }];
        let tree = || vec![one_cell_tree(1, 1.0, 32.0, 0.8, Species::SugarMaple)];
        let torus = C2Fragment.compute(
            &stand_with(tree()),
            &dirs,
            &LightConfig::with_defaults(1.0, true),
        );
        let open = C2Fragment.compute(
            &stand_with(tree()),
            &dirs,
            &LightConfig::with_defaults(1.0, false),
        );
        let n = torus.floor.n;
        let shaded = 32 * n + 40;
        assert!(open.floor.values.summer[shaded] == 1.0, "no shadow without the torus");
        assert!(torus.floor.values.summer[shaded] < 1.0 - 1e-6, "torus shadow missing");
        assert!(torus.energy_residual().summer.abs() < 1e-9);
    }

    /// A tree with `for_species` cells, uniform extinction `k` and unit leaf area per cell.
    fn full_tree(id: u32, x: f64, y: f64, k: f64, species: Species) -> Tree {
        let mut t = one_cell_tree(id, x, y, k, species);
        t.cells = CrownCells::for_species(species);
        let n = t.cells.n_cells();
        t.cells.leaf_area_m2 = vec![1.0; n];
        t.cells.k_per_m = vec![k; n];
        t.lagged_light = PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] };
        t
    }

    fn spring_dirs() -> [Direction; 3] {
        [
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.9, -0.2, 0.25], weight: 0.5, pass: Pass::Spring },
        ]
    }

    #[test]
    fn deciduous_only_spring_floor_equals_incident() {
        // Leaf-off: deciduous crowns are transparent in spring (WAVE3 W2), so the
        // floor receives every spring ray and no cell absorbs anything.
        let stand = stand_with(vec![
            full_tree(1, 20.0, 20.0, 0.8, Species::SugarMaple),
            full_tree(2, 40.0, 30.0, 0.8, Species::RedOak),
            full_tree(3, 30.0, 50.0, 0.8, Species::YellowBirch),
        ]);
        let dirs = spring_dirs();
        let cfg = LightConfig::with_defaults(1.0, true);
        let res = C2Fragment.compute(&stand, &dirs, &cfg);
        let incident = res.incident.spring;
        assert!((incident - 1.0).abs() < 1e-12);
        for (i, &v) in res.floor.values.spring.iter().enumerate() {
            assert!((v - incident).abs() < 1e-12, "floor cell {i}: {v} vs incident {incident}");
        }
        assert!(res.absorbed.spring.iter().all(|&a| a == 0.0), "deciduous crowns absorb in spring");
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9, "spring residual {}", r.spring);
        assert_eq!(res.check_cells(), Ok(()));
    }

    #[test]
    fn spring_conifer_still_shades_and_summer_deciduous_still_shades() {
        // Only deciduous crowns are transparent in spring. A hemlock keeps its
        // extinction, and every crown shades in the leaf-on passes.
        let hemlock = stand_with(vec![full_tree(1, 32.0, 32.0, 0.8, Species::EasternHemlock)]);
        let maple = stand_with(vec![full_tree(1, 32.0, 32.0, 0.8, Species::SugarMaple)]);
        let cfg = LightConfig::with_defaults(1.0, true);
        let h = C2Fragment.compute(&hemlock, &spring_dirs(), &cfg);
        let m = C2Fragment.compute(&maple, &spring_dirs(), &cfg);
        assert!(h.absorbed.spring.iter().sum::<f64>() > 0.0, "hemlock must shade in spring");
        assert!(m.absorbed.spring.iter().sum::<f64>() == 0.0);
        assert!(h.energy_residual().spring.abs() < 1e-9);
        let summer = [Direction { dir: [0.9, -0.2, 0.25], weight: 1.0, pass: Pass::Summer }];
        let s = C2Fragment.compute(&maple, &summer, &cfg);
        assert!(s.absorbed.summer.iter().sum::<f64>() > 0.0, "deciduous crown must shade in summer");
        assert!(s.energy_residual().summer.abs() < 1e-9);
    }

    #[test]
    fn ray_spacing_is_separate_from_floor_cell() {
        // The floor grid keeps its 1 m cell whatever the ray spacing. The identity
        // closes for both ray spacings, and the two answers agree closely.
        let stand = twenty_crown_stand();
        let dirs = scene_dirs();
        let coarse = C2Fragment.compute(&stand, &dirs, &LightConfig { ray_m: 0.5, ..LightConfig::with_defaults(1.0, true) });
        let fine = C2Fragment.compute(&stand, &dirs, &LightConfig::with_defaults(1.0, true));
        assert_eq!(coarse.floor.n, 64);
        assert_eq!(fine.floor.n, 64);
        assert_eq!(coarse.floor.cell_m, 1.0);
        for res in [&coarse, &fine] {
            let r = res.energy_residual();
            assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
        }
        let a: f64 = coarse.absorbed.summer.iter().sum();
        let b: f64 = fine.absorbed.summer.iter().sum();
        assert!((a - b).abs() / b < 0.05, "coarse {a} vs fine {b}");
    }

    #[test]
    #[should_panic(expected = "integer multiple of ray spacing")]
    fn floor_cell_must_be_a_multiple_of_ray_spacing() {
        let stand = stand_with(vec![one_cell_tree(1, 32.0, 32.0, 0.5, Species::SugarMaple)]);
        let cfg = LightConfig { ray_m: 0.3, ..LightConfig::with_defaults(1.0, true) };
        let _ = C2Fragment.compute(&stand, &overhead(), &cfg);
    }

    #[test]
    fn empty_stand_passes_all_light_to_the_floor() {
        let stand = Stand::empty(Site::default_ne(), 2000);
        let cfg = LightConfig::with_defaults(1.0, true);
        let res = C2Fragment.compute(&stand, &scene_dirs(), &cfg);
        assert!(res.absorbed.summer.is_empty());
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
    }
}
