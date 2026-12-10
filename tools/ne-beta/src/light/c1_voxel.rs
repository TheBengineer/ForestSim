//! C1: voxel light propagation (T14, candidate for branch R1, propagation R3 = 3D-DDA).
//!
//! The block is cut into cubic voxels of `voxel_m` (0.5 m default; 0.25 m is the
//! finer option). Each crown cell (shell × slice of one tree) occupies the voxels
//! its volume overlaps. Occupancy `f` is the volume share of a voxel inside the cell,
//! estimated on a `SUBSAMPLES³` grid of points, and the cell's extinction in that
//! voxel is `k_j · f`. Crown cells that overlap a voxel are its owners. The voxel's
//! extinction is `K = Σ k_j f_j`, and the light it absorbs is shared among its
//! owners in proportion to `k_j f_j / K`. A crown smaller than a voxel holds a
//! fraction of one voxel, so it receives its k-share of that voxel's absorption:
//! it reads the voxel field.
//!
//! Leaf-off spring. In the spring pass, deciduous crowns are transparent: their
//! extinction is zero for that pass (SPEC §2.1), so they absorb nothing and do not
//! attenuate the rays. Conifer crowns keep their extinction in every pass. Deciduous
//! cells still receive `entering` flux in spring, as in the other passes.
//!
//! Voxel size comes from `LightConfig.voxel_m`. [`C1Voxel::new`] is a convenience
//! for tests: it overrides the configured size. A model with no size set (neither
//! the constructor nor `cfg.voxel_m`) panics.
//!
//! Rays. Ground rays start at the centres of a square grid of spacing
//! `h = cfg.ray_m`. Each carries the ground area `h²` of direction weight `w`, so
//! its flux is `w·h²` (mol PAR per block, the unit that the energy identity sums).
//! The voxel size and the floor cell size must be integer multiples of `h`. A 3D-DDA
//! walk (Amanatides and Woo) runs from the ground up toward the source through the
//! voxel grid. The horizontal axes wrap at the block side (torus). The flux enters
//! from the source side, so the walk is processed top down: in a voxel with
//! extinction `K` over path length `ℓ`, absorbed flux is `T_in·(1 − e^(−Kℓ))·w·h²`,
//! shared among the owners by `k_j f_j / K`, and the flux leaving downward is
//! `T_in·e^(−Kℓ)`. The floor value of a floor cell is the mean transmission of the
//! rays inside it, times the direction weight.
//!
//! Energy closes per ray, so per pass `Σ absorbed + transmitted = incident × area`
//! holds to rounding.
//!
//! `LightResult.entering` for a cell is the flux that enters it: for each run of
//! consecutive voxels a ray spends in the cell, the flux at the top of that run.
//! Cells with zero extinction still get `entering`, so the regrowth payback (M2) can
//! use it.
//!
//! Limits. Crowns are wrapped as periodic images, so each crown radius must be below
//! half the block side (asserted). The block is a torus (SPEC §12 item 9), so
//! `LightConfig.torus = false` is rejected with a panic: v1 is torus-only in
//! production, and R0 keeps the non-torus path for tests. Absorption is in mol PAR
//! per block, the same unit as `incident × area`.

use super::{blocked_sum, cell_offsets, incident_per_pass, Direction, FloorGrid, LightConfig, LightModel, LightResult, Pass, PerPass, Sums};
use crate::geom::{crown_geometry, shell_scale, slice_index, Cone, Crown, Ellipsoid};
use crate::state::{Stand, Tree};

/// Default voxel edge, m (SPEC §12 item 9; BUILD_PLAN T14). Registry row `voxel_m`
/// default is [`super::VOXEL_M_DEFAULT`]; this constant matches it.
pub const DEFAULT_VOXEL_M: f64 = 0.5;

/// Sub-samples per voxel axis for the occupancy estimate (SUBSAMPLES³ points per voxel).
const SUBSAMPLES: usize = 4;

/// Voxel light model. The voxel size is read from `LightConfig.voxel_m` unless the
/// model was built with [`C1Voxel::new`], which overrides it. Production runs use
/// `C1Voxel::default()` and the configured size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C1Voxel {
    /// Voxel edge override, m. `None` reads `cfg.voxel_m`.
    voxel_m: Option<f64>,
}

impl Default for C1Voxel {
    fn default() -> Self {
        C1Voxel { voxel_m: None }
    }
}

impl C1Voxel {
    /// A model whose voxel size is `voxel_m` m, overriding `cfg.voxel_m`. A convenience
    /// for tests. Panics unless the size is finite and positive.
    pub fn new(voxel_m: f64) -> Self {
        assert!(voxel_m.is_finite() && voxel_m > 0.0, "voxel size must be finite and > 0");
        C1Voxel { voxel_m: Some(voxel_m) }
    }
}

/// One crown cell that occupies a voxel.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Owner {
    /// Global cell index (`offsets[tree] + cell`).
    cell: usize,
    /// Occupied volume fraction of the voxel, 0 < occ ≤ 1.
    occ: f64,
}

/// Per-cell extinction for one pass, indexed by global cell. In the spring pass
/// deciduous crowns get zero extinction (leaf-off transparency).
fn cell_extinction(stand: &Stand, offsets: &[usize], spring: bool) -> Vec<f64> {
    let mut k = vec![0.0; *offsets.last().unwrap_or(&0)];
    for (ti, tree) in stand.trees.iter().enumerate() {
        if spring && !tree.species.is_conifer() {
            continue;
        }
        for (c, &kc) in tree.cells.k_per_m.iter().enumerate() {
            k[offsets[ti] + c] = kc;
        }
    }
    k
}

/// Crown radius must be below half the block side so periodic images do not overlap.
fn assert_crown_radii(trees: &[Tree], side: f64) {
    for t in trees {
        assert!(
            t.crown_radius_m < 0.5 * side,
            "crown radius {} m of tree {} must be below half the block side ({} m)",
            t.crown_radius_m,
            t.id,
            0.5 * side
        );
    }
}

/// Sparse voxel grid: CSR list of owners per voxel.
struct VoxelGrid {
    v: f64,
    /// Voxels per horizontal side (the block side / v).
    n: usize,
    /// Voxels up to the tallest crown top.
    nz: usize,
    /// `owners[start[vox]..start[vox + 1]]` are the owners of voxel `vox`.
    start: Vec<u32>,
    owners: Vec<Owner>,
}

impl VoxelGrid {
    fn index(&self, ix: usize, iy: usize, iz: usize) -> usize {
        (iz * self.n + iy) * self.n + ix
    }

    fn owners_of(&self, vox: usize) -> &[Owner] {
        &self.owners[self.start[vox] as usize..self.start[vox + 1] as usize]
    }
}

/// Shift a crown's centre (horizontal only) by `(sx, sy)`, for periodic images.
fn shifted(crown: Crown, sx: f64, sy: f64) -> Crown {
    match crown {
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

/// Local cell index (shell-major) of point `p` in `crown`, or `None` outside it.
fn locate(crown: &Crown, n_shell: usize, n_slice: usize, p: [f64; 3]) -> Option<usize> {
    match crown {
        Crown::Ellipsoid(e) => {
            let level = e.level(p);
            if level > 1.0 {
                return None;
            }
            let shell = (0..n_shell)
                .position(|k| level <= shell_scale(k, n_shell).powi(2))
                .unwrap_or(n_shell - 1);
            let (z_lo, z_hi) = e.z_range();
            let slice = slice_index(p[2], z_lo, z_hi, n_slice as u8) as usize;
            Some(shell * n_slice + slice)
        }
        Crown::Cone(c) => {
            let z = p[2];
            if z < c.base_z_m || z > c.apex[2] {
                return None;
            }
            let frac = (c.apex[2] - z) / (c.apex[2] - c.base_z_m);
            let r2 = (p[0] - c.apex[0]).powi(2) + (p[1] - c.apex[1]).powi(2);
            if r2 > (c.base_r_m * frac).powi(2) {
                return None;
            }
            let slice = slice_index(z, c.base_z_m, c.apex[2], n_slice as u8) as usize;
            Some(slice)
        }
    }
}

/// Build the sparse grid from the crowns. Trees with no crown volume add nothing.
fn build_grid(stand: &Stand, v: f64, offsets: &[usize]) -> VoxelGrid {
    let side = stand.site.block_side_m;
    let ratio = side / v;
    assert!(
        (ratio - ratio.round()).abs() < 1e-9 && ratio.round() >= 1.0,
        "block side {side} m must be an exact multiple of the voxel size {v} m"
    );
    let n = ratio.round() as usize;
    let top = stand
        .trees
        .iter()
        .filter(|t| crown_geometry(t).is_some())
        .map(|t| t.height_m)
        .fold(0.0_f64, f64::max);
    let nz = (top / v).ceil() as usize;
    let nvox = n * n * nz;

    // Per-sample hits (voxel, global cell); sorted and counted below.
    let mut hits: Vec<(usize, usize)> = Vec::new();
    let s = SUBSAMPLES;
    let s_f = s as f64;
    let n_f = n as f64;

    for (ti, tree) in stand.trees.iter().enumerate() {
        let crown = match crown_geometry(tree) {
            Some(c) => c,
            None => continue,
        };
        let n_shell = tree.cells.n_shell as usize;
        let n_slice = tree.cells.n_slice as usize;
        let (cx, cy) = tree.crown_centre_m();
        let rh = tree.crown_radius_m;
        let (z_lo, z_hi) = (tree.crown_base_m.max(0.0), tree.height_m);
        // Periodic images of the crown: the block side in each horizontal direction.
        let shifts = [-side, 0.0, side];
        for &sx in &shifts {
            for &sy in &shifts {
                let img = shifted(crown, sx, sy);
                let (icx, icy) = (cx + sx, cy + sy);
                let ix_lo = ((icx - rh) / v).floor().max(0.0) as usize;
                let ix_hi = ((icx + rh) / v).floor().min(n_f - 1.0);
                let iy_lo = ((icy - rh) / v).floor().max(0.0) as usize;
                let iy_hi = ((icy + rh) / v).floor().min(n_f - 1.0);
                if ix_hi < 0.0 || iy_hi < 0.0 {
                    continue;
                }
                let (ix_hi, iy_hi) = (ix_hi as usize, iy_hi as usize);
                let iz_lo = (z_lo / v).floor().max(0.0) as usize;
                let iz_hi = ((z_hi / v).floor() as usize).min(nz.saturating_sub(1));
                if nz == 0 || iz_lo > iz_hi {
                    continue;
                }
                for iz in iz_lo..=iz_hi {
                    for iy in iy_lo..=iy_hi.min(n - 1) {
                        for ix in ix_lo..=ix_hi.min(n - 1) {
                            let vox = (iz * n + iy) * n + ix;
                            for a in 0..s {
                                for b in 0..s {
                                    for c in 0..s {
                                        let p = [
                                            (ix as f64 + (a as f64 + 0.5) / s_f) * v,
                                            (iy as f64 + (b as f64 + 0.5) / s_f) * v,
                                            (iz as f64 + (c as f64 + 0.5) / s_f) * v,
                                        ];
                                        if let Some(local) = locate(&img, n_shell, n_slice, p) {
                                            hits.push((vox, offsets[ti] + local));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    hits.sort_unstable();
    let total = s_f * s_f * s_f;
    let mut owners: Vec<Owner> = Vec::new();
    let mut counts = vec![0u32; nvox + 1];
    let mut i = 0;
    while i < hits.len() {
        let (vox, cell) = hits[i];
        let mut j = i;
        while j < hits.len() && hits[j] == (vox, cell) {
            j += 1;
        }
        let occ = (j - i) as f64 / total;
        owners.push(Owner { cell, occ });
        counts[vox + 1] += 1;
        i = j;
    }
    // `counts` holds per-voxel owner counts shifted by one, so the prefix sum gives starts.
    // Owners were pushed in voxel order because `hits` is sorted by voxel first.
    for v_idx in 0..nvox {
        counts[v_idx + 1] += counts[v_idx];
    }
    let start: Vec<u32> = counts.into_iter().map(|c| c as u32).collect();

    VoxelGrid { v, n, nz, start, owners }
}

/// Setup for one horizontal axis of the DDA: `(step, t_max, t_delta)`.
fn axis_setup(p0: f64, d: f64, i: i64, v: f64) -> (i64, f64, f64) {
    if d.abs() < 1e-12 {
        (0, f64::INFINITY, f64::INFINITY)
    } else if d > 0.0 {
        let next = (i + 1) as f64 * v;
        (1, (next - p0) / d, v / d)
    } else {
        let next = i as f64 * v;
        (-1, (next - p0) / d, -v / d)
    }
}

/// 3D-DDA from the ground point `(x0, y0, 0)` along unit `d` (upward) to the top
/// of the grid. Fills `segs` with `(voxel, path length)` in order of increasing
/// height. Empty when the grid has no voxels or the ray does not rise.
fn walk(grid: &VoxelGrid, x0: f64, y0: f64, d: [f64; 3], segs: &mut Vec<(usize, f64)>) {
    segs.clear();
    if grid.nz == 0 || d[2] <= 1e-12 {
        return;
    }
    let v = grid.v;
    let n = grid.n as i64;
    let nz = grid.nz as i64;
    let mut ix = (x0 / v).floor() as i64;
    let mut iy = (y0 / v).floor() as i64;
    let mut iz: i64 = 0;
    let (step_x, mut t_max_x, t_delta_x) = axis_setup(x0, d[0], ix, v);
    let (step_y, mut t_max_y, t_delta_y) = axis_setup(y0, d[1], iy, v);
    let t_delta_z = v / d[2];
    let mut t_max_z = v / d[2];
    let mut t_cur = 0.0;
    while iz < nz {
        let t_next = t_max_x.min(t_max_y).min(t_max_z);
        let len = t_next - t_cur;
        if len > 0.0 {
            let vox = grid.index(ix.rem_euclid(n) as usize, iy.rem_euclid(n) as usize, iz as usize);
            segs.push((vox, len));
        }
        t_cur = t_next;
        if t_max_x <= t_max_y && t_max_x <= t_max_z {
            ix += step_x;
            t_max_x += t_delta_x;
        } else if t_max_y <= t_max_z {
            iy += step_y;
            t_max_y += t_delta_y;
        } else {
            iz += 1;
            t_max_z += t_delta_z;
        }
    }
}

/// Carry one ray's flux `e_r` down through the segments (top first). Adds absorbed
/// flux and entering flux per global cell. `k` is the per-cell extinction for this
/// pass. Returns the transmission to the ground.
fn attenuate(
    grid: &VoxelGrid,
    segs: &[(usize, f64)],
    e_r: f64,
    k: &[f64],
    absorbed: &mut [f64],
    entering: &mut [f64],
) -> f64 {
    let mut t_in = 1.0;
    let mut prev: &[Owner] = &[];
    for &(vox, len) in segs.iter().rev() {
        let owners = grid.owners_of(vox);
        // A run starts where a cell is present now and was absent in the voxel above.
        for o in owners {
            if !prev.iter().any(|p| p.cell == o.cell) {
                entering[o.cell] += e_r * t_in;
            }
        }
        prev = owners;
        let k_tot: f64 = owners.iter().map(|o| o.occ * k[o.cell]).sum();
        if k_tot > 0.0 {
            let a = (-k_tot * len).exp();
            let taken = t_in * (1.0 - a);
            for o in owners {
                let k_occ = o.occ * k[o.cell];
                if k_occ > 0.0 {
                    absorbed[o.cell] += e_r * taken * k_occ / k_tot;
                }
            }
            t_in *= a;
        }
    }
    t_in
}

impl LightModel for C1Voxel {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        assert!(
            cfg.torus,
            "C1Voxel requires a torus block (LightConfig.torus = true); torus = false is not supported by C1 in v1"
        );
        let side = stand.site.block_side_m;
        assert_crown_radii(&stand.trees, side);
        let v = self.voxel_m.or(cfg.voxel_m).unwrap_or_else(|| {
            panic!("C1Voxel needs a voxel size: set LightConfig.voxel_m or use C1Voxel::new")
        });
        assert!(v.is_finite() && v > 0.0, "voxel size must be finite and > 0");
        let f = cfg.floor_cell_m;
        let h = cfg.ray_m;
        assert!(h.is_finite() && h > 0.0, "ray spacing must be finite and > 0");
        let ratio_v = v / h;
        let ratio_f = f / h;
        assert!(
            (ratio_v - ratio_v.round()).abs() < 1e-9 && (ratio_f - ratio_f.round()).abs() < 1e-9,
            "voxel {v} m and floor cell {f} m must be integer multiples of the ray spacing {h} m"
        );
        let per_cell = ratio_f.round() as usize;
        let nr = (side / h).round() as usize;

        let mut floor = FloorGrid::new(side, f);
        let nf = floor.n;
        let offsets = cell_offsets(&stand.trees);
        let ncell = *offsets.last().unwrap_or(&0);
        let grid = build_grid(stand, v, &offsets);
        // Extinction per pass: spring is leaf-off, so deciduous crowns are transparent.
        let k_leaf_on = cell_extinction(stand, &offsets, false);
        let k_spring = cell_extinction(stand, &offsets, true);

        let rays_per_floor_cell = (per_cell * per_cell) as f64;
        let mut segs: Vec<(usize, f64)> = Vec::new();

        let sums = blocked_sum(
            dirs,
            || Sums::zeros(nf * nf, ncell),
            |acc, d| {
                if d.weight == 0.0 {
                    return;
                }
                let k = if d.pass == Pass::Spring { &k_spring } else { &k_leaf_on };
                let norm = (d.dir[0] * d.dir[0] + d.dir[1] * d.dir[1] + d.dir[2] * d.dir[2]).sqrt();
                assert!(norm.is_finite() && norm > 0.0, "direction must be finite and non-zero");
                let dir = [d.dir[0] / norm, d.dir[1] / norm, d.dir[2] / norm];
                let e_r = d.weight * h * h;
                let abs_pass = acc.absorbed.get_mut(d.pass);
                let ent_pass = acc.entering.get_mut(d.pass);
                let floor_pass = acc.floor.get_mut(d.pass);
                for j in 0..nr {
                    for i in 0..nr {
                        let x0 = (i as f64 + 0.5) * h;
                        let y0 = (j as f64 + 0.5) * h;
                        walk(&grid, x0, y0, dir, &mut segs);
                        let t_ground = attenuate(&grid, &segs, e_r, k, abs_pass, ent_pass);
                        let fi = (j / per_cell) * nf + i / per_cell;
                        floor_pass[fi] += d.weight * t_ground / rays_per_floor_cell;
                    }
                }
            },
            |a, b| a.add(b),
        );

        floor.values = sums.floor;
        let area = floor.area_m2() / (nf * nf) as f64;
        let transmitted = PerPass {
            spring: floor.values.spring.iter().sum::<f64>() * area,
            summer: floor.values.summer.iter().sum::<f64>() * area,
            sky: floor.values.sky.iter().sum::<f64>() * area,
        };
        LightResult {
            n_trees: stand.trees.len(),
            offsets,
            absorbed: sums.absorbed,
            entering: sums.entering,
            floor,
            incident: incident_per_pass(dirs),
            transmitted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::Pass;
    use crate::species::Species;
    use crate::state::{CrownCells, Site, Tree};

    /// A deciduous tree with uniform extinction `k` in every cell.
    fn tree(id: u32, species: Species, x: f64, y: f64, base: f64, top: f64, radius: f64, k: f64) -> Tree {
        let mut cells = CrownCells::for_species(species);
        cells.k_per_m = vec![k; cells.n_cells()];
        cells.leaf_area_m2 = vec![1.0; cells.n_cells()];
        let n = cells.n_cells();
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
            lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    fn stand_of(trees: Vec<Tree>) -> Stand {
        let mut s = Stand::empty(Site::default_ne(), 2000);
        s.trees = trees;
        s
    }

    fn cfg(floor: f64) -> LightConfig {
        LightConfig::with_defaults(floor, true)
    }

    fn vertical_sun(weight: f64) -> Vec<Direction> {
        vec![Direction { dir: [0.0, 0.0, 1.0], weight, pass: Pass::Summer }]
    }

    /// Analytic absorbed light (per unit weight) for a vertical beam through a
    /// uniform-k ellipsoid with horizontal semi-axis `a` and vertical semi-axis `c`:
    /// `π a² [1 − 2(1 − e^(−τ)(1 + τ))/τ²]` with `τ = 2 k c`.
    fn analytic_vertical(a: f64, c: f64, k: f64) -> f64 {
        let tau = 2.0 * k * c;
        std::f64::consts::PI * a * a * (1.0 - 2.0 * (1.0 - (-tau).exp() * (1.0 + tau)) / (tau * tau))
    }

    fn crown_total(res: &LightResult, tree: usize, pass: Pass) -> f64 {
        res.absorbed.get(pass)[res.offsets[tree]..res.offsets[tree + 1]].iter().sum()
    }

    #[test]
    fn default_reads_voxel_size_from_config_and_new_overrides_it() {
        assert_eq!(C1Voxel::default().voxel_m, None);
        assert_eq!(C1Voxel::new(0.25).voxel_m, Some(0.25));
        assert_eq!(DEFAULT_VOXEL_M, super::super::VOXEL_M_DEFAULT);
    }

    #[test]
    #[should_panic(expected = "voxel size")]
    fn new_rejects_zero_voxel() {
        let _ = C1Voxel::new(0.0);
    }

    #[test]
    fn voxel_size_is_read_from_config() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 2.5, 0.5)]);
        let dirs = vertical_sun(1.0);
        let by_config = LightConfig { voxel_m: Some(0.25), ..cfg(0.5) };
        let a = C1Voxel::default().compute(&stand, &dirs, &by_config);
        let b = C1Voxel::new(0.25).compute(&stand, &dirs, &cfg(0.5));
        assert_eq!(a, b);
        // The override wins over the configured size.
        let c = C1Voxel::new(0.25).compute(&stand, &dirs, &LightConfig { voxel_m: Some(0.5), ..cfg(0.5) });
        assert_eq!(a, c);
    }

    #[test]
    #[should_panic(expected = "needs a voxel size")]
    fn missing_voxel_size_panics() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 2.5, 0.5)]);
        let no_voxel = LightConfig { voxel_m: None, ..cfg(1.0) };
        let _ = C1Voxel::default().compute(&stand, &vertical_sun(1.0), &no_voxel);
    }

    #[test]
    fn ray_spacing_is_read_from_config() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 2.5, 0.5)]);
        let dirs = vertical_sun(1.0);
        let coarse = LightConfig { ray_m: 0.5, ..cfg(1.0) };
        let res = C1Voxel::default().compute(&stand, &dirs, &coarse);
        // The energy identity closes at any ray spacing, and the coarser grid still shades.
        let r = res.energy_residual();
        assert!(r.summer.abs() < 1e-9 * res.floor.area_m2());
        assert!(res.transmitted.summer < res.incident.summer * res.floor.area_m2());
        // A voxel that is not a multiple of the configured ray spacing is rejected.
        let bad = LightConfig { ray_m: 0.3, ..cfg(1.0) };
        let panicked = std::panic::catch_unwind(|| {
            C1Voxel::default().compute(&stand, &dirs, &bad);
        });
        assert!(panicked.is_err());
    }

    #[test]
    #[should_panic(expected = "torus")]
    fn rejects_non_torus_block() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 2.5, 0.5)]);
        let open = LightConfig::with_defaults(1.0, false);
        let _ = C1Voxel::default().compute(&stand, &vertical_sun(1.0), &open);
    }

    #[test]
    #[should_panic(expected = "half the block side")]
    fn rejects_crown_wider_than_half_the_block() {
        // Radius 33 m in a 64 m block is at least half the side.
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 33.0, 0.5)]);
        let _ = C1Voxel::default().compute(&stand, &vertical_sun(1.0), &cfg(1.0));
    }

    #[test]
    fn deciduous_only_spring_floor_equals_incident() {
        // Leaf-off: deciduous crowns are transparent in spring, so the spring floor
        // receives all of its incident light and the spring absorption is zero.
        let trees = vec![
            tree(1, Species::SugarMaple, 10.0, 10.0, 4.0, 12.0, 2.5, 0.8),
            tree(2, Species::YellowBirch, 40.0, 25.0, 3.0, 11.0, 2.0, 0.6),
        ];
        let stand = stand_of(trees);
        let dirs = [
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.5, 0.3, 0.8], weight: 0.4, pass: Pass::Summer },
        ];
        let res = C1Voxel::default().compute(&stand, &dirs, &cfg(1.0));
        assert!((res.incident.spring - 0.5).abs() < 1e-12);
        for &v in &res.floor.values.spring {
            assert!((v - res.incident.spring).abs() < 1e-12, "spring floor {v}");
        }
        assert!(res.absorbed.spring.iter().all(|&a| a == 0.0));
        assert!((res.transmitted.spring - res.incident.spring * res.floor.area_m2()).abs() < 1e-9);
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 * res.floor.area_m2());
        assert_eq!(res.check_cells(), Ok(()));
        // The same crowns still shade in summer, so the test is not vacuous.
        assert!(res.transmitted.summer < res.incident.summer * res.floor.area_m2());
    }

    #[test]
    fn conifers_still_shade_in_spring() {
        let trees = vec![
            tree(1, Species::EasternHemlock, 10.0, 10.0, 3.0, 14.0, 2.0, 0.9),
            tree(2, Species::SugarMaple, 40.0, 25.0, 3.0, 11.0, 2.0, 0.6),
        ];
        let stand = stand_of(trees);
        let dirs = [Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Spring }];
        let res = C1Voxel::default().compute(&stand, &dirs, &cfg(1.0));
        assert!(crown_total(&res, 0, Pass::Spring) > 0.0, "hemlock absorbs in spring");
        assert_eq!(crown_total(&res, 1, Pass::Spring), 0.0, "maple is leaf-off in spring");
        assert!(res.transmitted.spring < res.incident.spring * res.floor.area_m2());
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 * res.floor.area_m2());
    }

    #[test]
    fn single_crown_matches_analytic_vertical_beam() {
        // Ellipsoid: horizontal semi-axis 2.5 m, vertical 4 m, centred at z = 8 m.
        // k = 0.5 m⁻¹ in every cell, so the analytic value is about 17.4 m² for W = 1.
        let k = 0.5;
        let t = tree(1, Species::SugarMaple, 20.0, 30.0, 4.0, 12.0, 2.5, k);
        let stand = stand_of(vec![t]);
        let expect = analytic_vertical(2.5, 4.0, k);
        for (voxel, floor) in [(0.5, 0.5), (0.25, 0.25), (0.5, 1.0)] {
            let model = C1Voxel::new(voxel);
            let res = model.compute(&stand, &vertical_sun(1.0), &cfg(floor));
            let got = crown_total(&res, 0, Pass::Summer);
            let rel = (got - expect).abs() / expect;
            assert!(rel < 0.05, "voxel {voxel} floor {floor}: absorbed {got}, analytic {expect}, rel {rel}");
            let r = res.energy_residual();
            assert!(r.summer.abs() < 1e-9 * res.incident.summer * res.floor.area_m2());
        }
    }

    #[test]
    fn energy_closes_per_pass_for_mixed_stand_and_oblique_rays() {
        let trees = vec![
            tree(1, Species::SugarMaple, 10.0, 10.0, 4.0, 12.0, 2.5, 0.6),
            tree(2, Species::EasternHemlock, 13.0, 11.0, 3.0, 15.0, 2.0, 0.4),
            tree(3, Species::YellowBirch, 62.0, 40.0, 2.0, 9.0, 1.8, 0.5), // crosses the torus edge
            tree(4, Species::WhitePine, 30.0, 30.0, 5.0, 14.0, 2.2, 0.3),
        ];
        let stand = stand_of(trees);
        let dirs = [
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.5, 0.3, 0.8], weight: 0.4, pass: Pass::Summer },
            Direction { dir: [-0.9, 0.1, 0.4], weight: 0.6, pass: Pass::Summer },
            Direction { dir: [0.0, 0.0, 1.0], weight: 0.5, pass: Pass::Sky },
        ];
        let res = C1Voxel::default().compute(&stand, &dirs, &cfg(1.0));
        let r = res.energy_residual();
        let scale = res.floor.area_m2();
        for (name, v, inc) in [
            ("spring", r.spring, res.incident.spring),
            ("summer", r.summer, res.incident.summer),
            ("sky", r.sky, res.incident.sky),
        ] {
            assert!(v.abs() <= 1e-9 * inc.max(1.0) * scale, "{name} residual {v}");
        }
        assert_eq!(res.check_cells(), Ok(()));
        // The stand shades the ground.
        assert!(res.transmitted.summer < res.incident.summer * scale);
    }

    #[test]
    fn empty_stand_transmits_everything() {
        let stand = stand_of(Vec::new());
        let res = C1Voxel::default().compute(&stand, &vertical_sun(2.0), &cfg(1.0));
        assert!(res.absorbed.summer.is_empty());
        assert!((res.transmitted.summer - 2.0 * res.floor.area_m2()).abs() < 1e-9);
        assert!(res.energy_residual().summer.abs() < 1e-9);
    }

    #[test]
    fn identical_overlapping_crowns_split_absorption_evenly() {
        // Two identical crowns at the same place share every voxel, so each cell of one
        // gets its k-share and the two trees absorb the same amount.
        let a = tree(1, Species::SugarMaple, 32.0, 32.0, 4.0, 12.0, 2.5, 0.5);
        let b = tree(2, Species::SugarMaple, 32.0, 32.0, 4.0, 12.0, 2.5, 0.5);
        let stand = stand_of(vec![a, b]);
        let res = C1Voxel::default().compute(&stand, &vertical_sun(1.0), &cfg(0.5));
        let ta = crown_total(&res, 0, Pass::Summer);
        let tb = crown_total(&res, 1, Pass::Summer);
        assert!((ta - tb).abs() < 1e-9 * ta.max(1.0), "{ta} vs {tb}");
        // Doubling the extinction absorbs more than one crown, but less than twice it.
        let single = stand_of(vec![tree(1, Species::SugarMaple, 32.0, 32.0, 4.0, 12.0, 2.5, 0.5)]);
        let one = crown_total(&C1Voxel::default().compute(&single, &vertical_sun(1.0), &cfg(0.5)), 0, Pass::Summer);
        assert!(ta + tb > one && ta + tb < 2.0 * one, "pair {} single {one}", ta + tb);
    }

    #[test]
    fn entering_bounds_absorbed_per_cell() {
        let trees = vec![
            tree(1, Species::SugarMaple, 10.0, 10.0, 4.0, 12.0, 2.5, 0.6),
            tree(2, Species::EasternHemlock, 11.0, 11.0, 3.0, 14.0, 2.0, 0.9),
        ];
        let stand = stand_of(trees);
        let dirs = [Direction { dir: [0.3, 0.2, 0.9], weight: 1.0, pass: Pass::Summer }];
        let res = C1Voxel::new(0.25).compute(&stand, &dirs, &cfg(0.5));
        assert_eq!(res.check_cells(), Ok(()));
        // Cells with no extinction still receive light on their entering side.
        assert!(res.entering.summer.iter().any(|&e| e > 0.0));
    }

    #[test]
    #[should_panic(expected = "integer multiples")]
    fn voxel_must_divide_into_floor_and_ray_grid() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 10.0, 10.0, 4.0, 12.0, 2.5, 0.5)]);
        let _ = C1Voxel::new(0.7).compute(&stand, &vertical_sun(1.0), &cfg(1.0));
    }

    #[test]
    #[should_panic(expected = "exact multiple")]
    fn voxel_must_divide_block_side_exactly() {
        let stand = stand_of(vec![tree(1, Species::SugarMaple, 10.0, 10.0, 4.0, 12.0, 2.5, 0.5)]);
        let _ = build_grid(&stand, 0.7, &cell_offsets(&stand.trees));
    }

    #[test]
    fn walk_crosses_expected_path_length() {
        // A vertical ray through a 2-voxel column of height 1 m with 0.5 m voxels.
        let grid = VoxelGrid {
            v: 0.5,
            n: 4,
            nz: 2,
            start: vec![0; 4 * 4 * 2 + 1],
            owners: Vec::new(),
        };
        let mut segs = Vec::new();
        walk(&grid, 0.25, 0.25, [0.0, 0.0, 1.0], &mut segs);
        assert_eq!(segs.len(), 2);
        let total: f64 = segs.iter().map(|s| s.1).sum();
        assert!((total - 1.0).abs() < 1e-12);
        // An oblique ray has path length equal to the height over its vertical cosine.
        let d = [0.6_f64, 0.0, 0.8];
        walk(&grid, 0.25, 0.25, d, &mut segs);
        let total: f64 = segs.iter().map(|s| s.1).sum();
        assert!((total - 1.0 / 0.8).abs() < 1e-9, "{total}");
    }
}

/// One occupied voxel of the C1 grid, for export. `k_per_m` is the voxel's total
/// extinction `Σ k_j f_j` (1/m), `owners` the number of crown cells in it, and
/// `dominant_tree` the tree whose cell contributes the most extinction.
#[derive(Clone, Debug, PartialEq)]
pub struct VoxelRow {
    pub ix: usize,
    pub iy: usize,
    pub iz: usize,
    pub k_per_m: f64,
    pub owners: usize,
    pub dominant_tree: u32,
}

/// Export the occupied voxels of the C1 grid for `stand` at voxel size `voxel_m`. This is
/// the same grid [`C1Voxel::compute`] uses, so a rendering shows the light model's own voxels.
/// Empty voxels are skipped.
pub fn voxel_rows(stand: &Stand, voxel_m: f64) -> Vec<VoxelRow> {
    let offsets = cell_offsets(&stand.trees);
    let k = cell_extinction(stand, &offsets, false);
    let grid = build_grid(stand, voxel_m, &offsets);
    let n = grid.n;
    let mut rows = Vec::new();
    for iz in 0..grid.nz {
        for iy in 0..n {
            for ix in 0..n {
                let vox = (iz * n + iy) * n + ix;
                let owners = &grid.owners[grid.start[vox] as usize..grid.start[vox + 1] as usize];
                if owners.is_empty() {
                    continue;
                }
                let mut total = 0.0;
                let mut best = (0.0_f64, owners[0].cell);
                for o in owners {
                    let contrib = k[o.cell] * o.occ;
                    total += contrib;
                    if contrib > best.0 {
                        best = (contrib, o.cell);
                    }
                }
                let ti = offsets.partition_point(|&x| x <= best.1) - 1;
                rows.push(VoxelRow {
                    ix,
                    iy,
                    iz,
                    k_per_m: total,
                    owners: owners.len(),
                    dominant_tree: stand.trees[ti].id,
                });
            }
        }
    }
    rows
}
