//! R0: the reference ray tracer (T12), f64, implementing [`LightModel`].
//!
//! Method, per direction `d` (unit, from the ground toward the sun) and pass:
//! - Each floor cell launches one ray from its centre `(x, y, 0)` along `d`. A ray
//!   carries the direction's flux through its cell, `weight × cell_area`, so the
//!   rays together carry `weight × block_area` (the incident light, per pass).
//! - Crowns are found with a [`Bvh`] over the base block. On a torus the ray's
//!   horizontal path visits a set of tiles; for each tile `(M, N)` the crowns of
//!   the images at `(M + j, N + k)·L`, `j, k ∈ {−1, 0, 1}`, are the only ones that
//!   can be hit (crown radii are below the block side). Each image is queried with
//!   the ray translated by minus its shift, so the crowns are never copied. A crown
//!   image hit by a ray gives exact cell segments through [`ellipsoid_segments`] or
//!   [`cone_segments`].
//! - Overlap: all segments of one ray are split at every segment boundary (an event).
//!   In each elementary interval with active set `S` the flux `F` is attenuated by
//!   `exp(−Σ k·ℓ)`, and the energy taken, `F − F_out`, is shared among the active
//!   segments in proportion to their extinction `k` (k-share mixing, branch R2
//!   default). With one active segment this is the plain `F(1 − e^(−kℓ))`.
//! - Floor: the flux that reaches the ground, divided by the cell area, is the floor
//!   value of that cell.
//!
//! Units. `absorbed` and `entering` are mol PAR·m² (energy of the block, the same
//! units as `transmitted` and `incident × area`), so the energy identity
//! `Σ absorbed + transmitted = incident × area` holds without a further area factor.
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
    /// `hits` and `shifts` are scratch buffers.
    fn collect(
        &self,
        o: [f64; 3],
        d: [f64; 3],
        t_max: f64,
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
                        entries.push(Entry {
                            t0,
                            t1: s.t1,
                            k: rec.k_per_m[local],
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
/// `entries` is sorted by `t0` in place. Each elementary interval between event
/// parameters has an active set; the energy taken there is shared by extinction
/// (`k / Σk`). `absorbed` and `entering` are indexed by the segment's cell.
fn mix_ray(entries: &mut [Entry], flux0: f64, absorbed: &mut [f64], entering: &mut [f64]) -> f64 {
    if entries.is_empty() {
        return flux0;
    }
    entries.sort_by(|a, b| a.t0.total_cmp(&b.t0));
    let mut events: Vec<f64> = entries.iter().flat_map(|e| [e.t0, e.t1]).collect();
    events.sort_by(f64::total_cmp);
    events.dedup();

    let mut flux = flux0;
    let mut next = 0;
    for w in events.windows(2) {
        let (ta, tb) = (w[0], w[1]);
        // Segments starting here see the flux that arrives at their entry.
        while next < entries.len() && entries[next].t0 <= ta {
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

impl LightModel for R0 {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        let incident = incident_per_pass(dirs);
        let mut floor = FloorGrid::new(stand.site.block_side_m, cfg.floor_cell_m);
        let n = floor.n;
        let cell = floor.cell_m;
        let cell_area = cell * cell;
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
            let flux0 = dir.weight * cell_area;
            // Crowns are below `top_m`, so a ray needs only that path length.
            let t_max = if scene.crowns.is_empty() || d[2] <= 1e-12 {
                0.0
            } else {
                scene.top_m / d[2]
            };
            let values = pass_mut(&mut floor.values, dir.pass);
            let abs_pass = pass_mut(&mut absorbed, dir.pass);
            let ent_pass = pass_mut(&mut entering, dir.pass);
            for iy in 0..n {
                for ix in 0..n {
                    let o = [(ix as f64 + 0.5) * cell, (iy as f64 + 0.5) * cell, 0.0];
                    entries.clear();
                    if t_max > 0.0 {
                        scene.collect(o, d, t_max, &mut entries, &mut hits, &mut shifts);
                    }
                    let reach = mix_ray(&mut entries, flux0, abs_pass, ent_pass);
                    values[iy * n + ix] += reach / cell_area;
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

    fn cfg(cell_m: f64, torus: bool) -> LightConfig {
        LightConfig { floor_cell_m: cell_m, torus }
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
}
