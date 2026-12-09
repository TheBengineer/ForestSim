//! R0: the reference ray tracer (T12), f64, implementing [`LightModel`].
//!
//! Method, per direction `d` (unit, from the ground toward the sun) and pass:
//! - Rays are launched from a grid of spacing `cfg.ray_m` (registry `light_ray_m`,
//!   default 0.25 m) at `(x, y, 0)` along `d`. The ray grid is independent of the
//!   floor grid (`cfg.floor_cell_m`). Each ray carries the direction's flux over its
//!   own footprint, `weight × ray_m²`, so the rays together carry `weight × block_area`.
//!   A ray's reaching flux is added to the floor cell that contains its origin.
//!   Both the block side and the floor cell must be whole multiples of `ray_m`.
//! - Spring (leaf-off) pass: crowns of non-conifers are transparent, so their
//!   extinction is set to 0 for that pass. Conifers keep their `k`.
//! - Crowns are found with a [`Bvh`] over the base block. On a torus the ray's
//!   horizontal path visits a set of tiles; for each tile `(M, N)` the crowns of
//!   the images at `(M + j, N + k)·L`, `j, k ∈ {−1, 0, 1}`, are the only ones that
//!   can be hit (crown radii are below the block side). Each image is queried with
//!   the ray translated by minus its shift, so the crowns are never copied. A crown
//!   image hit by a ray gives exact cell segments through [`ellipsoid_segments`] or
//!   [`cone_segments`].
//! - Overlap: all segments of one ray are split at every segment boundary (an event).
//!   The sweep starts on the sun side (largest `t`) and runs toward the ground.
//!   In each elementary interval with active set `S` the flux `F` is attenuated by
//!   `exp(−Σ k·ℓ)`, and the energy taken, `F − F_out`, is shared among the active
//!   segments in proportion to their extinction `k` (k-share mixing, branch R2
//!   default). With one active segment this is the plain `F(1 − e^(−kℓ))`.
//! - Floor: the flux that reaches the ground, divided by the cell area, is the floor
//!   value of that cell.
//!
//! Units. `absorbed` and `entering` are absolute mol PAR per pass (per tree cell), the
//! same units as `transmitted`. The energy identity `Σ absorbed + transmitted =
//! incident × area` holds with `area` in m² and `incident` in mol PAR per m² of ground.
//! `entering[cell]` is the flux at the start of each of the cell's segments, summed
//! over segments, so `absorbed ≤ entering` in each cell.
//!
//! Identity. Every ray's flux is either absorbed in a crown or reaches the ground, so
//! the energy identity closes per pass to rounding, whatever the overlap pattern.

use super::bvh::{Aabb, Bvh};
use super::{cell_offsets, incident_per_pass, Direction, FloorGrid, LightConfig, LightModel, LightResult, Pass, PerPass};
use crate::geom::{cone_segments, crown_geometry, ellipsoid_segments, Cone, Crown, Ellipsoid, Ray};
use crate::state::Stand;

/// The reference tracer. Stateless; choose it by config as any other [`LightModel`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct R0;

/// One crown of the base block, with its geometry at the wrapped centre.
struct CrownRec {
    crown: Crown,
    n_shell: u8,
    n_slice: u8,
    /// Extinction per cell, m⁻¹. Index `shell * n_slice + slice`.
    k_per_m: Vec<f64>,
    /// Index of this tree's first cell in the flat per-cell arrays.
    first_cell: usize,
    /// Conifers keep their extinction in the leaf-off (spring) pass; others do not.
    conifer: bool,
}

/// One crown segment on a ray. `cell` is the flat index over all trees.
#[derive(Clone, Copy, Debug)]
struct Entry {
    t0: f64,
    t1: f64,
    k: f64,
    cell: usize,
}

/// The crowns of the base block, indexed by a BVH, plus the block's periodicity.
struct Scene {
    crowns: Vec<CrownRec>,
    boxes: Vec<Aabb>,
    bvh: Bvh,
    /// Block side, m (the torus period).
    side_m: f64,
    torus: bool,
    /// Highest crown top, m (0 with no crowns).
    top_m: f64,
}

impl Scene {
    fn build(stand: &Stand, torus: bool) -> Self {
        let side = stand.site.block_side_m;
        let offsets = cell_offsets(&stand.trees);
        let mut crowns = Vec::new();
        let mut boxes = Vec::new();
        let mut top_m = 0.0_f64;
        for (t, tree) in stand.trees.iter().enumerate() {
            let crown = match crown_geometry(tree) {
                Some(c) => c,
                None => continue,
            };
            let n_shell = tree.cells.n_shell;
            let n_slice = tree.cells.n_slice;
            assert_eq!(
                tree.cells.k_per_m.len(),
                tree.cells.n_cells(),
                "tree {} has a k vector of the wrong length",
                tree.id
            );
            let crown = if torus {
                let (cx, cy) = tree.crown_centre_m();
                assert!(
                    crown_horizontal_radius(&crown) < side,
                    "tree {} crown is wider than the block side",
                    tree.id
                );
                shift_crown(crown, cx.rem_euclid(side) - cx, cy.rem_euclid(side) - cy)
            } else {
                crown
            };
            boxes.push(crown_bounds(&crown));
            top_m = top_m.max(crown_top(&crown));
            crowns.push(CrownRec {
                crown,
                n_shell,
                n_slice,
                k_per_m: tree.cells.k_per_m.clone(),
                first_cell: offsets[t],
                conifer: tree.species.is_conifer(),
            });
        }
        let bvh = Bvh::build(&boxes);
        Scene {
            crowns,
            boxes,
            bvh,
            side_m: side,
            torus,
            top_m,
        }
    }

    /// Append the crown segments that the ray `o + t·d`, `0 ≤ t ≤ t_max`, crosses.
    /// With `leaf_off` (spring pass) non-conifer segments get extinction 0, so they
    /// pass light and absorb none. `hits` and `shifts` are scratch buffers.
    fn collect(
        &self,
        o: [f64; 3],
        d: [f64; 3],
        t_max: f64,
        leaf_off: bool,
        entries: &mut Vec<Entry>,
        hits: &mut Vec<usize>,
        shifts: &mut Vec<(i64, i64)>,
    ) {
        shifts.clear();
        if self.torus {
            self.tile_shifts(o, d, t_max, shifts);
        } else {
            shifts.push((0, 0));
        }
        for &(a, b) in shifts.iter() {
            // The crown image at shift (a, b)·L is hit by the ray where the ray,
            // translated by −(a, b)·L, hits the base crown.
            let origin = [
                o[0] - a as f64 * self.side_m,
                o[1] - b as f64 * self.side_m,
                o[2],
            ];
            hits.clear();
            self.bvh.query_segment(&self.boxes, origin, d, t_max, hits);
            if hits.is_empty() {
                continue;
            }
            let ray = Ray { o: origin, d };
            for &i in hits.iter() {
                let rec = &self.crowns[i];
                let segs = match &rec.crown {
                    Crown::Ellipsoid(e) => ellipsoid_segments(e, &ray, rec.n_shell, rec.n_slice),
                    Crown::Cone(c) => cone_segments(c, &ray, rec.n_slice),
                };
                for s in segs {
                    let t0 = s.t0.max(0.0);
                    if s.t1 > t0 {
                        let local = s.cell(rec.n_slice);
                        let k = if leaf_off && !rec.conifer { 0.0 } else { rec.k_per_m[local] };
                        entries.push(Entry {
                            t0,
                            t1: s.t1,
                            k,
                            cell: rec.first_cell + local,
                        });
                    }
                }
            }
        }
    }

    /// Shifts `(a, b)` whose crown images can meet the ray. The ray is cut at the
    /// tile boundaries; each piece has one tile `(M, N)`, and a crown image at
    /// `(a, b)·L` can meet a point of that tile only when `a ∈ {M−1, M, M+1}`
    /// (and likewise for `b`), since the base centres lie in `[0, L)` and the
    /// radii are below `L`. The result is sorted and has no duplicates.
    fn tile_shifts(&self, o: [f64; 3], d: [f64; 3], t_max: f64, out: &mut Vec<(i64, i64)>) {
        let l = self.side_m;
        let mut ts = vec![0.0, t_max];
        for axis in 0..2 {
            if d[axis].abs() < 1e-300 {
                continue;
            }
            let p0 = o[axis];
            let p1 = p0 + t_max * d[axis];
            let lo = p0.min(p1);
            let hi = p0.max(p1);
            for k in (lo / l).floor() as i64..=(hi / l).floor() as i64 + 1 {
                let t = (k as f64 * l - p0) / d[axis];
                if t > 0.0 && t < t_max {
                    ts.push(t);
                }
            }
        }
        ts.sort_by(f64::total_cmp);
        let mut tiles = Vec::new();
        for w in ts.windows(2) {
            if w[1] > w[0] {
                let tm = 0.5 * (w[0] + w[1]);
                let x = o[0] + tm * d[0];
                let y = o[1] + tm * d[1];
                tiles.push(((x / l).floor() as i64, (y / l).floor() as i64));
            }
        }
        for (m, n) in tiles {
            for j in -1..=1 {
                for k in -1..=1 {
                    out.push((m + j, n + k));
                }
            }
        }
        out.sort_unstable();
        out.dedup();
    }
}

/// Mix the segments of one ray and return the flux that reaches the ground.
///
/// The ray runs from the ground (t = 0) toward the sun, so light enters each crown at
/// its sun-side end `t1`, and the sweep runs from the largest `t` down to the ground.
/// `entries` is sorted by `t1` (descending) in place. Each elementary interval between
/// event parameters has an active set; the energy taken there is shared by extinction
/// (`k / Σk`). `absorbed` and `entering` are indexed by the segment's cell. A segment's
/// entering flux is credited when the sweep reaches its `t1`.
fn mix_ray(entries: &mut [Entry], flux0: f64, absorbed: &mut [f64], entering: &mut [f64]) -> f64 {
    if entries.is_empty() {
        return flux0;
    }
    entries.sort_by(|a, b| b.t1.total_cmp(&a.t1));
    let mut events: Vec<f64> = entries.iter().flat_map(|e| [e.t0, e.t1]).collect();
    events.sort_by(f64::total_cmp);
    events.dedup();

    let mut flux = flux0;
    let mut next = 0;
    // Sun side first: elementary intervals from the largest t downward.
    for w in events.windows(2).rev() {
        let (ta, tb) = (w[0], w[1]);
        // Segments whose sun-side end is reached see the flux that arrives there.
        while next < entries.len() && entries[next].t1 >= tb {
            entering[entries[next].cell] += flux;
            next += 1;
        }
        let mut sum_k = 0.0;
        for e in entries.iter() {
            if e.t0 <= ta && e.t1 >= tb {
                sum_k += e.k;
            }
        }
        let tau = sum_k * (tb - ta);
        if tau > 0.0 {
            let after = flux * (-tau).exp();
            let taken = flux - after;
            for e in entries.iter() {
                if e.t0 <= ta && e.t1 >= tb && e.k > 0.0 {
                    absorbed[e.cell] += taken * e.k / sum_k;
                }
            }
            flux = after;
        }
    }
    flux
}

/// Horizontal radius of a crown's widest point, m.
fn crown_horizontal_radius(c: &Crown) -> f64 {
    match c {
        Crown::Ellipsoid(e) => e.horiz_m,
        Crown::Cone(k) => k.base_r_m,
    }
}

/// Highest point of a crown, m.
fn crown_top(c: &Crown) -> f64 {
    match c {
        Crown::Ellipsoid(e) => e.centre[2] + e.vert_m,
        Crown::Cone(k) => k.apex[2],
    }
}

/// Axis-aligned bounds of a crown, m.
fn crown_bounds(c: &Crown) -> Aabb {
    match c {
        Crown::Ellipsoid(e) => {
            let [x, y, z] = e.centre;
            Aabb::new(
                [x - e.horiz_m, y - e.horiz_m, z - e.vert_m],
                [x + e.horiz_m, y + e.horiz_m, z + e.vert_m],
            )
        }
        Crown::Cone(k) => Aabb::new(
            [k.apex[0] - k.base_r_m, k.apex[1] - k.base_r_m, k.base_z_m],
            [k.apex[0] + k.base_r_m, k.apex[1] + k.base_r_m, k.apex[2]],
        ),
    }
}

/// The crown moved horizontally by `(dx, dy)` m.
fn shift_crown(c: Crown, dx: f64, dy: f64) -> Crown {
    match c {
        Crown::Ellipsoid(e) => Crown::Ellipsoid(Ellipsoid {
            centre: [e.centre[0] + dx, e.centre[1] + dy, e.centre[2]],
            ..e
        }),
        Crown::Cone(k) => Crown::Cone(Cone {
            apex: [k.apex[0] + dx, k.apex[1] + dy, k.apex[2]],
            ..k
        }),
    }
}

/// Unit vector of `v`. Panics on a zero or non-finite vector.
fn unit(v: [f64; 3]) -> [f64; 3] {
    let n = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    assert!(n.is_finite() && n > 0.0, "direction must be finite and non-zero");
    [v[0] / n, v[1] / n, v[2] / n]
}

/// Mutable access to one pass of a [`PerPass`].
fn pass_mut<T>(p: &mut PerPass<T>, pass: Pass) -> &mut T {
    match pass {
        Pass::Spring => &mut p.spring,
        Pass::Summer => &mut p.summer,
        Pass::Sky => &mut p.sky,
    }
}

/// Number of whole `unit`s in `total`. Panics unless `total` is a whole multiple of
/// `unit` (tolerance 1e-9 units).
fn whole_multiple(total: f64, unit_m: f64, what: &str) -> usize {
    assert!(total > 0.0 && unit_m > 0.0, "{what}: sizes must be > 0");
    let ratio = total / unit_m;
    assert!(
        (ratio - ratio.round()).abs() < 1e-9 && ratio.round() >= 1.0,
        "{what}: {total} m must be a whole multiple of {unit_m} m"
    );
    ratio.round() as usize
}

impl LightModel for R0 {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        let incident = incident_per_pass(dirs);
        let side = stand.site.block_side_m;
        let mut floor = FloorGrid::new(side, cfg.floor_cell_m);
        let n = floor.n;
        let cell = floor.cell_m;
        let cell_area = cell * cell;

        // Ray grid, independent of the floor grid. Each ray carries `ray_m²` of ground
        // footprint, and its reaching flux goes to the floor cell that holds its origin.
        let ray = cfg.ray_m;
        let n_ray = whole_multiple(side, ray, "block side against ray spacing");
        whole_multiple(cell, ray, "floor cell against ray spacing");
        let ray_area = ray * ray;
        // Floor cell index along one axis, for each ray column or row.
        let floor_of_ray: Vec<usize> = (0..n_ray)
            .map(|i| (((i as f64 + 0.5) * ray / cell).floor() as usize).min(n - 1))
            .collect();

        let offsets = cell_offsets(&stand.trees);
        let len = *offsets.last().unwrap_or(&0);
        let scene = Scene::build(stand, cfg.torus);

        let mut absorbed = PerPass {
            spring: vec![0.0; len],
            summer: vec![0.0; len],
            sky: vec![0.0; len],
        };
        let mut entering = absorbed.clone();

        let mut entries = Vec::new();
        let mut hits = Vec::new();
        let mut shifts = Vec::new();
        for dir in dirs {
            if dir.weight == 0.0 {
                continue;
            }
            let d = unit(dir.dir);
            let flux0 = dir.weight * ray_area;
            // Crowns are below `top_m`, so a ray needs only that path length.
            let t_max = if scene.crowns.is_empty() || d[2] <= 1e-12 {
                0.0
            } else {
                scene.top_m / d[2]
            };
            // Spring is leaf-off: non-conifer crowns are transparent (SPEC §2.1).
            let leaf_off = dir.pass == Pass::Spring;
            let values = pass_mut(&mut floor.values, dir.pass);
            let abs_pass = pass_mut(&mut absorbed, dir.pass);
            let ent_pass = pass_mut(&mut entering, dir.pass);
            for (iy, &fy) in floor_of_ray.iter().enumerate() {
                for (ix, &fx) in floor_of_ray.iter().enumerate() {
                    let o = [(ix as f64 + 0.5) * ray, (iy as f64 + 0.5) * ray, 0.0];
                    entries.clear();
                    if t_max > 0.0 {
                        scene.collect(o, d, t_max, leaf_off, &mut entries, &mut hits, &mut shifts);
                    }
                    let reach = mix_ray(&mut entries, flux0, abs_pass, ent_pass);
                    values[fy * n + fx] += reach / cell_area;
                }
            }
        }

        let transmitted = PerPass {
            spring: floor.values.spring.iter().sum::<f64>() * cell_area,
            summer: floor.values.summer.iter().sum::<f64>() * cell_area,
            sky: floor.values.sky.iter().sum::<f64>() * cell_area,
        };
        LightResult {
            n_trees: stand.trees.len(),
            offsets,
            absorbed,
            entering,
            floor,
            incident,
            transmitted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::RAY_M_DEFAULT;
    use crate::species::Species;
    use crate::state::{CrownCells, Site, Tree};

    /// A tree with uniform extinction `k` on every cell.
    fn tree(id: u32, species: Species, x: f64, y: f64, base: f64, top: f64, radius: f64, k: f64) -> Tree {
        let mut cells = CrownCells::for_species(species);
        let n = cells.n_cells();
        cells.leaf_area_m2 = vec![1.0; n];
        cells.k_per_m = vec![k; n];
        Tree {
            id,
            species,
            x_m: x,
            y_m: y,
            crown_offset_m: [0.0, 0.0],
            height_m: top,
            crown_base_m: base,
            dbh_cm: 15.0,
            crown_radius_m: radius,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: 500.0,
            born_year: 1990,
            lagged_light: PerPass {
                spring: vec![0.0; n],
                summer: vec![0.0; n],
                sky: vec![0.0; n],
            },
            npp_history_g_c: Vec::new(),
        }
    }

    fn stand_with(side_m: f64, trees: Vec<Tree>) -> Stand {
        let mut site = Site::default_ne();
        site.block_side_m = side_m;
        let mut stand = Stand::empty(site, 2000);
        stand.trees = trees;
        stand
    }

    /// Registry ray spacing (0.25 m), or the floor cell when that is finer, so the ray
    /// grid divides the floor cell in every test.
    fn cfg(cell_m: f64, torus: bool) -> LightConfig {
        let ray = if cell_m >= RAY_M_DEFAULT { RAY_M_DEFAULT } else { cell_m };
        LightConfig { ray_m: ray, ..LightConfig::with_defaults(cell_m, torus) }
    }

    fn cfg_ray(cell_m: f64, ray_m: f64) -> LightConfig {
        LightConfig { ray_m, ..LightConfig::with_defaults(cell_m, true) }
    }

    fn overhead(weight: f64, pass: Pass) -> Vec<Direction> {
        vec![Direction { dir: [0.0, 0.0, 1.0], weight, pass }]
    }

    /// Direction from altitude and azimuth (radians, azimuth from east).
    fn sun(alt_deg: f64, az_deg: f64) -> [f64; 3] {
        let a = alt_deg.to_radians();
        let z = az_deg.to_radians();
        [a.cos() * z.cos(), a.cos() * z.sin(), a.sin()]
    }

    /// Absorbed sum of one tree (its cells) for one pass.
    fn tree_absorbed(res: &LightResult, t: usize, pass: Pass) -> f64 {
        res.absorbed.get(pass)[res.offsets[t]..res.offsets[t + 1]].iter().sum()
    }

    #[test]
    fn empty_stand_passes_all_incident_light_to_the_floor() {
        let stand = stand_with(16.0, Vec::new());
        let dirs = [
            Direction { dir: sun(30.0, 10.0), weight: 0.4, pass: Pass::Spring },
            Direction { dir: sun(60.0, 200.0), weight: 1.1, pass: Pass::Summer },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.25, pass: Pass::Sky },
        ];
        let res = R0.compute(&stand, &dirs, &cfg(0.5, true));
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
        for v in res.floor.values.spring.iter() {
            assert!((v - 0.4).abs() < 1e-12);
        }
        assert_eq!(res.check_cells(), Ok(()));
    }

    #[test]
    fn isolated_crown_matches_analytic_overhead_absorption() {
        // Ellipsoid: horizontal semi-axis h = 2.5 m, vertical v = 3 m, uniform k = 0.5 /m.
        // Overhead beam of unit flux per m²: absorbed = ∫∫ (1 − e^(−k·2v·√(1 − ρ²/h²))) dA
        //   = π h² [1 − 2(1 − e^(−a)(1 + a))/a²], a = 2kv.
        let (h, v, k) = (2.5_f64, 3.0_f64, 0.5_f64);
        let a = 2.0 * k * v;
        let analytic = std::f64::consts::PI * h * h * (1.0 - 2.0 * (1.0 - (-a).exp() * (1.0 + a)) / (a * a));

        let stand = stand_with(32.0, vec![tree(1, Species::SugarMaple, 16.0, 16.0, 4.0, 10.0, h, k)]);
        let res = R0.compute(&stand, &overhead(1.0, Pass::Sky), &cfg(0.125, true));
        let absorbed: f64 = res.absorbed.sky.iter().sum();
        let rel = (absorbed - analytic).abs() / analytic;
        // Midpoint quadrature over the floor grid: 1.7e-3 measured at 0.125 m cells.
        assert!(rel < 5e-3, "absorbed {absorbed} vs analytic {analytic} (relative error {rel})");
        assert!(res.energy_residual().sky.abs() < 1e-9);
        assert_eq!(res.check_cells(), Ok(()));
        // The crown's cell volumes sum to its volume (geometry check).
        let vol: f64 = crown_geometry(&stand.trees[0]).unwrap().cell_volumes(3, 4).iter().sum();
        assert!((vol - 4.0 / 3.0 * std::f64::consts::PI * h * h * v).abs() < 1e-9);
    }

    #[test]
    fn two_overlapping_spheres_split_symmetrically_fifty_fifty() {
        // Two identical spheres (r = 2 m) 3 m apart, mirror images about x = 16.
        // The overhead beam and the cell grid are symmetric, so the k-share mixing
        // gives each sphere half of the overlap energy exactly.
        let stand = stand_with(
            32.0,
            vec![
                tree(1, Species::SugarMaple, 14.5, 16.0, 6.0, 10.0, 2.0, 0.5),
                tree(2, Species::SugarMaple, 17.5, 16.0, 6.0, 10.0, 2.0, 0.5),
            ],
        );
        let res = R0.compute(&stand, &overhead(1.0, Pass::Sky), &cfg(0.25, true));
        let a = tree_absorbed(&res, 0, Pass::Sky);
        let b = tree_absorbed(&res, 1, Pass::Sky);
        assert!(a > 0.0 && b > 0.0);
        assert!((a / (a + b) - 0.5).abs() < 1e-6, "split {a} vs {b}");
        assert!(res.energy_residual().sky.abs() < 1e-9);
    }

    #[test]
    fn stacked_crowns_sun_side_first() {
        // Two identical ellipsoids, horizontal radius 3 m, one shell and one slice each
        // (so one cell per crown), k = 0.5 /m: tree 0 at z 0–4 m (lower), tree 1 at
        // z 2–6 m (upper). Zenith sun, 60 m block, overhead beam of weight 1.
        // Expected shares are absorbed / (incident × block area), as in the C2 engine
        // (tools/tuning/approx/report.md, section 2).
        const C2_LOWER: f64 = 1.644345e-3;
        const C2_UPPER: f64 = 5.310113e-3;
        // The C2 values are printed to 7 significant figures, so their own rounding is up
        // to 3e-7 relative. Compare at 1e-6: above that rounding, far below any engine gap.
        const TOL_PRINTED: f64 = 1e-6;
        let side = 60.0;
        let single = |id: u32, base: f64, top: f64| {
            let mut t = tree(id, Species::SugarMaple, 30.0, 30.0, base, top, 3.0, 0.5);
            t.cells = CrownCells { n_shell: 1, n_slice: 1, leaf_area_m2: vec![1.0], k_per_m: vec![0.5] };
            t.lagged_light = PerPass { spring: vec![0.0], summer: vec![0.0], sky: vec![0.0] };
            t
        };
        let stand = stand_with(side, vec![single(1, 0.0, 4.0), single(2, 2.0, 6.0)]);
        let res = R0.compute(&stand, &overhead(1.0, Pass::Summer), &cfg(1.0, true));

        let block_area = side * side;
        let lower = tree_absorbed(&res, 0, Pass::Summer) / block_area;
        let upper = tree_absorbed(&res, 1, Pass::Summer) / block_area;
        assert!(upper > lower, "upper {upper} must exceed lower {lower}");
        assert!((lower - C2_LOWER).abs() / C2_LOWER < TOL_PRINTED, "lower {lower:e} vs C2 {C2_LOWER:e}");
        assert!((upper - C2_UPPER).abs() / C2_UPPER < TOL_PRINTED, "upper {upper:e} vs C2 {C2_UPPER:e}");

        // The upper crown is the first thing the beam meets: every ray that enters it
        // carries the full beam there. Count the rays through the upper crown's
        // footprint (horizontal radius 3 m) on the ray grid, `ray_m` = 0.25 m.
        let ray = RAY_M_DEFAULT;
        let n = (side / ray).round() as usize;
        let mut hits = 0usize;
        for iy in 0..n {
            for ix in 0..n {
                let x = (ix as f64 + 0.5) * ray - 30.0;
                let y = (iy as f64 + 0.5) * ray - 30.0;
                if x * x + y * y < 9.0 {
                    hits += 1;
                }
            }
        }
        let beam_on_upper = hits as f64 * ray * ray;
        let entering_upper: f64 = res.entering.get(Pass::Summer)[res.offsets[1]..res.offsets[2]].iter().sum();
        assert!(
            (entering_upper - beam_on_upper).abs() / beam_on_upper < 1e-9,
            "upper entering {entering_upper} vs full beam {beam_on_upper}"
        );
        assert!(res.energy_residual().summer.abs() < 1e-9);
        assert_eq!(res.check_cells(), Ok(()));
    }

    #[test]
    fn coincident_crowns_act_as_one_crown_with_summed_extinction() {
        // Two identical crowns at one place, k = 0.25 each, must absorb exactly what
        // one crown with k = 0.5 does, because the mixing sums the extinction.
        let dirs = [Direction { dir: sun(35.0, 120.0), weight: 1.0, pass: Pass::Summer }];
        let double = stand_with(
            16.0,
            vec![
                tree(1, Species::SugarMaple, 8.0, 8.0, 3.0, 9.0, 2.5, 0.25),
                tree(2, Species::SugarMaple, 8.0, 8.0, 3.0, 9.0, 2.5, 0.25),
            ],
        );
        let single = stand_with(16.0, vec![tree(1, Species::SugarMaple, 8.0, 8.0, 3.0, 9.0, 2.5, 0.5)]);
        let c = cfg(0.25, true);
        let rd = R0.compute(&double, &dirs, &c);
        let rs = R0.compute(&single, &dirs, &c);
        let total_d: f64 = rd.absorbed.summer.iter().sum();
        let total_s: f64 = rs.absorbed.summer.iter().sum();
        assert!(total_s > 0.0);
        assert!((total_d - total_s).abs() < 1e-9 * total_s, "{total_d} vs {total_s}");
        assert!(rd.energy_residual().summer.abs() < 1e-9);
    }

    /// A mixed stand whose crowns straddle the block edges, one cone and overlaps.
    fn mixed_stand(side: f64) -> Stand {
        stand_with(
            side,
            vec![
                tree(1, Species::SugarMaple, 0.6, 3.0, 3.0, 12.0, 2.5, 0.4),
                tree(2, Species::EasternHemlock, 9.0, 8.0, 2.0, 14.0, 2.5, 0.5),
                tree(3, Species::SugarMaple, 15.2, 14.8, 4.0, 10.0, 3.0, 0.35),
                tree(4, Species::SugarMaple, 8.0, 8.5, 6.0, 9.0, 1.5, 0.6),
                tree(5, Species::EasternHemlock, 3.5, 12.0, 1.0, 11.0, 2.0, 0.45),
            ],
        )
    }

    fn mixed_dirs() -> Vec<Direction> {
        let passes = [Pass::Spring, Pass::Summer, Pass::Sky];
        let mut out = Vec::new();
        let mut i = 0;
        for &alt in &[12.0, 25.0, 45.0, 70.0] {
            for &az in &[0.0, 60.0, 135.0, 250.0] {
                out.push(Direction {
                    dir: sun(alt, az),
                    weight: 0.2 + 0.05 * i as f64,
                    pass: passes[i % 3],
                });
                i += 1;
            }
        }
        out.push(Direction { dir: [0.0, 0.0, 1.0], weight: 0.7, pass: Pass::Sky });
        out
    }

    #[test]
    fn energy_identity_holds_per_pass_for_a_mixed_torus_stand() {
        let stand = mixed_stand(16.0);
        let res = R0.compute(&stand, &mixed_dirs(), &cfg(0.5, true));
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9, "spring residual {}", r.spring);
        assert!(r.summer.abs() < 1e-9, "summer residual {}", r.summer);
        assert!(r.sky.abs() < 1e-9, "sky residual {}", r.sky);
        assert_eq!(res.check_cells(), Ok(()));
        // Something was absorbed, and the crowns saw light.
        assert!(res.absorbed.summer.iter().sum::<f64>() > 0.0);
        assert_eq!(res.n_trees, 5);
        assert_eq!(*res.offsets.last().unwrap(), 12 + 4 + 12 + 12 + 4);
    }

    #[test]
    fn torus_translation_by_whole_cells_leaves_every_tree_unchanged() {
        // Moving the stand by a whole number of floor cells (mod the block) moves the
        // ray grid onto itself, so each tree absorbs the same light as before, even
        // when its shadow crosses the block edge.
        let side = 16.0;
        let cell = 0.5;
        let base = mixed_stand(side);
        let (dx, dy) = (3.0 * cell, 5.0 * cell);
        let mut moved = base.clone();
        for t in moved.trees.iter_mut() {
            t.x_m = (t.x_m + dx).rem_euclid(side);
            t.y_m = (t.y_m + dy).rem_euclid(side);
        }
        let dirs = mixed_dirs();
        let c = cfg(cell, true);
        let a = R0.compute(&base, &dirs, &c);
        let b = R0.compute(&moved, &dirs, &c);
        for t in 0..base.trees.len() {
            for pass in Pass::ALL {
                let (x, y) = (tree_absorbed(&a, t, pass), tree_absorbed(&b, t, pass));
                assert!((x - y).abs() < 1e-9, "tree {t} {pass:?}: {x} vs {y}");
            }
        }
        for pass in Pass::ALL {
            let fa: f64 = a.floor.values.get(pass).iter().sum();
            let fb: f64 = b.floor.values.get(pass).iter().sum();
            assert!((fa - fb).abs() < 1e-9);
        }
    }

    #[test]
    fn deciduous_only_spring_floor_equals_incident() {
        // Leaf-off: maple and beech crowns are transparent in spring, so the floor
        // receives all spring light, the identity still closes, and nothing is absorbed.
        let stand = stand_with(
            16.0,
            vec![
                tree(1, Species::SugarMaple, 4.0, 4.0, 2.0, 10.0, 2.5, 0.5),
                tree(2, Species::AmericanBeech, 10.0, 9.0, 3.0, 11.0, 3.0, 0.6),
                tree(3, Species::YellowBirch, 6.5, 12.0, 1.0, 9.0, 2.0, 0.4),
            ],
        );
        let dirs = [
            Direction { dir: sun(30.0, 10.0), weight: 0.4, pass: Pass::Spring },
            Direction { dir: sun(45.0, 200.0), weight: 0.3, pass: Pass::Spring },
            Direction { dir: sun(60.0, 100.0), weight: 1.1, pass: Pass::Summer },
        ];
        let res = R0.compute(&stand, &dirs, &cfg(0.5, true));
        for v in res.floor.values.spring.iter() {
            assert!((v - 0.7).abs() < 1e-9, "spring floor {v} vs incident 0.7");
        }
        assert!((res.transmitted.spring - 0.7 * res.floor.area_m2()).abs() < 1e-9);
        assert!(res.absorbed.spring.iter().all(|&a| a == 0.0), "deciduous crowns absorbed in spring");
        // Transparent crowns still see light cross their cells (entering), absorb none.
        assert!(res.entering.spring.iter().sum::<f64>() > 0.0);
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
        assert_eq!(res.check_cells(), Ok(()));
        // Leaf-on, the same crowns do shade the floor.
        let summer_floor = res.transmitted.summer;
        assert!(summer_floor < 1.1 * res.floor.area_m2() - 1e-6, "summer floor {summer_floor}");
    }

    #[test]
    fn conifer_keeps_its_extinction_in_spring() {
        // Hemlock is evergreen: its spring crown still shades the floor and absorbs.
        let stand = stand_with(16.0, vec![tree(1, Species::EasternHemlock, 8.0, 8.0, 1.0, 12.0, 2.5, 0.5)]);
        let dirs = [Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Spring }];
        let res = R0.compute(&stand, &dirs, &cfg(0.5, true));
        let absorbed: f64 = res.absorbed.spring.iter().sum();
        assert!(absorbed > 0.0, "conifer absorbed nothing in spring");
        assert!(res.floor.values.spring.iter().any(|&v| v < 1.0 - 1e-6));
        assert!(res.energy_residual().spring.abs() < 1e-9);
        assert_eq!(res.check_cells(), Ok(()));
    }

    #[test]
    fn spring_leaf_off_changes_only_the_spring_pass() {
        // The same crowns, with the same summer and sky directions, must give the same
        // summer and sky floor whether or not a spring direction is present.
        let stand = mixed_stand(16.0);
        let leaf_on = [
            Direction { dir: sun(40.0, 90.0), weight: 0.9, pass: Pass::Summer },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.5, pass: Pass::Sky },
        ];
        let mut with_spring = leaf_on.to_vec();
        with_spring.push(Direction { dir: sun(25.0, 30.0), weight: 0.6, pass: Pass::Spring });
        let c = cfg(0.5, true);
        let a = R0.compute(&stand, &leaf_on, &c);
        let b = R0.compute(&stand, &with_spring, &c);
        for (x, y) in a.floor.values.summer.iter().zip(b.floor.values.summer.iter()) {
            assert!((x - y).abs() < 1e-12);
        }
        for (x, y) in a.floor.values.sky.iter().zip(b.floor.values.sky.iter()) {
            assert!((x - y).abs() < 1e-12);
        }
    }

    #[test]
    fn ray_spacing_is_independent_of_the_floor_cell() {
        // The rays depend on ray_m only, so the crown absorption is identical whether
        // the floor is 1 m or 0.5 m. Only the floor grid changes.
        let stand = mixed_stand(16.0);
        let dirs = mixed_dirs();
        let coarse = R0.compute(&stand, &dirs, &cfg_ray(1.0, 0.25));
        let fine = R0.compute(&stand, &dirs, &cfg_ray(0.5, 0.25));
        assert_eq!(coarse.floor.n, 16);
        assert_eq!(fine.floor.n, 32);
        for pass in Pass::ALL {
            for (x, y) in coarse.absorbed.get(pass).iter().zip(fine.absorbed.get(pass).iter()) {
                assert!((x - y).abs() < 1e-12, "{pass:?}: {x} vs {y}");
            }
            let tc = coarse.transmitted.get(pass);
            let tf = fine.transmitted.get(pass);
            assert!((tc - tf).abs() < 1e-9, "{pass:?} transmitted {tc} vs {tf}");
        }
        // The ray spacing does set the answer: a coarser ray grid gives a different absorption.
        let rough = R0.compute(&stand, &dirs, &cfg_ray(1.0, 0.5));
        let s_fine: f64 = fine.absorbed.summer.iter().sum();
        let s_rough: f64 = rough.absorbed.summer.iter().sum();
        assert!((s_fine - s_rough).abs() > 1e-9 * s_fine, "ray spacing had no effect");
    }

    #[test]
    fn energy_identity_closes_per_pass_with_ray_spacing_apart_from_floor() {
        let stand = mixed_stand(16.0);
        for (cell, ray) in [(1.0, 0.25), (0.5, 0.5), (1.0, 0.5)] {
            let res = R0.compute(&stand, &mixed_dirs(), &cfg_ray(cell, ray));
            let r = res.energy_residual();
            assert!(r.spring.abs() < 1e-9, "cell {cell} ray {ray}: spring {}", r.spring);
            assert!(r.summer.abs() < 1e-9, "cell {cell} ray {ray}: summer {}", r.summer);
            assert!(r.sky.abs() < 1e-9, "cell {cell} ray {ray}: sky {}", r.sky);
            assert_eq!(res.check_cells(), Ok(()));
        }
    }

    #[test]
    #[should_panic(expected = "floor cell against ray spacing")]
    fn floor_cell_must_be_a_whole_number_of_rays() {
        // A 0.25 m floor cell cannot hold whole 0.5 m rays.
        let stand = stand_with(16.0, Vec::new());
        let _ = R0.compute(&stand, &overhead(1.0, Pass::Sky), &cfg_ray(0.25, 0.5));
    }
}
