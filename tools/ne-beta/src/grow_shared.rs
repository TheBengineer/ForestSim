//! Shared voxels, phase 1b (`ne_beta::grow_shared`). A new light and growth mode next
//! to the single-owner model in [`crate::grow`], which is left unchanged as the baseline.
//!
//! A voxel may hold several occupants (trees), each with its own leaf area. Per voxel
//! and pass:
//!
//! - Voxel leaf area `L_tot = Σ L_i`. Voxel LAI is `L_tot / v²` (m² of leaf per m² of
//!   voxel floor). Voxel absorbed light is `E · v² · (1 − e^{−τ})` with
//!   `τ = ½ Ω L_tot / v² · c`, where `E` is the light entering from outside the voxel and
//!   `c = 1 / |d_z|` is the chord factor: the path of a ray for unit direction `d` through
//!   a horizontal layer of thickness `v`, in voxel lengths (`c = 1` for vertical light).
//!   The layer is filled with neighbouring voxels, so a ray does not leave it sideways.
//!   The ray march removes light over the same path lengths, so what the voxel absorbs is
//!   what the rays lose crossing it.
//! - Occupant `i` gets `A_i = A_tot · L_i / L_tot`. A voxel with `L_tot ≤ 1e-12` m² gives
//!   zero light to everyone (no division).
//! - Gross carbon per occupant is `cell_assimilation(A_i, L_i)`, which is `L_i · P(q)`
//!   with `q = A_tot / L_tot` the same for every occupant.
//!
//! Leaves change in quanta `dq` (one seedling leaf volume, `lad_seed · v³`), at most one
//! per occupant per year. Every occupant of a voxel shares the voxel's own marginal
//! return (the difference of two voxel paybacks at the start-of-year total, with the
//! lagged entering light, an EMA as in `grow.rs`). There is no transfer term: a tree's
//! share of the voxel light is not differentiated with respect to other trees' leaf.
//! Alone in its voxel a tree gets the single-owner marginal, bitwise. An occupant adds a
//! quantum when that return is at least `c_br · dq + add_margin`, and drops its last
//! quantum when it falls below `−keep_margin`. Adds are ranked by return and taken
//! within each tree's carbon budget and the voxel's packing limit. Decisions use the
//! start-of-year state (Jacobi). The crowding factor `eps` (see [`CrowdParams`]) scales
//! a super-dense voxel's gross assimilation.
//!
//! Growth: each tree may claim a free voxel, or one occupied by other trees, that is
//! face-adjacent to one of its occupied voxels. The score is the payback of a seedling
//! leaf quantum with the light share it would get, minus the two reach costs of
//! `grow.rs`, measured from that tree's trunk. Candidates are taken in order of score
//! (ties by voxel id, then tree id) within each tree's carbon budget. Several trees may
//! claim one voxel in a year, up to [`MAX_OCCUPANTS`] and the leaf cap.
//!
//! Safety limits: leaf area per voxel is capped at `LAD_MAX_M2_M3 · v³` (refused adds are
//! counted in `lad_cap_hits`, a tripwire), the packing limit `crowd.lad_pack_m2_m3` refuses
//! adds past it (counted in `pack_refusals`), and a voxel holds at most [`MAX_OCCUPANTS`] trees.
//!
//! Units: SI. Light is mol PAR per m² of ground over the pass period. Carbon is g C.
//! Leaf area is m². Lengths are m. Only the summer and sky passes carry light (the
//! deciduous spring pass is zero, as in `grow.rs`).

use std::collections::{BTreeMap, BTreeSet};

use crate::alloc::{self, HdSpec};
use crate::carbon::{self, CarbonEnv, CarbonParams};
use crate::grow::{CarbonLedger, GrowConfig};
use crate::leaf::LeafParams;
use crate::light::directions::{sky_pass, summer_pass};
use crate::light::{Direction, Pass, PerPass};
use crate::params::Params;

/// Registry rows of the crowding penalty and the leaf economy (all `tuned`, all
/// placeholders until fitted). Defaults are the code values.
pub const PARAM_CROWD_LAD_PACK: &str = "crowd_lad_pack_m2_m3";
pub const PARAM_CROWD_EPS_MAX: &str = "crowd_eps_penalty_max";
pub const PARAM_CROWD_EPS_HALF: &str = "crowd_eps_half_m2_m3";
pub const PARAM_LEAF_ADD_MARGIN: &str = "leaf_add_margin_g_c";

/// Crowding and leaf-economy parameters of the shared-voxel model. `[ph]` throughout.
///
/// The crowding penalty is zero at or below the packing limit `lad_pack_m2_m3`. Above
/// it, a voxel's gross assimilation is multiplied by `eps = 1 − pen_max · s / (s + half)`
/// with `s = LAD − lad_pack` (a saturating response: it approaches `1 − pen_max` for very
/// dense voxels). Adds that would take a voxel above the packing limit are refused and
/// counted. The default limit 6 lies below the tripwire [`LAD_MAX_M2_M3`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrowdParams {
    /// Packing limit on leaf area density, m² m⁻³. PLACEHOLDER 6.0.
    pub lad_pack_m2_m3: f64,
    /// Largest fractional loss of gross assimilation in a super-dense voxel. PLACEHOLDER 0.3.
    pub eps_penalty_max: f64,
    /// Excess density (m² m⁻³ above the packing limit) at which half the largest penalty
    /// applies. PLACEHOLDER 1.0.
    pub eps_half_m2_m3: f64,
    /// Margin added to the carrying cost before a tree adds a quantum, g C. A tree adds
    /// when its marginal return is at least `branch cost + margin`. PLACEHOLDER 0.0
    /// (the code rule before this row existed).
    pub add_margin_g_c: f64,
}

impl Default for CrowdParams {
    fn default() -> Self {
        CrowdParams { lad_pack_m2_m3: 6.0, eps_penalty_max: 0.3, eps_half_m2_m3: 1.0, add_margin_g_c: 0.0 }
    }
}

impl CrowdParams {
    /// Read the four registry rows; a missing row keeps its default.
    pub fn from_params(params: &Params) -> Result<CrowdParams, String> {
        let d = CrowdParams::default();
        let c = CrowdParams {
            lad_pack_m2_m3: params.value_or(PARAM_CROWD_LAD_PACK, d.lad_pack_m2_m3)?,
            eps_penalty_max: params.value_or(PARAM_CROWD_EPS_MAX, d.eps_penalty_max)?,
            eps_half_m2_m3: params.value_or(PARAM_CROWD_EPS_HALF, d.eps_half_m2_m3)?,
            add_margin_g_c: params.value_or(PARAM_LEAF_ADD_MARGIN, d.add_margin_g_c)?,
        };
        if !(c.lad_pack_m2_m3.is_finite() && c.lad_pack_m2_m3 > 0.0) {
            return Err(format!("{PARAM_CROWD_LAD_PACK} must be finite and > 0"));
        }
        if !(c.eps_penalty_max.is_finite() && (0.0..1.0).contains(&c.eps_penalty_max)) {
            return Err(format!("{PARAM_CROWD_EPS_MAX} must lie in [0, 1)"));
        }
        if !(c.eps_half_m2_m3.is_finite() && c.eps_half_m2_m3 > 0.0) {
            return Err(format!("{PARAM_CROWD_EPS_HALF} must be finite and > 0"));
        }
        if !c.add_margin_g_c.is_finite() {
            return Err(format!("{PARAM_LEAF_ADD_MARGIN} must be finite"));
        }
        Ok(c)
    }

    /// Crowding factor `eps` for a voxel of leaf area density `lad` (m² m⁻³). Exactly 1
    /// at or below the packing limit.
    pub fn eps(&self, lad: f64) -> f64 {
        let s = lad - self.lad_pack_m2_m3;
        if s > 0.0 {
            1.0 - self.eps_penalty_max * s / (s + self.eps_half_m2_m3)
        } else {
            1.0
        }
    }
}

/// Safety cap on leaf area density in a voxel, m² m⁻³. Adds beyond it are refused and
/// counted. A normal run never reaches it.
pub const LAD_MAX_M2_M3: f64 = 8.0;

/// Most occupants (trees) one voxel may hold.
pub const MAX_OCCUPANTS: usize = 16;

/// Leaf area below this counts as none, m². Guards every division by `L_tot`.
pub const LEAF_EPS_M2: f64 = 1e-12;

/// Stop a ray once its optical depth passes this value (as in `grow.rs`).
const TAU_CAP: f64 = 30.0;

/// Smallest height gap used in the height reach term, m (as in `grow.rs`).

const NEIGHBOURS: [(i64, i64, i64); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

/// Absorbed light of a voxel with leaf area `leaf_total_m2` for one pass, mol PAR per
/// pass, for light that comes straight down (chord factor 1). Zero when the voxel has no
/// leaf or nothing enters. See [`absorbed_oblique`] for light from any direction.
pub fn absorbed_total(entering: f64, leaf_total_m2: f64, voxel_m: f64, clumping: f64) -> f64 {
    absorbed_oblique(entering, leaf_total_m2, voxel_m, clumping, 1.0)
}

/// Absorbed light of a voxel for one pass when the light has chord factor `chord` (the
/// path through a layer of thickness `v`, in voxel lengths; `1/|d_z|` for a unit
/// direction). `E · v² · (1 − exp(−½ Ω L/v² · chord))`. Zero when the voxel has no leaf
/// or nothing enters.
pub fn absorbed_oblique(entering: f64, leaf_total_m2: f64, voxel_m: f64, clumping: f64, chord: f64) -> f64 {
    if !(leaf_total_m2 > LEAF_EPS_M2) || !(entering > 0.0) {
        return 0.0;
    }
    let tau = clumping * leaf_total_m2 / (voxel_m * voxel_m) * chord;
    entering * voxel_m * voxel_m * (1.0 - (-tau).exp())
}

/// Split the absorbed light of one voxel and one pass between its occupants in
/// proportion to their leaf area. Returns `(A_tot, per-occupant A_i)`. The `A_i` sum to
/// `A_tot`. With zero total leaf area everything is zero.
pub fn share_absorbed(entering: f64, leaves: &[f64], voxel_m: f64, clumping: f64) -> (f64, Vec<f64>) {
    let total: f64 = leaves.iter().sum();
    let a_tot = absorbed_total(entering, total, voxel_m, clumping);
    let shares = leaves
        .iter()
        .map(|&l| if total > LEAF_EPS_M2 { a_tot * l / total } else { 0.0 })
        .collect();
    (a_tot, shares)
}

/// One occupant of a voxel.
#[derive(Clone, Debug, PartialEq)]
pub struct Occupant {
    /// Tree index (order of `add_tree`).
    pub tree: usize,
    /// This tree's leaf area in the voxel, m². 0 when the occupant is wood only.
    pub leaf_area_m2: f64,
}

/// A voxel that holds at least one occupant.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedVoxel {
    /// Occupants, sorted by tree index.
    pub occupants: Vec<Occupant>,
    /// EMA of the entering light, summer pass (per m² of ground).
    pub lag_summer: f64,
    /// EMA of the entering light, sky pass (per m² of ground).
    pub lag_sky: f64,
    /// Set on a voxel created by `add_tree` and not yet stepped. Its lag is then set to
    /// the first year's entering light instead of averaged.
    fresh: bool,
}

impl SharedVoxel {
    /// Total leaf area of the occupants, m².
    pub fn leaf_total(&self) -> f64 {
        self.occupants.iter().map(|o| o.leaf_area_m2).sum()
    }
}

/// One tree in the shared grid. Its carbon pools are its own.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedTree {
    /// Trunk column (ix, iy), set by the seedling voxel.
    pub trunk: (usize, usize),
    /// Reserve carbon, g C.
    pub reserve_g_c: f64,
    /// Stem carbon, g C.
    pub stem_g_c: f64,
    /// Reserve + stem + foliage carbon at the end of the last year, g C.
    pool_g_c: f64,
}

/// Summary of one tree in one year.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeReport {
    /// Tree index.
    pub tree: usize,
    /// Top of the tree's occupied voxels, m.
    pub height_m: f64,
    /// DBH from height at the species H:D, cm.
    pub dbh_cm: f64,
    /// Voxels the tree occupies, leafy or wood.
    pub owned: usize,
    /// Occupied voxels where the tree has leaves.
    pub leafy: usize,
    /// The tree's leaf area, m², at the end of the year.
    pub leaf_area_m2: f64,
    /// Crown radius from its leafy voxels, m (farthest leafy voxel centre from the
    /// trunk, plus half a voxel). 0 when leafless.
    pub crown_radius_m: f64,
    /// New voxels claimed this year.
    pub grown: usize,
    /// Leaf quanta added this year.
    pub added: usize,
    /// Leaf quanta dropped this year.
    pub dropped: usize,
    /// Absorbed light the tree received this year (sum of its shares), mol PAR.
    pub absorbed_mol: f64,
    /// Carbon ledger of the tree for the year. `residual_g_c` should be ~0.
    pub carbon: CarbonLedger,
}

/// Summary of one simulated year of the shared grid.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedYearReport {
    /// Year index, 1 for the first simulated year.
    pub year: u32,
    /// One entry per tree, in tree-index order.
    pub trees: Vec<TreeReport>,
    /// Voxels with two or more occupants at the start of the year.
    pub shared_voxels: usize,
    /// Most occupants in one voxel at the start of the year.
    pub max_occupants: usize,
    /// Largest voxel LAI at the start of the year, m² m⁻² (`L_tot / v²`).
    pub max_lai: f64,
    /// Largest relative error of `Σ A_i` against `A_tot` over all voxels this year.
    pub max_share_err: f64,
    /// Cumulative count of leaf adds refused by the `LAD_MAX_M2_M3` cap (tripwire).
    pub lad_cap_hits: u64,
    /// Cumulative count of leaf adds refused by the packing limit `crowd.lad_pack_m2_m3`.
    pub pack_refusals: u64,
}

/// Per-tree state of the grid, computed from the voxels.
#[derive(Clone, Copy, Debug, Default)]
struct Stat {
    height: f64,
    owned: usize,
    leafy: usize,
    leaf_area: f64,
    crown_r: f64,
}

/// Light entering one cell, per pass. `flux` is the sum over the directions. `chord` is
/// the flux-weighted mean chord factor, used where one number per pass is needed (the
/// lagged decision payback). `rays` keeps each direction's own (pass, flux, chord), which
/// the year's absorbed light is summed from, so the absorbed light is exact per direction.
struct Entering {
    flux: PerPass<f64>,
    chord: PerPass<f64>,
    rays: Vec<(Pass, f64, f64)>,
}

/// Light field for one year: extinction per voxel plus the ray bounds.
struct Light {
    k: Vec<f64>,
    n: usize,
    nz: usize,
    v: f64,
    top_z: f64,
    rb: f64,
    c0: usize,
}

impl Light {
    fn centre(&self, id: usize) -> [f64; 3] {
        let (ix, iy, iz) = decode(self.n, id);
        [(ix as f64 + 0.5) * self.v, (iy as f64 + 0.5) * self.v, (iz as f64 + 0.5) * self.v]
    }

    /// Light entering point `p` from the directions, per pass. The ray starts one voxel
    /// out, so a voxel's own leaves do not shade it (the `grow.rs` convention).
    fn entering(&self, p: [f64; 3], dirs: &[Direction]) -> Entering {
        let mut flux = PerPass { spring: 0.0, summer: 0.0, sky: 0.0 };
        let mut chord_sum = PerPass { spring: 0.0, summer: 0.0, sky: 0.0 };
        let mut rays = Vec::with_capacity(dirs.len());
        for d in dirs {
            let tau = self.optical_depth(p, d.dir);
            let val = d.weight * (-tau).exp();
            let chord = chord_factor(d.dir);
            match d.pass {
                Pass::Summer => {
                    flux.summer += val;
                    chord_sum.summer += chord * val;
                }
                Pass::Sky => {
                    flux.sky += val;
                    chord_sum.sky += chord * val;
                }
                Pass::Spring => continue,
            }
            if val > 0.0 {
                rays.push((d.pass, val, chord));
            }
        }
        let mean = |f: f64, c: f64| if f > 0.0 { c / f } else { 1.0 };
        let chord = PerPass {
            spring: 1.0,
            summer: mean(flux.summer, chord_sum.summer),
            sky: mean(flux.sky, chord_sum.sky),
        };
        Entering { flux, chord, rays }
    }

    /// Optical depth of the ray from `p` along `d`, summed over the cells it crosses. Each
    /// cell counts the exact length of the segment inside it (the ray is cut at every
    /// cell face), so a cell's share is its true path, not a fixed step count.
    fn optical_depth(&self, p: [f64; 3], d: [f64; 3]) -> f64 {
        let v = self.v;
        let n = self.n as i64;
        let nz = self.nz as i64;
        let cx = (self.c0 as f64 + 0.5) * v;
        let cy = (self.c0 as f64 + 0.5) * v;
        let rb = self.rb;
        let mut lo = f64::NEG_INFINITY;
        let mut hi = f64::INFINITY;
        if !clip(&mut lo, &mut hi, p[0], d[0], cx - rb, cx + rb)
            || !clip(&mut lo, &mut hi, p[1], d[1], cy - rb, cy + rb)
            || !clip(&mut lo, &mut hi, p[2], d[2], 0.0, self.top_z)
        {
            return 0.0;
        }
        let mut tau = 0.0;
        let mut s = lo.max(v);
        while s < hi {
            let next = next_face(p, d, s, v).min(hi);
            let mid = 0.5 * (s + next);
            let x = p[0] + d[0] * mid;
            let y = p[1] + d[1] * mid;
            let z = p[2] + d[2] * mid;
            let iz = (z / v).floor() as i64;
            if iz >= nz {
                break;
            }
            if iz >= 0 {
                let ix = (x / v).floor() as i64;
                let iy = (y / v).floor() as i64;
                let idx = (ix.rem_euclid(n) as usize) + self.n * ((iy.rem_euclid(n) as usize) + self.n * iz as usize);
                tau += self.k[idx] * (next - s);
                if tau > TAU_CAP {
                    break;
                }
            }
            s = next;
        }
        tau
    }
}

/// Path of a ray along unit direction `d` through a horizontal layer of thickness `v`,
/// in voxel lengths: `1 / |d_z|`. Equal to 1 for vertical light. A small floor keeps the
/// factor finite for a ray that runs flat.
fn chord_factor(d: [f64; 3]) -> f64 {
    1.0 / d[2].abs().max(1e-6)
}

/// Absorbed light of a voxel with leaf area `leaf_total_m2` for one pass, summed over the
/// directions of that pass: `Σ_d E_d · v² · (1 − exp(−½ Ω L/v² · c_d))`. Each direction
/// removes its own share, so the voxel takes exactly what the rays lose crossing it.
fn absorbed_rays(rays: &[(Pass, f64, f64)], pass: Pass, leaf_total_m2: f64, voxel_m: f64, clumping: f64) -> f64 {
    if !(leaf_total_m2 > LEAF_EPS_M2) {
        return 0.0;
    }
    let c = clumping * leaf_total_m2 / (voxel_m * voxel_m);
    let a: f64 = rays
        .iter()
        .filter(|(p, _, _)| *p == pass)
        .map(|&(_, e, chord)| e * (1.0 - (-c * chord).exp()))
        .sum();
    a * voxel_m * voxel_m
}

/// Ray distance `s' > s` at which `p + d·s'` next crosses a voxel face, for a grid of
/// spacing `v`. Axes with `d ≈ 0` never cross.
fn next_face(p: [f64; 3], d: [f64; 3], s: f64, v: f64) -> f64 {
    let mut best = f64::INFINITY;
    for i in 0..3 {
        if d[i].abs() < 1e-12 {
            continue;
        }
        let q = p[i] + d[i] * s;
        let face = if d[i] > 0.0 { ((q / v).floor() + 1.0) * v } else { ((q / v).ceil() - 1.0) * v };
        let mut s_face = (face - p[i]) / d[i];
        if s_face <= s + 1e-12 * v {
            s_face += v / d[i].abs();
        }
        best = best.min(s_face);
    }
    best
}

/// Economics shared by the leaf decisions and the growth score.
struct Econ {
    v: f64,
    omega: f64,
    cp: CarbonParams,
    env: CarbonEnv,
    lifespan: f64,
    maint: f64,
    build: f64,
}

impl Econ {
    /// Payback of a voxel holding `lt` m² of leaf in total, with the entering light `lag`
    /// (summer, sky) and the crowding factor `eps`. It is the same number for every
    /// occupant, so a tree's marginal return on a quantum is the difference of two voxel
    /// paybacks. Alone in the voxel (one tree) it is the single-owner payback, term for
    /// term.
    fn voxel_payback(&self, lag: (f64, f64), chord: (f64, f64), lt: f64, crowd: &CrowdParams) -> f64 {
        if !(lt > LEAF_EPS_M2) {
            return 0.0;
        }
        let a = absorbed_oblique(lag.0, lt, self.v, self.omega, chord.0)
            + absorbed_oblique(lag.1, lt, self.v, self.omega, chord.1);
        let share = a * lt / lt;
        let eps = crowd.eps(lt / (self.v * self.v * self.v));
        let gross = carbon::cell_assimilation(share, lt, Pass::Summer, &self.cp, &self.env) * eps;
        self.lifespan * (gross - lt * self.maint) - lt * self.build
    }
}

/// A grid of shared voxels with trees as occupants.
#[derive(Clone, Debug)]
pub struct SharedGrid {
    cfg: GrowConfig,
    n: usize,
    hd: f64,
    voxels: BTreeMap<usize, SharedVoxel>,
    trees: Vec<SharedTree>,
    year: u32,
    lad_cap_hits: u64,
    pack_refusals: u64,
}

impl SharedGrid {
    /// An empty grid. Add trees with [`SharedGrid::add_tree`] before stepping.
    pub fn new(cfg: GrowConfig) -> SharedGrid {
        let n = cfg.n();
        assert!(n >= 4, "torus must hold at least 4 voxels per side");
        assert!((n as f64 * cfg.voxel_m - cfg.side_m).abs() < 1e-9, "voxel side must divide the torus side");
        assert!(cfg.nz >= 4, "need at least 4 voxel layers");
        assert!((0.0..=1.0).contains(&cfg.clumping), "clumping must lie in [0, 1]");
        let hd = alloc::hd_ratio(&HdSpec::for_species(cfg.species), 0.0);
        SharedGrid { cfg, n, hd, voxels: BTreeMap::new(), trees: Vec::new(), year: 0, lad_cap_hits: 0, pack_refusals: 0 }
    }

    /// Leaf area of one growth or leaf quantum, m² (`lad_seed · v³`).
    pub fn quantum_m2(&self) -> f64 {
        self.cfg.lad_seed_m2_m3 * self.cfg.voxel_m.powi(3)
    }

    /// Add a tree whose only occupant is voxel `(ix, iy, iz)` with `leaf_area_m2` of
    /// leaf. The seedling may share the voxel with others. Returns the tree index.
    pub fn add_tree(&mut self, ix: usize, iy: usize, iz: usize, leaf_area_m2: f64) -> usize {
        assert!(ix < self.n && iy < self.n && iz < self.cfg.nz, "voxel outside the domain");
        assert!(leaf_area_m2 >= 0.0 && leaf_area_m2.is_finite(), "leaf area must be finite and ≥ 0");
        let v = self.cfg.voxel_m;
        let id = self.trees.len();
        let key = index(self.n, ix, iy, iz);
        let vx = self.voxels.entry(key).or_insert(SharedVoxel {
            occupants: Vec::new(),
            lag_summer: 0.0,
            lag_sky: 0.0,
            fresh: true,
        });
        assert!(vx.occupants.len() < self.cfg.max_occupants, "voxel is full");
        vx.occupants.push(Occupant { tree: id, leaf_area_m2 });
        let height = (iz + 1) as f64 * v;
        let dbh = height * 100.0 / self.hd;
        let reserve = self.cfg.reserve_init_fraction * carbon::reserve_cap_g_c(dbh, &self.cfg.carbon);
        let leafc = self.leaf_carbon_per_m2();
        self.trees.push(SharedTree {
            trunk: (ix, iy),
            reserve_g_c: reserve,
            stem_g_c: 0.0,
            pool_g_c: reserve + leaf_area_m2 * leafc,
        });
        id
    }

    /// Trees, in index order.
    pub fn trees(&self) -> &[SharedTree] {
        &self.trees
    }

    /// Occupied voxels by linear id (`ix + n·(iy + n·iz)`).
    pub fn voxels(&self) -> &BTreeMap<usize, SharedVoxel> {
        &self.voxels
    }

    /// Voxels per side of the torus.
    pub fn n(&self) -> usize {
        self.n
    }

    /// Configuration in use.
    pub fn config(&self) -> &GrowConfig {
        &self.cfg
    }

    /// Cumulative count of leaf adds refused by the LAD cap.
    pub fn lad_cap_hits(&self) -> u64 {
        self.lad_cap_hits
    }

    /// Cumulative count of leaf adds refused by the packing limit.
    pub fn pack_refusals(&self) -> u64 {
        self.pack_refusals
    }

    fn leaf_carbon_per_m2(&self) -> f64 {
        self.cfg.carbon.lma_g_m2 * self.cfg.carbon.carbon_fraction
    }

    /// Per-tree state from the voxels, in tree-index order.
    fn tree_stats(&self) -> Vec<Stat> {
        let n = self.n;
        let v = self.cfg.voxel_m;
        let mut s = vec![Stat::default(); self.trees.len()];
        for (&id, vx) in &self.voxels {
            let (ix, iy, iz) = decode(n, id);
            for o in &vx.occupants {
                let st = &mut s[o.tree];
                st.owned += 1;
                st.height = st.height.max((iz + 1) as f64 * v);
                if o.leaf_area_m2 > 0.0 {
                    st.leafy += 1;
                    st.leaf_area += o.leaf_area_m2;
                    let (tx, ty) = self.trees[o.tree].trunk;
                    let dx = wrap_diff(ix, tx, n) * v;
                    let dy = wrap_diff(iy, ty, n) * v;
                    st.crown_r = st.crown_r.max((dx * dx + dy * dy).sqrt());
                }
            }
        }
        for st in &mut s {
            if st.leafy > 0 {
                st.crown_r += self.cfg.crown_radius_gain * v;
            }
        }
        s
    }

    /// Candidate (voxel id, tree) pairs: a voxel face-adjacent to one of the tree's
    /// occupied voxels, where the tree is not yet an occupant and the voxel has room.
    fn candidates(&self, ids: &[usize]) -> BTreeSet<(usize, usize)> {
        let n = self.n;
        let nz = self.cfg.nz as i64;
        let mut set = BTreeSet::new();
        for &id in ids {
            let vx = &self.voxels[&id];
            let (ix, iy, iz) = decode(n, id);
            for o in &vx.occupants {
                for (dx, dy, dz) in NEIGHBOURS {
                    let nzv = iz as i64 + dz;
                    if nzv < 0 || nzv >= nz {
                        continue;
                    }
                    let nid = index(n, wrap(ix as i64 + dx, n), wrap(iy as i64 + dy, n), nzv as usize);
                    let (count, has) = match self.voxels.get(&nid) {
                        Some(x) => (x.occupants.len(), x.occupants.iter().any(|p| p.tree == o.tree)),
                        None => (0, false),
                    };
                    if count < self.cfg.max_occupants && !has {
                        set.insert((nid, o.tree));
                    }
                }
            }
        }
        set
    }

    /// Advance one year and return its report.
    pub fn step(&mut self) -> SharedYearReport {
        let cfg = self.cfg.clone();
        let v = cfg.voxel_m;
        let n = self.n;
        let nz = cfg.nz;
        let omega = cfg.clumping;
        let kappa = cfg.leaf_projection_g * omega;
        let w = cfg.light_ema_weight;
        let year = self.year + 1;
        let ntree = self.trees.len();
        let dc = cfg.dir_config();
        let mut dirs = summer_pass(&dc, cfg.seed, year as i32);
        dirs.extend(sky_pass(&dc, cfg.seed, year as i32));

        let econ = Econ {
            v,
            omega: kappa,
            cp: cfg.carbon.clone(),
            env: cfg.env.clone(),
            lifespan: cfg.leaf.lifespan_yr,
            maint: carbon::foliage_maint_g_c_per_m2_yr(&cfg.carbon),
            build: carbon::foliage_build_g_c_per_m2(&cfg.carbon),
        };
        let lp: LeafParams = cfg.leaf.clone();
        let cbr = carbon::branch_cost_g_c_per_m2(&cfg.carbon);
        let leafc = self.leaf_carbon_per_m2();
        let dq = self.quantum_m2();
        let cap_leaf = cfg.lad_max_m2_m3 * v.powi(3);

        // Start-of-year state.
        let start = self.tree_stats();
        let ids: Vec<usize> = self.voxels.keys().copied().collect();
        let ltot: Vec<f64> = ids.iter().map(|id| self.voxels[id].leaf_total()).collect();
        let total_of: BTreeMap<usize, f64> = ids.iter().copied().zip(ltot.iter().copied()).collect();
        let cand = self.candidates(&ids);

        // Cells that need light: occupied voxels and candidate voxels.
        let mut cells: BTreeSet<usize> = ids.iter().copied().collect();
        cells.extend(cand.iter().map(|&(c, _)| c));

        // Extinction field and ray bounds.
        let mut k = vec![0.0; n * n * nz];
        for (i, &id) in ids.iter().enumerate() {
            if ltot[i] > LEAF_EPS_M2 {
                k[id] = alloc::extinction_g(cfg.leaf_projection_g, omega, ltot[i] / v.powi(3));
            }
        }
        let c0 = n / 2;
        let top_z = ids.iter().map(|&id| (decode(n, id).2 + 1) as f64 * v).fold(0.0, f64::max) + v;
        let rb = lateral_half_width(n, v, c0, cells.iter().copied());
        let light = Light { k, n, nz, v, top_z, rb, c0 };
        let e_map: BTreeMap<usize, Entering> =
            cells.iter().map(|&c| (c, light.entering(light.centre(c), &dirs))).collect();

        // Lagged entering light per occupied voxel. A new voxel takes this year's light.
        for &id in &ids {
            let e = &e_map[&id].flux;
            let vx = self.voxels.get_mut(&id).expect("occupied voxel");
            if vx.fresh {
                vx.lag_summer = e.summer;
                vx.lag_sky = e.sky;
                vx.fresh = false;
            } else {
                vx.lag_summer = w * e.summer + (1.0 - w) * vx.lag_summer;
                vx.lag_sky = w * e.sky + (1.0 - w) * vx.lag_sky;
            }
        }

        // 1. Light, gross carbon and leaf decisions, all from the start-of-year state.
        let mut gross_t = vec![0.0; ntree];
        let mut maint_t = vec![0.0; ntree];
        let mut turn_t = vec![0.0; ntree];
        let mut absorbed_t = vec![0.0; ntree];
        let mut drops: Vec<(usize, usize, f64)> = Vec::new(); // (voxel id, tree, delta < 0)
        let mut adds: Vec<(f64, usize, f64, usize)> = Vec::new(); // (marginal, voxel id, own leaf, tree)
        let mut shared_voxels = 0usize;
        let mut max_occupants = 0usize;
        let mut max_lai: f64 = 0.0;
        let mut max_share_err: f64 = 0.0;
        for (i, &id) in ids.iter().enumerate() {
            let vx = &self.voxels[&id];
            let lt = ltot[i];
            let e = &e_map[&id];
            let chord = (e.chord.summer, e.chord.sky);
            let a_all = absorbed_rays(&e.rays, Pass::Summer, lt, v, kappa)
                + absorbed_rays(&e.rays, Pass::Sky, lt, v, kappa);
            let lag = (vx.lag_summer, vx.lag_sky);
            max_lai = max_lai.max(lt / (v * v));
            if vx.occupants.len() >= 2 {
                shared_voxels += 1;
            }
            max_occupants = max_occupants.max(vx.occupants.len());
            // The voxel's own marginal return on one quantum, the same for every occupant
            // (Jacobi: from the start-of-year total). Alone in the voxel it is the
            // single-owner marginal.
            let pb_here = econ.voxel_payback(lag, chord, lt, &cfg.crowd);
            let m_add = econ.voxel_payback(lag, chord, lt + dq, &cfg.crowd) - pb_here;
            // Realized crowding loss: the same `eps` that the decisions see scales every
            // occupant's gross assimilation, so the penalty reaches the carbon income.
            let eps = cfg.crowd.eps(lt / v.powi(3));
            let mut sum_share = 0.0;
            for o in &vx.occupants {
                let l = o.leaf_area_m2;
                let t = o.tree;
                let share = if lt > LEAF_EPS_M2 { a_all * l / lt } else { 0.0 };
                sum_share += share;
                absorbed_t[t] += share;
                if l > 0.0 {
                    gross_t[t] += eps * carbon::cell_assimilation(share, l, Pass::Summer, &cfg.carbon, &cfg.env);
                    maint_t[t] += l * econ.maint;
                    turn_t[t] += carbon::annual_turnover_g_c(l, &cfg.carbon);
                }
                if l > 0.0 {
                    // One quantum at most: drop the occupant's last quantum when its voxel
                    // marginal falls below the keep margin.
                    let d = l.min(dq);
                    let m_drop = pb_here - econ.voxel_payback(lag, chord, (lt - d).max(0.0), &cfg.crowd);
                    if m_drop < -lp.keep_margin_g_c {
                        drops.push((id, t, -d));
                        continue;
                    }
                }
                if m_add >= cbr * dq + cfg.crowd.add_margin_g_c {
                    adds.push((m_add, id, l, t));
                }
            }
            if a_all > 0.0 {
                max_share_err = max_share_err.max((sum_share - a_all).abs() / a_all);
            }
        }

        // 2. Apply the leaf decisions. Drops first. Adds are ranked by marginal return (ties
        //    by voxel id, then the occupant's own leaf area (larger first), then tree id, so
        //    occupants that differ in state are not ranked by index). A tree takes an add while it can pay the build cost
        //    from its budget, and a voxel takes it while it stays under the packing limit.
        //    The LAD tripwire is checked too and counted.
        let mut added = vec![0usize; ntree];
        let mut dropped = vec![0usize; ntree];
        let mut leaf_new_t = vec![0.0; ntree];
        let mut construction_t = vec![0.0; ntree];
        let mut regrow_t = vec![0.0; ntree];
        let mut litter_t = vec![0.0; ntree];
        let mut branch_t = vec![0.0; ntree];
        let mut grown = vec![0usize; ntree];
        for (id, t, delta) in drops {
            let vx = self.voxels.get_mut(&id).expect("occupied voxel");
            let o = vx.occupants.iter_mut().find(|o| o.tree == t).expect("occupant");
            let mut new = o.leaf_area_m2 + delta;
            if new < LEAF_EPS_M2 {
                new = 0.0;
            }
            o.leaf_area_m2 = new;
            dropped[t] += 1;
            litter_t[t] += -delta * leafc;
        }
        let mut tot_now: BTreeMap<usize, f64> = self.voxels.iter().map(|(&id, vx)| (id, vx.leaf_total())).collect();
        let budget_add: Vec<f64> = (0..ntree).map(|t| (gross_t[t] - maint_t[t] - turn_t[t]).max(0.0)).collect();
        let mut spent_add = vec![0.0; ntree];
        let pack_cap = cfg.crowd.lad_pack_m2_m3 * v.powi(3);
        adds.sort_by(|a, b| {
            b.0.partial_cmp(&a.0)
                .expect("finite marginal")
                .then(a.1.cmp(&b.1))
                .then(b.2.partial_cmp(&a.2).expect("finite leaf"))
                .then(a.3.cmp(&b.3))
        });
        for (_, id, _, t) in adds {
            let cost = econ.build * dq;
            if spent_add[t] + cost > budget_add[t] {
                continue;
            }
            let total = tot_now[&id];
            if total + dq > cap_leaf * (1.0 + 1e-12) {
                self.lad_cap_hits += 1;
                continue;
            }
            if total + dq > pack_cap * (1.0 + 1e-12) {
                self.pack_refusals += 1;
                continue;
            }
            spent_add[t] += cost;
            tot_now.insert(id, total + dq);
            let vx = self.voxels.get_mut(&id).expect("occupied voxel");
            let o = vx.occupants.iter_mut().find(|o| o.tree == t).expect("occupant");
            o.leaf_area_m2 += dq;
            added[t] += 1;
            leaf_new_t[t] += dq * leafc;
            construction_t[t] += dq * (econ.build - leafc);
            regrow_t[t] += dq * econ.build;
        }

        // 3. Growth. Score each candidate with the start-of-year light, then accept in
        //    score order within each tree's carbon budget.
        let mut scored: Vec<(f64, usize, usize)> = Vec::new();
        for &(cid, t) in &cand {
            let e = &e_map[&cid];
            let lc = total_of.get(&cid).copied().unwrap_or(0.0);
            let lag = (e.flux.summer, e.flux.sky);
            let chord = (e.chord.summer, e.chord.sky);
            let pi_c = econ.voxel_payback(lag, chord, lc + dq, &cfg.crowd) - econ.voxel_payback(lag, chord, lc, &cfg.crowd);
            if pi_c < cbr * dq {
                continue;
            }
            let (ix, iy, iz) = decode(n, cid);
            let h0 = start[t].height;
            let z_top = (iz + 1) as f64 * v;
            let dh = (z_top - h0).max(0.0);
            let gap = (cfg.h_max_m - h0).max(cfg.h_min_gap_m);
            let reach_h = cfg.k_h * dh / gap;
            let (tx, ty) = self.trees[t].trunk;
            let dx = wrap_diff(ix, tx, n) * v;
            let dy = wrap_diff(iy, ty, n) * v;
            let reach_l = cfg.overhang.eval(dx * dx + dy * dy) * dq * leafc;
            let score = pi_c - reach_h - reach_l;
            if score > 0.0 {
                scored.push((score, cid, t));
            }
        }
        scored.sort_by(|a, b| b.0.partial_cmp(&a.0).expect("finite scores").then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
        let cost_each = (econ.build + cbr) * dq;
        let budget: Vec<f64> = (0..ntree)
            .map(|t| (gross_t[t] - maint_t[t] - turn_t[t] - regrow_t[t]).max(0.0))
            .collect();
        let mut spent = vec![0.0; ntree];
        for (_, cid, t) in scored {
            if spent[t] + cost_each > budget[t] {
                continue;
            }
            let (count, total) = match self.voxels.get(&cid) {
                Some(x) => (x.occupants.len(), x.leaf_total()),
                None => (0, 0.0),
            };
            if count >= cfg.max_occupants || total + dq > cap_leaf || total + dq > pack_cap * (1.0 + 1e-12) {
                continue;
            }
            spent[t] += cost_each;
            grown[t] += 1;
            branch_t[t] += dq * cbr;
            leaf_new_t[t] += dq * leafc;
            construction_t[t] += dq * (econ.build - leafc);
            let e = &e_map[&cid].flux;
            let vx = self.voxels.entry(cid).or_insert(SharedVoxel {
                occupants: Vec::new(),
                lag_summer: e.summer,
                lag_sky: e.sky,
                fresh: false,
            });
            vx.occupants.push(Occupant { tree: t, leaf_area_m2: dq });
            vx.occupants.sort_by_key(|o| o.tree);
        }

        // 4. Carbon per tree: surplus fills the reserve to its cap, then the stem. A
        //    deficit draws the reserve, and the rest comes out of the stem.
        let post = self.tree_stats();
        let hd = self.hd;
        let mut reports = Vec::with_capacity(ntree);
        for t in 0..ntree {
            let z = gross_t[t] - maint_t[t] - turn_t[t] - construction_t[t] - leaf_new_t[t] - branch_t[t];
            let dbh0 = start[t].height * 100.0 / hd;
            let cap = carbon::reserve_cap_g_c(dbh0, &cfg.carbon);
            let tr = &mut self.trees[t];
            tr.stem_g_c += branch_t[t];
            if z >= 0.0 {
                let add = z.min((cap - tr.reserve_g_c).max(0.0));
                tr.reserve_g_c += add;
                tr.stem_g_c += z - add;
            } else {
                let take = (-z).min(tr.reserve_g_c);
                tr.reserve_g_c -= take;
                tr.stem_g_c -= -z - take;
            }
            let pool_now = tr.reserve_g_c + tr.stem_g_c + post[t].leaf_area * leafc;
            let pool_delta = pool_now - tr.pool_g_c;
            tr.pool_g_c = pool_now;
            let residual = gross_t[t] - maint_t[t] - turn_t[t] - construction_t[t] - litter_t[t] - pool_delta;
            let ledger = CarbonLedger {
                gross_g_c: gross_t[t],
                maintenance_g_c: maint_t[t],
                turnover_g_c: turn_t[t],
                construction_g_c: construction_t[t],
                leaf_new_g_c: leaf_new_t[t],
                branch_g_c: branch_t[t],
                litter_g_c: litter_t[t],
                removed_g_c: 0.0,
                pool_delta_g_c: pool_delta,
                residual_g_c: residual,
            };
            let st = post[t];
            reports.push(TreeReport {
                tree: t,
                height_m: st.height,
                dbh_cm: st.height * 100.0 / hd,
                owned: st.owned,
                leafy: st.leafy,
                leaf_area_m2: st.leaf_area,
                crown_radius_m: st.crown_r,
                grown: grown[t],
                added: added[t],
                dropped: dropped[t],
                absorbed_mol: absorbed_t[t],
                carbon: ledger,
            });
        }

        self.year = year;
        SharedYearReport {
            year,
            trees: reports,
            shared_voxels,
            max_occupants,
            max_lai,
            max_share_err,
            lad_cap_hits: self.lad_cap_hits,
            pack_refusals: self.pack_refusals,
        }
    }
}

/// Half-width, m, of the box around the torus centre column that holds every given cell,
/// with one voxel of margin. Capped at `side/2 − v` (as in `grow.rs`), so a ray crossing
/// the box never samples a wrapped cell twice.
fn lateral_half_width(n: usize, v: f64, c0: usize, cells: impl Iterator<Item = usize>) -> f64 {
    let mut r: f64 = 0.0;
    for id in cells {
        let (ix, iy, _) = decode(n, id);
        r = r.max(wrap_diff(ix, c0, n).abs()).max(wrap_diff(iy, c0, n).abs());
    }
    let side = n as f64 * v;
    ((r + 1.0) * v).min(0.5 * side - v)
}

/// Clip the parameter interval `[lo, hi]` of a ray `p0 + d·s` to the slab `[a, b]`.
fn clip(lo: &mut f64, hi: &mut f64, p0: f64, d: f64, a: f64, b: f64) -> bool {
    if d.abs() < 1e-12 {
        return p0 >= a && p0 <= b;
    }
    let t1 = (a - p0) / d;
    let t2 = (b - p0) / d;
    let (t_lo, t_hi) = if t1 <= t2 { (t1, t2) } else { (t2, t1) };
    *lo = lo.max(t_lo);
    *hi = hi.min(t_hi);
    *lo <= *hi
}

fn index(n: usize, ix: usize, iy: usize, iz: usize) -> usize {
    ix + n * (iy + n * iz)
}

fn decode(n: usize, id: usize) -> (usize, usize, usize) {
    let ix = id % n;
    let rest = id / n;
    (ix, rest % n, rest / n)
}

fn wrap(i: i64, n: usize) -> usize {
    i.rem_euclid(n as i64) as usize
}

/// Shortest signed difference `a − b` on the torus, in voxels.
fn wrap_diff(a: usize, b: usize, n: usize) -> f64 {
    let n = n as i64;
    let mut d = (a as i64 - b as i64).rem_euclid(n);
    if d > n / 2 {
        d -= n;
    }
    d as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A filled layer of extinction `k` (per m) at layer `iz`, nothing else.
    fn layer(n: usize, nz: usize, v: f64, iz: usize, k: f64) -> Light {
        let mut kk = vec![0.0; n * n * nz];
        for iy in 0..n {
            for ix in 0..n {
                kk[index(n, ix, iy, iz)] = k;
            }
        }
        Light { k: kk, n, nz, v, top_z: nz as f64 * v, rb: 0.5 * n as f64 * v - v, c0: n / 2 }
    }

    /// Light lost crossing a filled layer must equal what the layer's voxel absorbs, for
    /// vertical and oblique rays. Before the fix an oblique ray lost `exp(−k v / d_z)`
    /// while the voxel was credited `1 − exp(−k v)`.
    #[test]
    fn a_voxel_absorbs_exactly_the_light_its_rays_lose() {
        let (n, nz, v, iz, k) = (16usize, 8usize, 0.5f64, 4usize, 0.8f64);
        let light = layer(n, nz, v, iz, k);
        let c = ((n / 2) as f64 + 0.5) * v;
        let p = [c, c, 1.5];
        // With clumping 1, leaf = lad · v³ and k = ½ · lad, so lad = 2k.
        // G Omega with the leaf-projection G = 0.5 and clumping 1.
        let omega = 0.5;
        let leaf = 2.0 * k * v.powi(3);
        for d in [[0.0, 0.0, 1.0], [0.6, 0.0, 0.8], [0.866_025_403_784_438_6, 0.0, 0.5]] {
            let tau = light.optical_depth(p, d);
            let expect = k * v * chord_factor(d);
            assert!((tau - expect).abs() <= 1e-9 * expect, "dir {d:?}: march tau {tau} vs layer path {expect}");
            let lost = v * v * (1.0 - (-tau).exp());
            let absorbed = absorbed_rays(&[(Pass::Sky, 1.0, chord_factor(d))], Pass::Sky, leaf, v, omega);
            assert!((absorbed - lost).abs() <= 1e-12 * lost, "dir {d:?}: absorbed {absorbed} vs lost {lost}");
        }
    }
}
