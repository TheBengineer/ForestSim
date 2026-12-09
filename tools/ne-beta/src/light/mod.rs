//! Frozen light interface (T03). Models T12, T14, T15 and T16 implement
//! [`LightModel`]; wave 1 provides only the types and a stub.
//!
//! Units and identity:
//! - A [`Direction`] weight is FSE per m² of ground. A pass's weights sum to
//!   its incident light, [`LightResult::incident`].
//! - Absorbed light is FSE·m² per pass (SPEC §12 item 2 segment absorption,
//!   summed over crown cells).
//! - Energy identity, per pass: Σ absorbed + transmitted = incident × area,
//!   where `transmitted` is the sum of floor values × floor cell area and
//!   `area` is `FloorGrid::area_m2()`.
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
//! let cfg = LightConfig { floor_cell_m: 1.0, torus: true };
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
}

/// One sampled light direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Direction {
    /// Unit vector from the ground toward the light source, (east, north, up).
    pub dir: [f64; 3],
    /// Share of the pass's incident light, FSE per m² of ground.
    pub weight: f64,
    /// Pass this direction belongs to.
    pub pass: Pass,
}

/// Light configuration shared by all models.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LightConfig {
    /// Floor grid cell size, m (1.0 in tests).
    pub floor_cell_m: f64,
    /// True when rays wrap at the block edge (torus, SPEC §12 item 9).
    pub torus: bool,
}

/// Ground light on a square grid, per pass, in FSE per m² of ground.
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
    /// Absorbed FSE·m² per pass. Index = `offsets[tree] + cell`.
    pub absorbed: PerPass<Vec<f64>>,
    /// Ground light per pass.
    pub floor: FloorGrid,
    /// Incident light per pass, FSE per m² of ground (sum of direction weights).
    pub incident: PerPass<f64>,
    /// Light reaching the ground per pass, FSE·m² (floor values × cell area).
    pub transmitted: PerPass<f64>,
}

impl LightResult {
    /// Per-pass energy residual: Σ absorbed + transmitted − incident × area.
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
}

/// A light model. Implementations must close energy per pass (see module docs).
pub trait LightModel {
    /// Compute absorbed light per tree-cell and floor light for `dirs` over `stand`.
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult;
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
    fn open_sky_closes_energy_and_sums_passes() {
        let stand = Stand::empty(Site::default_ne(), 2000);
        let dirs = [
            Direction { dir: [0.0, 0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, -0.7, 0.7], weight: 0.25, pass: Pass::Spring },
            Direction { dir: [0.0, 0.0, 1.0], weight: 2.0, pass: Pass::Summer },
        ];
        let cfg = LightConfig { floor_cell_m: 1.0, torus: true };
        let res = OpenSky.compute(&stand, &dirs, &cfg);
        assert!((res.incident.spring - 0.5).abs() < 1e-12);
        assert!((res.incident.summer - 2.0).abs() < 1e-12);
        assert_eq!(res.incident.sky, 0.0);
        let r = res.energy_residual();
        assert!(r.spring.abs() < 1e-9 && r.summer.abs() < 1e-9 && r.sky.abs() < 1e-9);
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
