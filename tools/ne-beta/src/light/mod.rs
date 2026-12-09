//! Frozen light interface (T03). Models T12, T14, T15 and T16 implement
//! [`LightModel`]; wave 1 provides only the types and a stub.
//!
//! Units and identity:
//! - A [`Direction`] weight is mol PAR per m² of ground, summed over the pass
//!   period (WAVE2 Q32). A pass's weights sum to its incident light,
//!   [`LightResult::incident`].
//! - `absorbed` and `entering` are absolute mol PAR per pass, per tree cell
//!   (SPEC §12 item 2 segment absorption, summed over crown cells). Carbon divides
//!   `absorbed` by the cell's leaf area.
//! - `transmitted` is absolute mol PAR per pass, per block.
//! - Energy identity, per pass: Σ absorbed + transmitted = incident × area, all
//!   in mol, where `incident` is mol PAR per m² of ground, `area` is
//!   `FloorGrid::area_m2()` (m²), and `transmitted` is the sum of floor values
//!   (mol PAR per m² of ground) × floor cell area (m²).
//!
//! ```
//! use ne_beta::light::{Direction, LightConfig, LightModel, OpenSky, Pass};
//! use ne_beta::state::{Site, Stand};
//!
//! let stand = Stand::empty(Site::default_ne(), 2000);
//! let dirs = [
//!     Direction { dir: [0.5, 0.5, 0.7], weight: 0.4, pass: Pass::Spring },
//!     Direction { dir: [0.0, 0.0, 1.0], weight: 0.6, pass: Pass::Sky },
//! ];
//! let cfg = LightConfig::with_defaults(1.0, true);
//! let res = OpenSky.compute(&stand, &dirs, &cfg);
//! let residual = res.energy_residual();
//! assert!(residual.spring.abs() < 1e-9);
//! assert!(residual.summer.abs() < 1e-9);
//! assert!(residual.sky.abs() < 1e-9);
//! ```

pub mod directions;
pub mod r0;
pub mod bvh;
pub mod c1_voxel;
pub mod c2_fragment;
pub mod c3_cv;

use crate::state::Stand;

/// The three light passes. They are not interchangeable (SPEC §2).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Pass {
    /// Spring leaf-off pass, sun SE and SW at solar-noon altitude (SPEC §2.1).
    Spring,
    /// Leaf-on sun sweep, month × hour strata (SPEC §2.2).
    Summer,
    /// Overcast sky, Fibonacci set (SPEC §2.3).
    Sky,
}

impl Pass {
    /// All passes in a fixed order.
    pub const ALL: [Pass; 3] = [Pass::Spring, Pass::Summer, Pass::Sky];

    /// Index 0, 1 or 2 in the order of [`Pass::ALL`].
    pub fn index(self) -> usize {
        match self {
            Pass::Spring => 0,
            Pass::Summer => 1,
            Pass::Sky => 2,
        }
    }
}

/// A value for each pass.
#[derive(Clone, Debug, PartialEq)]
pub struct PerPass<T> {
    pub spring: T,
    pub summer: T,
    pub sky: T,
}

impl<T> PerPass<T> {
    /// Borrow the value for one pass.
    pub fn get(&self, pass: Pass) -> &T {
        match pass {
            Pass::Spring => &self.spring,
            Pass::Summer => &self.summer,
            Pass::Sky => &self.sky,
        }
    }

    /// Mutably borrow the value for one pass.
    pub fn get_mut(&mut self, pass: Pass) -> &mut T {
        match pass {
            Pass::Spring => &mut self.spring,
            Pass::Summer => &mut self.summer,
            Pass::Sky => &mut self.sky,
        }
    }
}

/// One sampled light direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction {
    /// Unit vector from the ground toward the light source, (east, north, up).
    pub dir: [f64; 3],
    /// Share of the pass's incident light, mol PAR per m² of ground over the pass period.
    pub weight: f64,
    /// Pass this direction belongs to.
    pub pass: Pass,
}

/// Registry default for [`LightConfig::ray_m`] (registry row `light_ray_m`).
pub const RAY_M_DEFAULT: f64 = 0.25;
/// Registry default for [`LightConfig::voxel_m`] (registry row `voxel_m`).
pub const VOXEL_M_DEFAULT: f64 = 0.5;

/// Light configuration shared by all models. Numerical settings, not physics
/// (PLAN_V4 category 5). Both spacings are recorded in the manifest's resolution field.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightConfig {
    /// Floor grid cell size, m (1.0 in tests).
    pub floor_cell_m: f64,
    /// Ray spacing, m. Registry row `light_ray_m`, default [`RAY_M_DEFAULT`].
    pub ray_m: f64,
    /// Voxel size, m, read by C1 only. Registry row `voxel_m`, default
    /// [`VOXEL_M_DEFAULT`]. `None` means no voxel grid is configured.
    pub voxel_m: Option<f64>,
    /// True when rays wrap at the block edge (torus, SPEC §12 item 9).
    pub torus: bool,
}

impl LightConfig {
    /// A configuration with the registry defaults for ray and voxel spacing.
    pub fn with_defaults(floor_cell_m: f64, torus: bool) -> Self {
        LightConfig {
            floor_cell_m,
            ray_m: RAY_M_DEFAULT,
            voxel_m: Some(VOXEL_M_DEFAULT),
            torus,
        }
    }
}

/// Ground light on a square grid, per pass, in mol PAR per m² of ground over the pass period.
#[derive(Clone, Debug, PartialEq)]
pub struct FloorGrid {
    /// Cell size, m.
    pub cell_m: f64,
    /// Cells per side. Covered side length is `n * cell_m`.
    pub n: usize,
    /// Row-major values, `index = iy * n + ix`, length `n * n`, per pass.
    pub values: PerPass<Vec<f64>>,
}

impl FloorGrid {
    /// A zero-filled grid covering `side_m` with cells of `cell_m`.
    /// Panics unless the side is an exact multiple of `cell_m` (tolerance 1e-9 cells).
    pub fn new(side_m: f64, cell_m: f64) -> Self {
        assert!(side_m > 0.0 && cell_m > 0.0, "side and cell size must be > 0");
        let ratio = side_m / cell_m;
        assert!(
            (ratio - ratio.round()).abs() < 1e-9 && ratio.round() >= 1.0,
            "block side {side_m} m must be an exact multiple of cell size {cell_m} m"
        );
        let n = ratio.round() as usize;
        let zeros = vec![0.0; n * n];
        FloorGrid {
            cell_m,
            n,
            values: PerPass {
                spring: zeros.clone(),
                summer: zeros.clone(),
                sky: zeros,
            },
        }
    }

    /// Covered area, m² (`(n · cell_m)²`).
    pub fn area_m2(&self) -> f64 {
        let side = self.n as f64 * self.cell_m;
        side * side
    }

    /// Value of one pass at block coordinates (x, y), m.
    ///
    /// Nearest cell. Coordinates wrap modulo the covered side (torus), so any
    /// finite x and y are valid.
    pub fn sample(&self, x_m: f64, y_m: f64, pass: Pass) -> f64 {
        let side = self.n as f64 * self.cell_m;
        let ix = ((x_m.rem_euclid(side) / self.cell_m).floor() as usize).min(self.n - 1);
        let iy = ((y_m.rem_euclid(side) / self.cell_m).floor() as usize).min(self.n - 1);
        let idx = iy * self.n + ix;
        match pass {
            Pass::Spring => self.values.spring[idx],
            Pass::Summer => self.values.summer[idx],
            Pass::Sky => self.values.sky[idx],
        }
    }
}

/// Output of one light computation.
#[derive(Clone, Debug, PartialEq)]
pub struct LightResult {
    /// Number of trees, in `stand.trees` order.
    pub n_trees: usize,
    /// Start index in `absorbed` for each tree, length `n_trees + 1`. Tree `t`
    /// owns `offsets[t]..offsets[t + 1]`, one entry per crown cell, so trees with
    /// different cell counts (hemlock 4, deciduous 12) can share a stand.
    pub offsets: Vec<usize>,
    /// Absolute mol PAR absorbed per pass, per tree cell (not per m²). Index = `offsets[tree] + cell`.
    pub absorbed: PerPass<Vec<f64>>,
    /// Inward boundary flux into each tree cell per pass, absolute mol PAR per pass,
    /// per tree cell (same indexing as `absorbed`). For each ray, it sums the flux at
    /// every point where the ray enters the cell, across separate crossings.
    /// Producers that set `absorbed` must set this too. A real light model fills it
    /// with the light crossing into the cell; [`OpenSky`] has no crowns and sets
    /// zeros. Used by [`LightResult::check_cells`]. It is not part of the energy
    /// identity.
    pub entering: PerPass<Vec<f64>>,
    /// Ground light per pass.
    pub floor: FloorGrid,
    /// Incident light per pass, mol PAR per m² of ground (sum of direction weights).
    pub incident: PerPass<f64>,
    /// Light reaching the ground per pass, absolute mol PAR per pass, per block
    /// (floor values × cell area).
    pub transmitted: PerPass<f64>,
}

impl LightResult {
    /// Per-pass energy residual in mol: Σ absorbed + transmitted − incident × area.
    /// Zero (to numerical tolerance) when the model closes energy.
    pub fn energy_residual(&self) -> PerPass<f64> {
        let area = self.floor.area_m2();
        let closure = |pass: Pass| {
            let absorbed: f64 = self.absorbed.get(pass).iter().sum();
            absorbed + self.transmitted.get(pass) - self.incident.get(pass) * area
        };
        PerPass {
            spring: closure(Pass::Spring),
            summer: closure(Pass::Summer),
            sky: closure(Pass::Sky),
        }
    }

    /// Per-cell consistency of `entering` and `absorbed`, for every pass:
    /// - both vectors have length `offsets[n_trees]`;
    /// - every value is finite and non-negative;
    /// - each cell absorbs no more than enters it (`absorbed ≤ entering`, with
    ///   relative tolerance 1e-9 and absolute tolerance 1e-12 mol PAR·m²).
    ///
    /// Returns the first violation as a message. This does not touch the energy
    /// identity, which is checked by [`LightResult::energy_residual`].
    pub fn check_cells(&self) -> Result<(), String> {
        let len = *self.offsets.last().unwrap_or(&0);
        for pass in Pass::ALL {
            let name = format!("{pass:?}");
            let absorbed = self.absorbed.get(pass);
            let entering = self.entering.get(pass);
            if absorbed.len() != len || entering.len() != len {
                return Err(format!(
                    "{name}: absorbed has {} and entering {} values, expected {len}",
                    absorbed.len(),
                    entering.len()
                ));
            }
            for (i, (&a, &e)) in absorbed.iter().zip(entering.iter()).enumerate() {
                if !(a.is_finite() && e.is_finite()) || a < 0.0 || e < 0.0 {
                    return Err(format!("{name} cell {i}: absorbed {a} or entering {e} not finite or negative"));
                }
                if a > e * (1.0 + 1e-9) + 1e-12 {
                    return Err(format!("{name} cell {i}: absorbed {a} exceeds entering {e}"));
                }
            }
        }
        Ok(())
    }
}

/// A light model. Implementations must close energy per pass (see module docs).
pub trait LightModel {
    /// Compute absorbed light per tree-cell and floor light for `dirs` over `stand`.
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult;

    /// As [`compute`](Self::compute), on `threads` workers. The result must not depend
    /// on `threads`. Models without a parallel path run serially.
    fn compute_threads(
        &self,
        stand: &Stand,
        dirs: &[Direction],
        cfg: &LightConfig,
        threads: usize,
    ) -> LightResult {
        let _ = threads;
        self.compute(stand, dirs, cfg)
    }
}

/// Sum of direction weights per pass.
pub fn incident_per_pass(dirs: &[Direction]) -> PerPass<f64> {
    let mut out = PerPass {
        spring: 0.0,
        summer: 0.0,
        sky: 0.0,
    };
    for d in dirs {
        match d.pass {
            Pass::Spring => out.spring += d.weight,
            Pass::Summer => out.summer += d.weight,
            Pass::Sky => out.sky += d.weight,
        }
    }
    out
}

/// Directions per summation block. Every engine adds its per-direction contributions
/// in blocks of this many directions, in order, so the bytes of a result do not depend
/// on the thread count (cached fit runs stay valid when threads are added later).
pub const DIR_BLOCK: usize = 16;

/// Sum `per_dir` over `dirs` in blocks of [`DIR_BLOCK`]. Each block fills its own
/// partial from `zero()`, and the partials are added to the total in block order.
pub fn blocked_sum<A>(
    dirs: &[Direction],
    zero: impl Fn() -> A,
    mut per_dir: impl FnMut(&mut A, &Direction),
    add: impl Fn(&mut A, &A),
) -> A {
    let mut total = zero();
    for block in dirs.chunks(DIR_BLOCK) {
        let mut part = zero();
        for d in block {
            per_dir(&mut part, d);
        }
        add(&mut total, &part);
    }
    total
}

/// Run a model over the directions on `threads` workers.
///
/// The directions are cut into blocks of `block_override` directions, or of
/// [`DIR_BLOCK`] by default. The block size does not depend on `threads`, and block
/// results are added in block order (see [`ordered_fold`]), so the bytes of the result
/// are the same for any thread count. Every field is linear in the direction weights.
pub fn compute_chunked<M: LightModel + Sync>(
    model: &M,
    stand: &crate::state::Stand,
    dirs: &[Direction],
    cfg: &LightConfig,
    threads: usize,
    block_override: Option<usize>,
) -> LightResult {
    let block = block_override.unwrap_or(DIR_BLOCK).max(1);
    let blocks: Vec<&[Direction]> = dirs.chunks(block).collect();
    ordered_fold(blocks.len(), threads, |b| model.compute(stand, blocks[b], cfg), add_results)
        .expect("at least one direction")
}

/// Evaluate `work(0..n)` on `threads` workers and combine the results in index order.
///
/// Workers take indices from a shared counter. A finished result waits until every
/// lower index has been combined, so `combine(combine(r0, r1), r2) …` is always applied
/// in the same order whatever the thread count. Returns `None` when `n` is zero. With
/// one thread the work runs on the calling thread, with no spawning.
pub fn ordered_fold<T: Send>(
    n: usize,
    threads: usize,
    work: impl Fn(usize) -> T + Sync,
    combine: impl Fn(T, T) -> T + Sync,
) -> Option<T> {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Mutex;

    if n == 0 {
        return None;
    }
    let threads = threads.clamp(1, n);
    if threads == 1 {
        let mut acc: Option<T> = None;
        for i in 0..n {
            let r = work(i);
            acc = Some(match acc {
                None => r,
                Some(a) => combine(a, r),
            });
        }
        return acc;
    }

    /// Running ordered combination of the results so far.
    struct Ordered<T> {
        next_to_add: usize,
        acc: Option<T>,
        pending: BTreeMap<usize, T>,
    }

    let next = AtomicUsize::new(0);
    let state = Mutex::new(Ordered {
        next_to_add: 0,
        acc: None,
        pending: BTreeMap::new(),
    });
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let i = next.fetch_add(1, Ordering::Relaxed);
                if i >= n {
                    break;
                }
                let res = work(i);
                let mut guard = state.lock().expect("ordered fold lock");
                let st = &mut *guard;
                st.pending.insert(i, res);
                while let Some(r) = st.pending.remove(&st.next_to_add) {
                    st.acc = Some(match st.acc.take() {
                        None => r,
                        Some(a) => combine(a, r),
                    });
                    st.next_to_add += 1;
                }
            });
        }
    });
    state.into_inner().expect("ordered fold lock").acc
}

/// Sum two results computed over disjoint direction sets. Every field is linear in
/// the direction weights, so the sum is the result for the union.
fn add_results(mut a: LightResult, b: LightResult) -> LightResult {
    fn add_vec(a: &mut [f64], b: &[f64]) {
        for (x, y) in a.iter_mut().zip(b) {
            *x += y;
        }
    }
    add_vec(&mut a.absorbed.spring, &b.absorbed.spring);
    add_vec(&mut a.absorbed.summer, &b.absorbed.summer);
    add_vec(&mut a.absorbed.sky, &b.absorbed.sky);
    add_vec(&mut a.entering.spring, &b.entering.spring);
    add_vec(&mut a.entering.summer, &b.entering.summer);
    add_vec(&mut a.entering.sky, &b.entering.sky);
    add_vec(&mut a.floor.values.spring, &b.floor.values.spring);
    add_vec(&mut a.floor.values.summer, &b.floor.values.summer);
    add_vec(&mut a.floor.values.sky, &b.floor.values.sky);
    a.incident.spring += b.incident.spring;
    a.incident.summer += b.incident.summer;
    a.incident.sky += b.incident.sky;
    a.transmitted.spring += b.transmitted.spring;
    a.transmitted.summer += b.transmitted.summer;
    a.transmitted.sky += b.transmitted.sky;
    a
}

/// Per-direction sums of one engine: floor light per pass, and absorbed and entering
/// per tree cell per pass.
#[derive(Clone, Debug)]
pub struct Sums {
    pub floor: PerPass<Vec<f64>>,
    pub absorbed: PerPass<Vec<f64>>,
    pub entering: PerPass<Vec<f64>>,
}

impl Sums {
    /// Zeroed sums for a floor of `n_floor` cells and `n_cells` tree cells.
    pub fn zeros(n_floor: usize, n_cells: usize) -> Self {
        Sums {
            floor: PerPass {
                spring: vec![0.0; n_floor],
                summer: vec![0.0; n_floor],
                sky: vec![0.0; n_floor],
            },
            absorbed: PerPass {
                spring: vec![0.0; n_cells],
                summer: vec![0.0; n_cells],
                sky: vec![0.0; n_cells],
            },
            entering: PerPass {
                spring: vec![0.0; n_cells],
                summer: vec![0.0; n_cells],
                sky: vec![0.0; n_cells],
            },
        }
    }

    /// Add another block's sums into this one, element by element.
    pub fn add(&mut self, other: &Sums) {
        for (a, b) in [
            (&mut self.floor.spring, &other.floor.spring),
            (&mut self.floor.summer, &other.floor.summer),
            (&mut self.floor.sky, &other.floor.sky),
            (&mut self.absorbed.spring, &other.absorbed.spring),
            (&mut self.absorbed.summer, &other.absorbed.summer),
            (&mut self.absorbed.sky, &other.absorbed.sky),
            (&mut self.entering.spring, &other.entering.spring),
            (&mut self.entering.summer, &other.entering.summer),
            (&mut self.entering.sky, &other.entering.sky),
        ] {
            for (x, y) in a.iter_mut().zip(b) {
                *x += y;
            }
        }
    }

    /// Length of the flat form of sums for `n_floor` floor cells and `n_cells` tree cells.
    pub fn flat_len(n_floor: usize, n_cells: usize) -> usize {
        3 * n_floor + 6 * n_cells
    }

    /// The sums as one flat vector, in the order floor.spring, floor.summer, floor.sky,
    /// absorbed.spring, absorbed.summer, absorbed.sky, entering.spring, entering.summer,
    /// entering.sky. Each vector is in index order.
    pub fn to_flat(&self) -> Vec<f64> {
        let mut out = Vec::with_capacity(Self::flat_len(self.floor.spring.len(), self.absorbed.spring.len()));
        for v in [
            &self.floor.spring,
            &self.floor.summer,
            &self.floor.sky,
            &self.absorbed.spring,
            &self.absorbed.summer,
            &self.absorbed.sky,
            &self.entering.spring,
            &self.entering.summer,
            &self.entering.sky,
        ] {
            out.extend_from_slice(v);
        }
        out
    }

    /// The exact inverse of [`Sums::to_flat`] for a floor of `n_floor` cells and
    /// `n_cells` tree cells. Panics unless `flat` has [`Sums::flat_len`] values.
    pub fn from_flat(n_floor: usize, n_cells: usize, flat: &[f64]) -> Sums {
        assert_eq!(
            flat.len(),
            Self::flat_len(n_floor, n_cells),
            "flat sums have {} values, expected {}",
            flat.len(),
            Self::flat_len(n_floor, n_cells)
        );
        let mut pos = 0;
        let mut take = |n: usize| {
            let v = flat[pos..pos + n].to_vec();
            pos += n;
            v
        };
        Sums {
            floor: PerPass { spring: take(n_floor), summer: take(n_floor), sky: take(n_floor) },
            absorbed: PerPass { spring: take(n_cells), summer: take(n_cells), sky: take(n_cells) },
            entering: PerPass { spring: take(n_cells), summer: take(n_cells), sky: take(n_cells) },
        }
    }
}

/// Start index of each tree's cells in the absorbed arrays, length `n + 1`.
pub fn cell_offsets(trees: &[crate::state::Tree]) -> Vec<usize> {
    let mut out = Vec::with_capacity(trees.len() + 1);
    out.push(0);
    for t in trees {
        let last = *out.last().unwrap();
        out.push(last + t.cells.n_cells());
    }
    out
}

/// Stub model: no crowns absorb light, so the floor receives all incident light.
/// It exists to exercise the interface and the energy identity.
#[derive(Clone, Copy, Debug, Default)]
pub struct OpenSky;

impl LightModel for OpenSky {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        let incident = incident_per_pass(dirs);
        let mut floor = FloorGrid::new(stand.site.block_side_m, cfg.floor_cell_m);
        floor.values = PerPass {
            spring: vec![incident.spring; floor.n * floor.n],
            summer: vec![incident.summer; floor.n * floor.n],
            sky: vec![incident.sky; floor.n * floor.n],
        };
        let transmitted = PerPass {
            spring: incident.spring * floor.area_m2(),
            summer: incident.summer * floor.area_m2(),
            sky: incident.sky * floor.area_m2(),
        };
        let offsets = cell_offsets(&stand.trees);
        let len = *offsets.last().unwrap_or(&0);
        LightResult {
            n_trees: stand.trees.len(),
            offsets,
            absorbed: PerPass {
                spring: vec![0.0; len],
                summer: vec![0.0; len],
                sky: vec![0.0; len],
            },
            // No crowns, so no light enters any cell.
            entering: PerPass {
                spring: vec![0.0; len],
                summer: vec![0.0; len],
                sky: vec![0.0; len],
            },
            floor,
            incident,
            transmitted,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::{Site, Stand};

    #[test]
    fn light_config_defaults_match_registry_rows() {
        let cfg = LightConfig::with_defaults(1.0, true);
        assert_eq!(cfg.ray_m, 0.25);
        assert_eq!(cfg.voxel_m, Some(0.5));
        assert_eq!(cfg.floor_cell_m, 1.0);
        assert!(cfg.torus);
        // Spacings are carried by the struct and can be overridden per run.
        let tuned = LightConfig { ray_m: 0.5, voxel_m: None, ..cfg };
        assert_eq!(tuned.ray_m, 0.5);
        assert_eq!(tuned.voxel_m, None);
        assert_eq!(tuned.floor_cell_m, cfg.floor_cell_m);
    }

    #[test]
    fn open_sky_closes_energy_and_sums_passes() {
        let stand = Stand::empty(Site::default_ne(), 2000);
        let dirs = [
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, 0.0, 1.0], weight: 2.0, pass: Pass::Summer },
        ];
        let cfg = LightConfig::with_defaults(1.0, true);
        let res = OpenSky.compute(&stand, &dirs, &cfg);
        assert!((res.incident.spring - 0.5).abs() < 1e-12);
        assert!((res.incident.summer - 2.0).abs() < 1e-12);
        assert_eq!(res.incident.sky, 0.0);
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
    }

    /// A stand with one deciduous tree (12 cells) and one hemlock (4 cells).
    fn mixed_stand() -> Stand {
        use crate::species::Species;
        use crate::state::{CrownCells, Tree};
        let mk = |id: u32, species: Species| {
            let cells = CrownCells::for_species(species);
            let n = cells.n_cells();
            Tree {
                id,
                species,
                x_m: 10.0 + id as f64,
                y_m: 20.0,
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
                lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
                npp_history_g_c: Vec::new(),
            }
        };
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees = vec![mk(1, Species::SugarMaple), mk(2, Species::EasternHemlock)];
        stand
    }

    fn sky_dirs() -> [Direction; 1] {
        [Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Sky }]
    }

    #[test]
    fn open_sky_entering_is_zero_and_checks_pass() {
        let stand = mixed_stand();
        let cfg = LightConfig::with_defaults(1.0, true);
        let res = OpenSky.compute(&stand, &sky_dirs(), &cfg);
        assert_eq!(res.offsets, vec![0, 12, 16]);
        for pass in Pass::ALL {
            assert_eq!(res.entering.get(pass).len(), 16);
            assert!(res.entering.get(pass).iter().all(|&v| v == 0.0));
        }
        assert_eq!(res.check_cells(), Ok(()));
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
    }

    #[test]
    fn check_cells_rejects_bad_lengths_negatives_and_over_absorption() {
        let stand = mixed_stand();
        let cfg = LightConfig::with_defaults(1.0, true);
        let base = OpenSky.compute(&stand, &sky_dirs(), &cfg);

        // Wrong length on one pass.
        let mut bad = base.clone();
        bad.entering.summer.pop();
        assert!(bad.check_cells().unwrap_err().contains("Summer"));

        // Negative entering.
        let mut bad = base.clone();
        bad.entering.sky[3] = -0.1;
        assert!(bad.check_cells().unwrap_err().contains("cell 3"));

        // Absorbed above what enters the cell.
        let mut bad = base.clone();
        bad.entering.spring[5] = 1.0;
        bad.absorbed.spring[5] = 1.5;
        let msg = bad.check_cells().unwrap_err();
        assert!(msg.contains("exceeds"), "{msg}");

        // Absorbed equal to entering is fine.
        let mut ok = base.clone();
        ok.entering.spring[5] = 1.0;
        ok.absorbed.spring[5] = 1.0;
        assert_eq!(ok.check_cells(), Ok(()));
    }

    #[test]
    fn check_cells_does_not_change_energy_identity() {
        let stand = mixed_stand();
        let cfg = LightConfig::with_defaults(1.0, true);
        let mut res = OpenSky.compute(&stand, &sky_dirs(), &cfg);
        res.entering.sky[0] = 0.3;
        res.absorbed.sky[0] = 0.2;
        // Entering does not enter the residual; only absorbed + transmitted does.
        let r = res.energy_residual();
        assert!((r.sky - (0.2 - res.incident.sky * res.floor.area_m2() + res.transmitted.sky)).abs() < 1e-12);
    }

    #[test]
    #[should_panic(expected = "exact multiple")]
    fn floor_rejects_side_not_multiple_of_cell() {
        let _ = FloorGrid::new(60.0, 0.7);
    }

    #[test]
    fn floor_sample_wraps_torus() {
        let mut g = FloorGrid::new(60.0, 1.0);
        g.values.summer[3 * 60 + 5] = 0.42; // ix = 5, iy = 3
        assert_eq!(g.sample(5.5, 3.5, Pass::Summer), 0.42);
        assert_eq!(g.sample(5.5 + 60.0, 3.5 - 60.0, Pass::Summer), 0.42);
        assert_eq!(g.sample(5.5, 3.5, Pass::Spring), 0.0);
    }
}
