//! Voxel growth, phase 1: one tree grows the voxels it owns in an open torus block.
//!
//! Spec: `docs/notes/voxel-growth-design.md`, phase 1. The tree is a set of owned
//! voxels. It has no `CrownCells`, no shell and no slice. Its crown radius and height
//! are read from the voxel footprint.
//!
//! Each year, in this order:
//!
//! 1. Light. A first-order voxel transfer runs along the summer and sky directions
//!    (the leaf-off spring pass is zero for this deciduous tree). Each owned voxel
//!    takes `E · (1 − e^{−k·v}) · v²` of ground-normalised light, where `E` is the
//!    light entering the voxel and `k = ½ Ω LAD` is its extinction.
//! 2. Decision light. Each voxel keeps an exponential moving average of the light
//!    that decides its leaves (absorbed when leafy, the light it would absorb when
//!    leafless), as in `leaf.rs`.
//! 3. Leaves per voxel. A leafy voxel whose payback is negative drops its leaves. A
//!    leafless voxel whose payback clears the branch cost regrows them. The voxel
//!    stays owned either way: it is wood.
//! 4. Growth. Candidates are free voxels face-adjacent to owned voxels. Each is scored
//!    by its leaf payback minus two reach costs: a height term and a lateral term. The
//!    best candidates are taken, in order, while they fit in this year's carbon
//!    surplus. Ties break on voxel id.
//! 5. Carbon. Gross assimilation, maintenance and turnover, then the costs of new and
//!    regrown leaves and of branch wood, then the reserve or stem. A per-year ledger
//!    checks that every gram is accounted for.
//!
//! Units: SI. Light is mol PAR per m² of ground over the pass period (the
//! `light::directions` convention). Carbon is g C. Leaf area is m². Lengths are m.
//!
//! Not in phase 1: stand interaction, mortality, recruitment, a voxel-owned stem
//! model, and wiring into the stand loop (`sim.rs`). The model is reached through
//! [`GrowTree`] and `examples/grow_single.rs`.

use std::collections::{BTreeMap, BTreeSet};

use crate::alloc::{self, HdSpec};
use crate::carbon::{self, CarbonEnv, CarbonParams};
use crate::leaf::{self, LeafParams};
use crate::light::directions::{sky_pass, summer_pass, DirConfig, SKY_DIRECTIONS, SKY_MIN_Z, SUMMER_STRATA_PER_HOUR, SUN_MIN_ALT_DEG};
use crate::light::{Direction, Pass, PerPass};
use crate::params::Params;
use crate::sim::{
    CLUMPING, LIGHT_EMA_WEIGHT, PARAM_PAR_SCALE, PARAM_SKY_DIRECTIONS, PARAM_SKY_MIN_Z, PARAM_STRATA_PER_HOUR,
    PARAM_SUN_MIN_ALT, PARAM_VOXEL, PAR_SCALE_DEFAULT,
};
use crate::grow_shared::{CrowdParams, LAD_MAX_M2_M3, MAX_OCCUPANTS};
use crate::species::Species;

/// Seedling leaf-area density, m² m⁻³. Same value as the recruit default
/// (`recruit.rs`, `RecruitParams::leaf_area_density_m2_m3`), so one voxel of side
/// 0.5 m carries 0.03125 m² of leaf.
pub const LAD_SEED_M2_M3: f64 = 0.25;

/// PLACEHOLDER, pending the site-index fit (design, "Cost of reach"). Species height
/// asymptote `H_max`, m. The value is a fixture, not a fitted number.
pub const H_MAX_PLACEHOLDER_M: f64 = 30.0;

/// PLACEHOLDER. Height reach cost scale `k_h`, g C per metre of climb, multiplied by
/// `1/(H_max − h)`. Not calibrated.
pub const K_H_PLACEHOLDER: f64 = 10.0;

/// PLACEHOLDER. Lateral bending cost `k_L`, in g C per (g C of leaf mass · m²). Used
/// only to build the default overhang curve ([`OverhangCurve::default_curve`]), whose
/// knots lie on the line `y = k_L · x`. Not calibrated against the open-grown crown
/// radius (design: open point 5).
pub const K_L_PLACEHOLDER: f64 = 0.2;

/// Number of knots in the overhang curve. Fixed at four for now; the count may change
/// once the curve is fitted. The registry rows are `overhang_knot_{i}_x` and
/// `overhang_knot_{i}_y` for `i` in `1..=OVERHANG_KNOTS`.
pub const OVERHANG_KNOTS: usize = 4;

/// Default overhang knot abscissae, m²: squared lateral distance `dx² + dy²` from the
/// trunk. These are the squared radii 0, 5, 10 and 20 m. The default curve is linear in
/// `x`, so these four knots reproduce the old fixed form `k_L · (dx² + dy²)` exactly.
pub const OVERHANG_X_DEFAULT_M2: [f64; OVERHANG_KNOTS] = [0.0, 25.0, 100.0, 400.0];

/// Height of the seedling's first voxel, m (the handover height, `recruit.rs`).
pub const START_HEIGHT_M: f64 = 1.37;
/// Registry rows of the voxel geometry and the direction sets that were code constants.
pub const PARAM_START_HEIGHT: &str = "start_height_m";
pub const PARAM_DOMAIN_DEPTH: &str = "domain_depth_m";


/// Default voxel side, m. Matches `light::mod::VOXEL_M_DEFAULT`.
pub const DEFAULT_VOXEL_M: f64 = 0.5;

/// Depth of the voxel domain above the ground, m. 40 m is above `H_max`.
pub const DOMAIN_DEPTH_M: f64 = 40.0;

/// Default number of voxel layers at the default voxel side: 80 layers of 0.5 m is
/// [`DOMAIN_DEPTH_M`]. Other voxel sides use `round(DOMAIN_DEPTH_M / voxel_m)`.
pub const DEFAULT_NZ: usize = 80;

/// Piecewise-linear lateral overhang penalty, a function of squared lateral distance
/// `s = dx² + dy²` (m²) from the trunk. Its value is a carbon cost per gram of leaf
/// carbon (g C per g C), and the reach cost of a candidate is `curve(s) · leaf carbon`.
///
/// Knots are `(x, y)` with `x` strictly increasing and `y ≥ 0`. Between knots the curve
/// is linear. Below the first knot it is held at the first value. Above the last knot
/// it continues along the last segment's slope, so it is defined at any distance, but
/// never below zero: a falling last segment is floored at 0 (a penalty cannot reward a
/// distant voxel). A flat set of knots gives a constant penalty.
#[derive(Clone, Debug, PartialEq)]
pub struct OverhangCurve {
    knots: Vec<(f64, f64)>,
}

impl OverhangCurve {
    /// Build a curve from knots. Panics if they are not valid; see [`OverhangCurve::try_new`].
    pub fn new(knots: &[(f64, f64)]) -> OverhangCurve {
        OverhangCurve::try_new(knots).expect("valid overhang knots")
    }

    /// Build a curve from knots. Checks that there are at least two, that `x` is finite,
    /// ≥ 0 and strictly increasing, and that `y` is finite and ≥ 0.
    pub fn try_new(knots: &[(f64, f64)]) -> Result<OverhangCurve, String> {
        if knots.len() < 2 {
            return Err("the overhang curve needs at least two knots".into());
        }
        for (i, &(x, y)) in knots.iter().enumerate() {
            if !(x.is_finite() && x >= 0.0) {
                return Err(format!("overhang knot {} x must be finite and ≥ 0", i + 1));
            }
            if !(y.is_finite() && y >= 0.0) {
                return Err(format!("overhang knot {} y must be finite and ≥ 0", i + 1));
            }
            if i > 0 && x <= knots[i - 1].0 {
                return Err(format!("overhang knot {} x must exceed knot {}", i + 1, i));
            }
        }
        Ok(OverhangCurve { knots: knots.to_vec() })
    }

    /// The default curve: knots on `y = K_L_PLACEHOLDER · x` at [`OVERHANG_X_DEFAULT_M2`].
    /// It equals the old constant-`k_L` form at every distance.
    pub fn default_curve() -> OverhangCurve {
        let knots: Vec<(f64, f64)> = OVERHANG_X_DEFAULT_M2.iter().map(|&x| (x, K_L_PLACEHOLDER * x)).collect();
        OverhangCurve::new(&knots)
    }

    /// The knots, as `(x, y)` pairs.
    pub fn knots(&self) -> &[(f64, f64)] {
        &self.knots
    }

    /// Penalty at squared lateral distance `s`, m². Piecewise linear, see the type docs.
    pub fn eval(&self, s: f64) -> f64 {
        let k = &self.knots;
        if s <= k[0].0 {
            return k[0].1;
        }
        for w in k.windows(2) {
            let ((x0, y0), (x1, y1)) = (w[0], w[1]);
            if s <= x1 {
                return y0 + (y1 - y0) * (s - x0) / (x1 - x0);
            }
        }
        let ((x0, y0), (x1, y1)) = (k[k.len() - 2], k[k.len() - 1]);
        (y1 + (y1 - y0) * (s - x1) / (x1 - x0)).max(0.0)
    }
}

/// Stop a ray once its optical depth passes this value. The transmission is then
/// below 1e-13, so the cap does not change any result that matters.
const TAU_CAP: f64 = 30.0;

/// Smallest height gap used in the height reach term, m. It stops the term from
/// diverging once the tree is at `H_max`.
pub const MIN_HEIGHT_GAP_M: f64 = 0.5;

/// Configuration of one open-sky growth run.
#[derive(Clone, Debug)]
pub struct GrowConfig {
    /// Species. Sets the H:D relation and the crown-width coefficients.
    pub species: Species,
    /// Torus block side, m (`Site::block_side_m`). Must be a whole number of voxels.
    pub side_m: f64,
    /// Voxel side, m.
    pub voxel_m: f64,
    /// Voxel layers above the ground.
    pub nz: usize,
    /// Clumping Ω, dimensionless (`sim::CLUMPING` by default).
    pub clumping: f64,
    /// Leaf-area density of a new voxel, m² m⁻³.
    pub lad_seed_m2_m3: f64,
    /// PLACEHOLDER height asymptote, m. See [`H_MAX_PLACEHOLDER_M`].
    pub h_max_m: f64,
    /// PLACEHOLDER height reach scale, g C per m. See [`K_H_PLACEHOLDER`].
    pub k_h: f64,
    /// Lateral overhang penalty curve, per g C of leaf carbon. See [`OverhangCurve`].
    pub overhang: OverhangCurve,
    /// Latitude, degrees north.
    pub latitude_deg: f64,
    /// PAR scale of the season (`sim::PAR_SCALE_DEFAULT`).
    pub par_scale: f64,
    /// Diffuse share of leaf-on light.
    pub diffuse_share: f64,
    /// Carbon parameters (code defaults).
    pub carbon: CarbonParams,
    /// Leaf economics (code defaults).
    pub leaf: LeafParams,
    /// Carbon environment (fertility, temperature).
    pub env: CarbonEnv,
    /// Run seed. It feeds the direction sets, so a run is a pure function of the seed.
    pub seed: u64,
    /// EMA weight on the new year's light (`sim::LIGHT_EMA_WEIGHT`).
    pub light_ema_weight: f64,
    /// Crowding and leaf-economy rows of the shared-voxel model (`grow_shared`). Unused
    /// by the single-owner model.
    pub crowd: CrowdParams,
    /// Smallest height gap in the reach term, m (registry `h_min_gap_m`).
    pub h_min_gap_m: f64,
    /// Initial reserve as a share of its cap (registry `reserve_init_fraction`).
    pub reserve_init_fraction: f64,
    /// Crown radius gain per leafy voxel, in voxel sides (registry `crown_radius_gain_voxel_frac`).
    pub crown_radius_gain: f64,
    /// Leaf-projection factor G in `k = G Ω LAD` (registry `leaf_projection_g`).
    pub leaf_projection_g: f64,
    /// Leaf-area density safety cap per voxel, m2 m-3 (registry `lad_max_m2_m3`).
    pub lad_max_m2_m3: f64,
    /// Most trees per shared voxel (registry `voxel_max_occupants`).
    pub max_occupants: usize,
    /// Height of the seedling's first voxel, m (registry `start_height_m`).
    pub start_height_m: f64,
    /// Sun floor, degrees (registry `sun_min_alt_deg`).
    pub sun_min_alt_deg: f64,
    /// Sky floor, sin of altitude (registry `sky_min_z`).
    pub sky_min_z: f64,
    /// Sky directions per year (registry `sky_directions`).
    pub sky_directions: usize,
    /// Summer strata per hour of daylight (registry `summer_strata_per_hour`).
    pub strata_per_hour: usize,
}

impl GrowConfig {
    /// Open-sky configuration: sugar maple, 64 m torus, 0.5 m voxels, code defaults.
    pub fn open_sky(seed: u64) -> GrowConfig {
        GrowConfig {
            species: Species::SugarMaple,
            side_m: 64.0,
            voxel_m: DEFAULT_VOXEL_M,
            nz: DEFAULT_NZ,
            clumping: CLUMPING,
            lad_seed_m2_m3: LAD_SEED_M2_M3,
            h_max_m: H_MAX_PLACEHOLDER_M,
            k_h: K_H_PLACEHOLDER,
            overhang: OverhangCurve::default_curve(),
            latitude_deg: 44.0,
            par_scale: PAR_SCALE_DEFAULT,
            diffuse_share: 0.3,
            carbon: CarbonParams::default(),
            leaf: LeafParams::default(),
            env: CarbonEnv::default(),
            seed,
            light_ema_weight: LIGHT_EMA_WEIGHT,
            crowd: CrowdParams::default(),
            h_min_gap_m: MIN_HEIGHT_GAP_M,
            reserve_init_fraction: 0.5,
            crown_radius_gain: 0.5,
            leaf_projection_g: 0.5,
            lad_max_m2_m3: LAD_MAX_M2_M3,
            max_occupants: MAX_OCCUPANTS,
            start_height_m: START_HEIGHT_M,
            sun_min_alt_deg: SUN_MIN_ALT_DEG,
            sky_min_z: SKY_MIN_Z,
            sky_directions: SKY_DIRECTIONS,
            strata_per_hour: SUMMER_STRATA_PER_HOUR,
        }
    }

    /// The direction-set configuration of this run (sun, sky and strata).
    pub fn dir_config(&self) -> DirConfig {
        DirConfig::new(self.latitude_deg, self.par_scale, self.diffuse_share)
            .with_floors(self.sun_min_alt_deg, self.sky_min_z)
            .with_counts(self.sky_directions, self.strata_per_hour)
    }

    /// Open-sky configuration with the tunable values read from `params`: voxel side
    /// (`voxel_m`, which also sets the layer count), sun scale (`par_scale`) and the
    /// overhang knots (`overhang_knot_{i}_x`, `overhang_knot_{i}_y`). A name missing from
    /// the registry keeps its code default. With the registry values, the result equals
    /// [`GrowConfig::open_sky`].
    pub fn from_params(seed: u64, params: &Params) -> Result<GrowConfig, String> {
        let mut cfg = GrowConfig::open_sky(seed);
        let voxel_m = params.value_or(PARAM_VOXEL, DEFAULT_VOXEL_M)?;
        if !(voxel_m.is_finite() && voxel_m > 0.0) {
            return Err("voxel size must be finite and > 0".into());
        }
        let n_f = cfg.side_m / voxel_m;
        if (n_f.round() * voxel_m - cfg.side_m).abs() > 1e-9 || n_f.round() < 4.0 {
            return Err(format!("voxel size {voxel_m} m must divide the {} m torus into at least 4 voxels", cfg.side_m));
        }
        cfg.voxel_m = voxel_m;
        let depth = params.value_or(PARAM_DOMAIN_DEPTH, DOMAIN_DEPTH_M)?;
        if !(depth.is_finite() && depth > 0.0) {
            return Err("domain depth must be finite and > 0".into());
        }
        cfg.nz = (depth / voxel_m).round().max(4.0) as usize;

        cfg.start_height_m = params.value_or(PARAM_START_HEIGHT, START_HEIGHT_M)?;
        if !(cfg.start_height_m.is_finite() && cfg.start_height_m >= 0.0 && cfg.start_height_m < cfg.nz as f64 * voxel_m) {
            return Err(format!("start height {} m must lie inside the voxel domain", cfg.start_height_m));
        }
        cfg.sun_min_alt_deg = params.value_or(PARAM_SUN_MIN_ALT, SUN_MIN_ALT_DEG)?;
        if !(cfg.sun_min_alt_deg.is_finite() && (0.0..90.0).contains(&cfg.sun_min_alt_deg)) {
            return Err("sun floor must lie in [0, 90) degrees".into());
        }
        cfg.sky_min_z = params.value_or(PARAM_SKY_MIN_Z, SKY_MIN_Z)?;
        if !(cfg.sky_min_z.is_finite() && (0.0..1.0).contains(&cfg.sky_min_z)) {
            return Err("sky floor must lie in [0, 1)".into());
        }
        let sky_n = params.value_or(PARAM_SKY_DIRECTIONS, SKY_DIRECTIONS as f64)?;
        let strata = params.value_or(PARAM_STRATA_PER_HOUR, SUMMER_STRATA_PER_HOUR as f64)?;
        if sky_n.fract() != 0.0 || sky_n < 1.0 || strata.fract() != 0.0 || strata < 1.0 {
            return Err(format!("sky_directions and summer_strata_per_hour must be whole numbers >= 1, got {sky_n} and {strata}"));
        }
        cfg.sky_directions = sky_n as usize;
        cfg.strata_per_hour = strata as usize;

        cfg.par_scale = params.value_or(PARAM_PAR_SCALE, PAR_SCALE_DEFAULT)?;
        if !(cfg.par_scale.is_finite() && cfg.par_scale >= 0.0) {
            return Err("sun scale must be finite and ≥ 0".into());
        }

        let defaults = OverhangCurve::default_curve();
        let mut knots = Vec::with_capacity(OVERHANG_KNOTS);
        for (i, &(x_default, y_default)) in defaults.knots().iter().enumerate() {
            let x = params.value_or(&format!("overhang_knot_{}_x", i + 1), x_default)?;
            let y = params.value_or(&format!("overhang_knot_{}_y", i + 1), y_default)?;
            knots.push((x, y));
        }
        cfg.overhang = OverhangCurve::try_new(&knots)?;
        cfg.clumping = params.value_or("clumping", cfg.clumping)?;
        cfg.diffuse_share = params.value_or("diffuse_share", cfg.diffuse_share)?;
        cfg.light_ema_weight = params.value_or("light_ema_weight", cfg.light_ema_weight)?;
        cfg.lad_seed_m2_m3 = params.value_or("leaf_area_density_m2_m3", cfg.lad_seed_m2_m3)?;
        cfg.h_max_m = params.value_or("h_max_m", cfg.h_max_m)?;
        cfg.k_h = params.value_or("height_reach_cost_k_h_gc_per_m", cfg.k_h)?;
        cfg.h_min_gap_m = params.value_or("h_min_gap_m", cfg.h_min_gap_m)?;
        cfg.reserve_init_fraction = params.value_or("reserve_init_fraction", cfg.reserve_init_fraction)?;
        cfg.crown_radius_gain = params.value_or("crown_radius_gain_voxel_frac", cfg.crown_radius_gain)?;
        cfg.leaf_projection_g = params.value_or("leaf_projection_g", cfg.leaf_projection_g)?;
        cfg.lad_max_m2_m3 = params.value_or("lad_max_m2_m3", cfg.lad_max_m2_m3)?;
        let occ = params.value_or("voxel_max_occupants", cfg.max_occupants as f64)?;
        if occ.fract() != 0.0 || occ < 1.0 {
            return Err(format!("voxel_max_occupants must be a whole number >= 1, got {occ}"));
        }
        cfg.max_occupants = occ as usize;
        cfg.carbon = CarbonParams::from_params(params)?;
        cfg.leaf.lifespan_yr = cfg.carbon.leaf_lifespan_yr;
        cfg.leaf.keep_margin_g_c = params.value_or("leaf_keep_margin_g_c", cfg.leaf.keep_margin_g_c)?;
        cfg.env.fertility = params.value_or("fertility", cfg.env.fertility)?;
        cfg.env.temp_factor = params.value_or("temp_factor", cfg.env.temp_factor)?;
        cfg.crowd = CrowdParams::from_params(params)?;
        let checks = [
            (cfg.clumping, 0.0, 1.0, "clumping"),
            (cfg.diffuse_share, 0.0, 1.0, "diffuse_share"),
            (cfg.reserve_init_fraction, 0.0, 1.0, "reserve_init_fraction"),
            (cfg.leaf_projection_g, f64::MIN_POSITIVE, 1.0, "leaf_projection_g"),
            (cfg.h_min_gap_m, f64::MIN_POSITIVE, f64::INFINITY, "h_min_gap_m"),
            (cfg.lad_max_m2_m3, f64::MIN_POSITIVE, f64::INFINITY, "lad_max_m2_m3"),
            (cfg.h_max_m, f64::MIN_POSITIVE, f64::INFINITY, "h_max_m"),
            (cfg.k_h, 0.0, f64::INFINITY, "height_reach_cost_k_h_gc_per_m"),
            (cfg.crown_radius_gain, 0.0, f64::INFINITY, "crown_radius_gain_voxel_frac"),
        ];
        for (v, lo, hi, name) in checks {
            if !(v.is_finite() && v >= lo && v <= hi && (v > lo || lo == 0.0)) {
                return Err(format!("{name} = {v} is outside its domain"));
            }
        }
        if cfg.crowd.lad_pack_m2_m3 > cfg.lad_max_m2_m3 {
            return Err(format!("crowd_lad_pack_m2_m3 must not exceed lad_max_m2_m3 ({})", cfg.lad_max_m2_m3));
        }
        Ok(cfg)
    }

    /// Voxels per side of the torus.
    pub fn n(&self) -> usize {
        (self.side_m / self.voxel_m).round() as usize
    }

    fn validate(&self) {
        let n = self.n();
        assert!(n >= 4, "torus must hold at least 4 voxels per side");
        assert!(
            (n as f64 * self.voxel_m - self.side_m).abs() < 1e-9,
            "voxel side must divide the torus side exactly"
        );
        assert!(self.nz >= 4, "need at least 4 voxel layers");
        assert!(self.lad_seed_m2_m3 > 0.0, "seedling LAD must be positive");
        assert!((0.0..=1.0).contains(&self.clumping), "clumping must lie in [0, 1]");
        assert!(self.h_max_m > 0.0, "H_max must be positive");
    }
}

/// One owned voxel. Leaf area is 0 when the voxel is wood only.
#[derive(Clone, Debug, PartialEq)]
pub struct Voxel {
    /// Leaf area in this voxel, m². 0 when leafless.
    pub leaf_area_m2: f64,
    /// EMA of the decision light, leaf-on summer pass, absorbed-equivalent.
    pub lag_summer: f64,
    /// EMA of the decision light, sky pass, absorbed-equivalent.
    pub lag_sky: f64,
    /// Branch wood carbon booked into the stem pool when this voxel grew, g C. Zero for
    /// the seedling and for voxels given by hand (`from_voxels`), whose wood was never
    /// booked, so removing them moves no wood carbon.
    pub wood_booked_g_c: f64,
}

/// Carbon ledger of one year. Every flow is g C.
#[derive(Clone, Debug, PartialEq)]
pub struct CarbonLedger {
    /// Gross assimilation of the leafy voxels this year.
    pub gross_g_c: f64,
    /// Maintenance respiration of foliage and its roots.
    pub maintenance_g_c: f64,
    /// Annual foliage and fine-root turnover.
    pub turnover_g_c: f64,
    /// Construction respiration and root share of new or regrown foliage.
    pub construction_g_c: f64,
    /// Leaf carbon moved into new or regrown foliage (a pool transfer).
    pub leaf_new_g_c: f64,
    /// Branch wood carbon for new voxels (a pool transfer into the stem pool).
    pub branch_g_c: f64,
    /// Leaf carbon lost with dropped leaves (a loss to litter).
    pub litter_g_c: f64,
    /// Carbon removed by [`GrowTree::remove_voxel`] since the previous year: the leaf
    /// and wood carbon of each removed voxel (a loss to the removal pool, booked to
    /// the year that follows the removal).
    pub removed_g_c: f64,
    /// Change in reserve + stem + foliage carbon over the year, from the pool at the
    /// end of the previous year to the pool at the end of this one. Removals are in it.
    pub pool_delta_g_c: f64,
    /// `gross − maintenance − turnover − construction − litter − removed − pool_delta`.
    /// Zero within float tolerance when the books close.
    pub residual_g_c: f64,
}

/// Summary of one simulated year.
#[derive(Clone, Debug, PartialEq)]
pub struct YearReport {
    /// Year index, 1 for the first simulated year.
    pub year: u32,
    /// Top of the owned voxels, m.
    pub height_m: f64,
    /// DBH from height at the species H:D, cm.
    pub dbh_cm: f64,
    /// Lowest leafy voxel bottom, m (crown base).
    pub crown_base_m: f64,
    /// Owned voxels, leafy or wood.
    pub owned: usize,
    /// Owned voxels with leaves.
    pub leafy: usize,
    /// New voxels this year.
    pub grown: usize,
    /// Leafless voxels that regrew leaves this year.
    pub regrown: usize,
    /// Leafy voxels that dropped their leaves this year.
    pub dropped: usize,
    /// Crown radius from the leafy voxels, m (farthest leafy voxel centre + ½ voxel).
    pub crown_radius_m: f64,
    /// Total leaf area, m².
    pub leaf_area_m2: f64,
    /// Mean leaf-on absorbed light per m² of leaf this year, mol PAR per m² leaf.
    pub mean_absorbed_per_leaf_area: f64,
    /// Carbon ledger of the year.
    pub carbon: CarbonLedger,
}

/// Extinction grid and the ray-clip bounds of one year's light pass.
struct Field {
    /// Extinction per voxel, m⁻¹, by linear id. Leafy voxels only.
    k: Vec<f64>,
    /// Top of the ray march, m (top of the owned voxels plus one voxel).
    top_z: f64,
    /// Half-width of the box around the trunk that holds every owned voxel, m.
    rb: f64,
}

/// A single tree that owns voxels.
#[derive(Clone, Debug)]
pub struct GrowTree {
    cfg: GrowConfig,
    n: usize,
    trunk: (usize, usize),
    voxels: BTreeMap<usize, Voxel>,
    year: u32,
    reserve_g_c: f64,
    stem_g_c: f64,
    /// Reserve + stem + foliage carbon at the end of the last year (or at construction).
    pool_g_c: f64,
    /// Carbon removed by `remove_voxel` since the last year, booked in the next ledger.
    removed_g_c: f64,
}

impl GrowTree {
    /// One seedling: a single leafy voxel above the ground, at the centre of the torus.
    pub fn seedling(cfg: GrowConfig) -> GrowTree {
        cfg.validate();
        let n = cfg.n();
        let iz = (cfg.start_height_m / cfg.voxel_m).floor() as usize;
        let trunk = (n / 2, n / 2);
        let id = index(n, trunk.0, trunk.1, iz);
        let mut voxels = BTreeMap::new();
        let la = seed_leaf_area(&cfg);
        voxels.insert(id, Voxel { leaf_area_m2: la, lag_summer: 0.0, lag_sky: 0.0, wood_booked_g_c: 0.0 });
        let mut t = GrowTree {
            cfg,
            n,
            trunk,
            voxels,
            year: 0,
            reserve_g_c: 0.0,
            stem_g_c: 0.0,
            pool_g_c: 0.0,
            removed_g_c: 0.0,
        };
        let dbh = t.dbh_cm();
        t.reserve_g_c = t.cfg.reserve_init_fraction * carbon::reserve_cap_g_c(dbh, &t.cfg.carbon);
        t.pool_g_c = t.total_pool();
        t.prime_lag();
        t
    }

    /// A tree from an explicit voxel list `(ix, iy, iz, leaf_area_m2)` with the trunk
    /// column at `trunk`. Used by the tests to build a canopy by hand. The decision
    /// light is primed from the given state, as in [`GrowTree::seedling`].
    pub fn from_voxels(cfg: GrowConfig, trunk: (usize, usize), list: &[(usize, usize, usize, f64)]) -> GrowTree {
        cfg.validate();
        let n = cfg.n();
        let mut voxels = BTreeMap::new();
        for &(ix, iy, iz, la) in list {
            assert!(ix < n && iy < n && iz < cfg.nz, "voxel outside the domain");
            assert!(la >= 0.0 && la.is_finite(), "leaf area must be finite and ≥ 0");
            let v = Voxel { leaf_area_m2: la, lag_summer: 0.0, lag_sky: 0.0, wood_booked_g_c: 0.0 };
            voxels.insert(index(n, ix, iy, iz), v);
        }
        let mut t = GrowTree {
            cfg,
            n,
            trunk,
            voxels,
            year: 0,
            reserve_g_c: 0.0,
            stem_g_c: 0.0,
            pool_g_c: 0.0,
            removed_g_c: 0.0,
        };
        let dbh = t.dbh_cm();
        t.reserve_g_c = t.cfg.reserve_init_fraction * carbon::reserve_cap_g_c(dbh, &t.cfg.carbon);
        t.pool_g_c = t.total_pool();
        t.prime_lag();
        t
    }

    /// Reserve + stem + foliage carbon, g C.
    fn total_pool(&self) -> f64 {
        let leafc = self.cfg.carbon.lma_g_m2 * self.cfg.carbon.carbon_fraction;
        self.reserve_g_c + self.stem_g_c + leaf_pool(&self.voxels, leafc)
    }

    /// Owned voxels, leafy or wood.
    pub fn owned_count(&self) -> usize {
        self.voxels.len()
    }

    /// Leafy owned voxels.
    pub fn leafy_count(&self) -> usize {
        self.voxels.values().filter(|v| v.leaf_area_m2 > 0.0).count()
    }

    /// Owned voxels by linear id (`ix + n·(iy + n·iz)`), in id order.
    pub fn voxels(&self) -> &BTreeMap<usize, Voxel> {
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

    /// Reserve carbon, g C.
    pub fn reserve_g_c(&self) -> f64 {
        self.reserve_g_c
    }

    /// Stem carbon pool, g C.
    pub fn stem_g_c(&self) -> f64 {
        self.stem_g_c
    }

    /// Remove an owned voxel (a limb sawn off or an outer neighbour that died). The
    /// voxel is freed. Its leaf carbon leaves the foliage pool, and the wood carbon that
    /// was booked into the stem pool when it grew leaves the stem pool. A voxel that was
    /// never booked (the seedling, or one given by `from_voxels`) moves no wood. Both go
    /// to the removal pool, which the next year's ledger shows as `removed_g_c`. Used to
    /// test that inner voxels recover.
    pub fn remove_voxel(&mut self, ix: usize, iy: usize, iz: usize) -> bool {
        let Some(vx) = self.voxels.remove(&index(self.n, ix, iy, iz)) else {
            return false;
        };
        let cp = &self.cfg.carbon;
        let leaf = vx.leaf_area_m2 * cp.lma_g_m2 * cp.carbon_fraction;
        let wood = vx.wood_booked_g_c;
        self.stem_g_c -= wood;
        self.removed_g_c += leaf + wood;
        true
    }

    /// Top of the owned voxels, m. 0 when nothing is owned.
    pub fn height_m(&self) -> f64 {
        self.voxels
            .keys()
            .map(|&id| (decode(self.n, id).2 + 1) as f64 * self.cfg.voxel_m)
            .fold(0.0, f64::max)
    }

    /// DBH from height at the species H:D (`alloc::hd_ratio`), cm.
    pub fn dbh_cm(&self) -> f64 {
        let hd = self.hd();
        self.height_m() * 100.0 / hd
    }

    fn hd(&self) -> f64 {
        alloc::hd_ratio(&HdSpec::for_species(self.cfg.species), 0.0)
    }

    /// Advance one year and return its report.
    pub fn step(&mut self) -> YearReport {
        let v = self.cfg.voxel_m;
        let n = self.n;
        let cp = self.cfg.carbon.clone();
        let env = self.cfg.env.clone();
        let lp = self.cfg.leaf.clone();
        let w = self.cfg.light_ema_weight;
        let year = self.year + 1;
        let dc = self.cfg.dir_config();
        let mut dirs = summer_pass(&dc, self.cfg.seed, year as i32);
        dirs.extend(sky_pass(&dc, self.cfg.seed, year as i32));

        let h0 = self.height_m();
        let top_z = h0 + v;
        let dbh0 = self.dbh_cm();
        let rb = self.lateral_extent();
        let cap0 = carbon::reserve_cap_g_c(dbh0, &cp);

        // Constants of the carbon per m² of leaf.
        let leafc = cp.lma_g_m2 * cp.carbon_fraction;
        let build = carbon::foliage_build_g_c_per_m2(&cp);
        let cbr = carbon::branch_cost_g_c_per_m2(&cp);
        let maint = carbon::foliage_maint_g_c_per_m2_yr(&cp);
        let k_seed = alloc::extinction_g(self.cfg.leaf_projection_g, self.cfg.clumping, self.cfg.lad_seed_m2_m3);
        let la_seed = seed_leaf_area(&self.cfg);
        let fld = Field { k: self.extinction_field(), top_z, rb };

        // 1. Light on owned voxels. A leafy voxel absorbs with its own k. A leafless
        //    voxel's decision light is what it would absorb with a seedling's k.
        let ids: Vec<usize> = self.voxels.keys().copied().collect();
        let mut absorbed: Vec<PerPass<f64>> = Vec::with_capacity(ids.len());
        let mut decision: Vec<PerPass<f64>> = Vec::with_capacity(ids.len());
        for &id in &ids {
            let e = self.entering(&fld, self.centre(id), &dirs);
            let leafy = self.voxels[&id].leaf_area_m2 > 0.0;
            let kv = if leafy { fld.k[id] } else { k_seed };
            let f = absorb_factor(kv, v);
            let a = if leafy {
                pp(0.0, e.summer * f, e.sky * f)
            } else {
                pp(0.0, 0.0, 0.0)
            };
            let d = pp(0.0, e.summer * f, e.sky * f);
            absorbed.push(a);
            decision.push(d);
        }

        // Leaf area at the start of the year, per owned voxel (for the mean below).
        let start_la: Vec<f64> = ids.iter().map(|id| self.voxels[id].leaf_area_m2).collect();

        // 2. Decision-light EMA, per voxel.
        for (i, &id) in ids.iter().enumerate() {
            let vx = self.voxels.get_mut(&id).expect("owned id");
            vx.lag_summer = w * decision[i].summer + (1.0 - w) * vx.lag_summer;
            vx.lag_sky = w * decision[i].sky + (1.0 - w) * vx.lag_sky;
        }

        // Carbon earned and spent by the leafy voxels this year.
        let mut gross = 0.0;
        let mut maint_total = 0.0;
        let mut turnover = 0.0;
        for (i, &id) in ids.iter().enumerate() {
            let la = self.voxels[&id].leaf_area_m2;
            if la > 0.0 {
                let a = &absorbed[i];
                gross += carbon::cell_assimilation(a.summer + a.sky, la, Pass::Summer, &cp, &env);
                maint_total += la * maint;
                turnover += carbon::annual_turnover_g_c(la, &cp);
            }
        }
        // Carbon removed since the last year, booked here so the residual sees it.
        let removed = std::mem::take(&mut self.removed_g_c);

        // 3. Leaves per voxel, from the decision light.
        let mut dropped = 0usize;
        let mut regrown = 0usize;
        let mut litter = 0.0;
        let mut construction = 0.0;
        let mut leaf_new = 0.0;
        let mut regrow_cost = 0.0;
        for &id in &ids {
            let (la, lag) = {
                let vx = &self.voxels[&id];
                (vx.leaf_area_m2, pp(0.0, vx.lag_summer, vx.lag_sky))
            };
            if la > 0.0 {
                let pi = leaf::payback_g_c(&lag, la, &cp, &lp, &env);
                if pi < -lp.keep_margin_g_c {
                    litter += la * leafc;
                    self.voxels.get_mut(&id).expect("owned").leaf_area_m2 = 0.0;
                    dropped += 1;
                }
            } else {
                let pi = leaf::payback_g_c(&lag, la_seed, &cp, &lp, &env);
                if pi >= cbr * la_seed {
                    self.voxels.get_mut(&id).expect("owned").leaf_area_m2 = la_seed;
                    leaf_new += la_seed * leafc;
                    construction += la_seed * (build - leafc);
                    regrow_cost += la_seed * build;
                    regrown += 1;
                }
            }
        }

        // 4. Growth into free voxels face-adjacent to owned ones.
        let mut cand_set = BTreeSet::new();
        for &id in &ids {
            let (ix, iy, iz) = decode(n, id);
            for (dx, dy, dz) in NEIGHBOURS {
                let nx = wrap(ix as i64 + dx, n);
                let ny = wrap(iy as i64 + dy, n);
                let nzv = iz as i64 + dz;
                if nzv < 0 || nzv >= self.cfg.nz as i64 {
                    continue;
                }
                let nid = index(n, nx, ny, nzv as usize);
                if !self.voxels.contains_key(&nid) {
                    cand_set.insert(nid);
                }
            }
        }
        let mut cands: Vec<(f64, usize, PerPass<f64>)> = Vec::new();
        for &cid in &cand_set {
            let e = self.entering(&fld, self.centre(cid), &dirs);
            let f = absorb_factor(k_seed, v);
            let abs_c = pp(0.0, e.summer * f, e.sky * f);
            let pi_c = leaf::payback_g_c(&abs_c, la_seed, &cp, &lp, &env);
            if pi_c < cbr * la_seed {
                continue;
            }
            let (ix, iy, iz) = decode(n, cid);
            let z_top = (iz + 1) as f64 * v;
            let dh = (z_top - h0).max(0.0);
            let gap = (self.cfg.h_max_m - h0).max(self.cfg.h_min_gap_m);
            let reach_h = self.cfg.k_h * dh / gap;
            let dx = wrap_diff(ix, self.trunk.0, n) * v;
            let dy = wrap_diff(iy, self.trunk.1, n) * v;
            let m = la_seed * leafc;
            let reach_l = self.cfg.overhang.eval(dx * dx + dy * dy) * m;
            let score = pi_c - reach_h - reach_l;
            if score > 0.0 {
                cands.push((score, cid, abs_c));
            }
        }
        cands.sort_by(|a, b| b.0.partial_cmp(&a.0).expect("finite scores").then(a.1.cmp(&b.1)));
        let budget = (gross - maint_total - turnover - regrow_cost).max(0.0);
        let cost_each = (build + cbr) * la_seed;
        let mut spent = 0.0;
        let mut grown = 0usize;
        let mut branch = 0.0;
        for (_, cid, abs_c) in cands {
            if spent + cost_each > budget {
                break;
            }
            spent += cost_each;
            self.voxels.insert(
                cid,
                Voxel {
                    leaf_area_m2: la_seed,
                    lag_summer: abs_c.summer,
                    lag_sky: abs_c.sky,
                    wood_booked_g_c: la_seed * cbr,
                },
            );
            leaf_new += la_seed * leafc;
            construction += la_seed * (build - leafc);
            branch += la_seed * cbr;
            grown += 1;
        }

        // 5. Carbon: the surplus fills the reserve up to its cap, then the stem. A
        //    deficit draws the reserve, and the rest comes out of the stem (debt).
        let z = gross - maint_total - turnover - construction - leaf_new - branch;
        self.stem_g_c += branch;
        if z >= 0.0 {
            let add = z.min((cap0 - self.reserve_g_c).max(0.0));
            self.reserve_g_c += add;
            self.stem_g_c += z - add;
        } else {
            let take = (-z).min(self.reserve_g_c);
            self.reserve_g_c -= take;
            self.stem_g_c -= -z - take;
        }
        let pool_now = self.total_pool();
        let pool_delta = pool_now - self.pool_g_c;
        self.pool_g_c = pool_now;
        let residual = gross - maint_total - turnover - construction - litter - removed - pool_delta;

        self.year = year;
        let height = self.height_m();
        let dbh = self.dbh_cm();
        let mut crown_base = f64::INFINITY;
        let mut crown_r: f64 = 0.0;
        let mut leaf_area = 0.0;
        let mut leafy = 0usize;
        for (&id, vx) in &self.voxels {
            if vx.leaf_area_m2 > 0.0 {
                leafy += 1;
                leaf_area += vx.leaf_area_m2;
                let (ix, iy, iz) = decode(n, id);
                crown_base = crown_base.min(iz as f64 * v);
                let dx = wrap_diff(ix, self.trunk.0, n) * v;
                let dy = wrap_diff(iy, self.trunk.1, n) * v;
                crown_r = crown_r.max((dx * dx + dy * dy).sqrt());
            }
        }
        let crown_radius = if leafy > 0 { crown_r + self.cfg.crown_radius_gain * v } else { 0.0 };
        let crown_base = if leafy > 0 { crown_base } else { height };
        // Mean absorbed light per leaf area over the leaves that saw light this year
        // (the leafy voxels at the start of the year).
        let mut leafy_start_la = 0.0;
        let mut leafy_start_abs = 0.0;
        for (i, la0) in start_la.iter().enumerate() {
            if *la0 > 0.0 {
                leafy_start_la += la0;
                leafy_start_abs += absorbed[i].summer + absorbed[i].sky;
            }
        }
        let mean_abs = if leafy_start_la > 0.0 { leafy_start_abs / leafy_start_la } else { 0.0 };

        YearReport {
            year,
            height_m: height,
            dbh_cm: dbh,
            crown_base_m: crown_base,
            owned: self.voxels.len(),
            leafy,
            grown,
            regrown,
            dropped,
            crown_radius_m: crown_radius,
            leaf_area_m2: leaf_area,
            mean_absorbed_per_leaf_area: mean_abs,
            carbon: CarbonLedger {
                gross_g_c: gross,
                maintenance_g_c: maint_total,
                turnover_g_c: turnover,
                construction_g_c: construction,
                leaf_new_g_c: leaf_new,
                branch_g_c: branch,
                litter_g_c: litter,
                removed_g_c: removed,
                pool_delta_g_c: pool_delta,
                residual_g_c: residual,
            },
        }
    }

    /// Set the decision light of every voxel from the current state, so a tree built
    /// by hand starts in equilibrium with its light.
    fn prime_lag(&mut self) {
        let v = self.cfg.voxel_m;
        let dc = self.cfg.dir_config();
        let mut dirs = summer_pass(&dc, self.cfg.seed, 0);
        dirs.extend(sky_pass(&dc, self.cfg.seed, 0));
        let fld = Field { k: self.extinction_field(), top_z: self.height_m() + v, rb: self.lateral_extent() };
        let k_seed = alloc::extinction_g(self.cfg.leaf_projection_g, self.cfg.clumping, self.cfg.lad_seed_m2_m3);
        let ids: Vec<usize> = self.voxels.keys().copied().collect();
        for id in ids {
            let e = self.entering(&fld, self.centre(id), &dirs);
            let leafy = self.voxels[&id].leaf_area_m2 > 0.0;
            let kv = if leafy { fld.k[id] } else { k_seed };
            let f = absorb_factor(kv, v);
            let vx = self.voxels.get_mut(&id).expect("owned");
            vx.lag_summer = e.summer * f;
            vx.lag_sky = e.sky * f;
        }
    }

    /// Per-voxel extinction grid, m⁻¹. Leafy voxels only: wood does not shade.
    fn extinction_field(&self) -> Vec<f64> {
        let n = self.n;
        let v = self.cfg.voxel_m;
        let mut k = vec![0.0; n * n * self.cfg.nz];
        for (&id, vx) in &self.voxels {
            if vx.leaf_area_m2 > 0.0 {
                let lad = vx.leaf_area_m2 / (v * v * v);
                k[id] = alloc::extinction_g(self.cfg.leaf_projection_g, self.cfg.clumping, lad);
            }
        }
        k
    }

    fn centre(&self, id: usize) -> [f64; 3] {
        let v = self.cfg.voxel_m;
        let (ix, iy, iz) = decode(self.n, id);
        [(ix as f64 + 0.5) * v, (iy as f64 + 0.5) * v, (iz as f64 + 0.5) * v]
    }

    /// Half-width, m, of the box around the trunk that holds every owned voxel, with
    /// one voxel of margin. Capped at `side/2 − v`, so the box width is at most
    /// `side − 2v`: a ray crossing the box then never wraps onto a cell it already
    /// sampled. A crown that reaches the cap is truncated there, which only happens
    /// once its radius is about half the torus.
    fn lateral_extent(&self) -> f64 {
        let v = self.cfg.voxel_m;
        let n = self.n;
        let mut r: f64 = 0.0;
        for &id in self.voxels.keys() {
            let (ix, iy, _) = decode(n, id);
            let dx = wrap_diff(ix, self.trunk.0, n).abs();
            let dy = wrap_diff(iy, self.trunk.1, n).abs();
            r = r.max(dx.max(dy));
        }
        let side = n as f64 * v;
        ((r + 1.0) * v).min(0.5 * side - v)
    }

    /// Light entering a point from the given directions, per pass, mol PAR per m² of
    /// ground. The optical depth is the sum of `k·ds` along the ray through the
    /// extinction grid. The ray starts one voxel away, so a voxel's own leaves do not
    /// shade it.
    fn entering(&self, fld: &Field, p: [f64; 3], dirs: &[Direction]) -> PerPass<f64> {
        let mut e = pp(0.0, 0.0, 0.0);
        for d in dirs {
            let tau = self.optical_depth(fld, p, d.dir);
            let val = d.weight * (-tau).exp();
            match d.pass {
                Pass::Summer => e.summer += val,
                Pass::Sky => e.sky += val,
                Pass::Spring => {}
            }
        }
        e
    }

    /// Optical depth along the ray from `p` in direction `d`. Only the part of the ray
    /// inside the crown box and below the top of the march is sampled. Outside that box
    /// no owned voxel is present, so the cut is exact.
    fn optical_depth(&self, fld: &Field, p: [f64; 3], d: [f64; 3]) -> f64 {
        let v = self.cfg.voxel_m;
        let ds = 0.5 * v;
        let n = self.n as i64;
        let nz = self.cfg.nz as i64;
        let cx = (self.trunk.0 as f64 + 0.5) * v;
        let cy = (self.trunk.1 as f64 + 0.5) * v;
        let rb = fld.rb;
        let mut lo = f64::NEG_INFINITY;
        let mut hi = f64::INFINITY;
        if !clip(&mut lo, &mut hi, p[0], d[0], cx - rb, cx + rb)
            || !clip(&mut lo, &mut hi, p[1], d[1], cy - rb, cy + rb)
            || !clip(&mut lo, &mut hi, p[2], d[2], 0.0, fld.top_z)
        {
            return 0.0;
        }
        let mut tau = 0.0;
        let mut s = lo.max(v);
        while s <= hi {
            let x = p[0] + d[0] * s;
            let y = p[1] + d[1] * s;
            let z = p[2] + d[2] * s;
            let iz = (z / v).floor() as i64;
            if iz >= nz {
                break;
            }
            let ix = (x / v).floor() as i64;
            let iy = (y / v).floor() as i64;
            let idx = (ix.rem_euclid(n) as usize) + self.n * ((iy.rem_euclid(n) as usize) + self.n * iz as usize);
            tau += fld.k[idx] * ds;
            if tau > TAU_CAP {
                break;
            }
            s += ds;
        }
        tau
    }
}

/// Clip the parameter interval `[lo, hi]` of a ray `p0 + d·s` to the slab `[a, b]` on
/// one axis. Returns false when the ray misses the slab.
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

const NEIGHBOURS: [(i64, i64, i64); 6] = [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)];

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

fn pp(spring: f64, summer: f64, sky: f64) -> PerPass<f64> {
    PerPass { spring, summer, sky }
}

/// Fraction of a voxel's footprint light absorbed per unit entering light, times the
/// footprint area: `(1 − e^{−k·v}) · v²`.
fn absorb_factor(k: f64, v: f64) -> f64 {
    (1.0 - (-k * v).exp()) * v * v
}

/// Leaf area of one new voxel, m².
fn seed_leaf_area(cfg: &GrowConfig) -> f64 {
    cfg.lad_seed_m2_m3 * cfg.voxel_m.powi(3)
}

fn leaf_pool(voxels: &BTreeMap<usize, Voxel>, leafc: f64) -> f64 {
    voxels.values().map(|v| v.leaf_area_m2 * leafc).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A crown whose box would be wider than the torus must not sample a wrapped cell
    /// twice. A horizontal ray that crosses the whole box sees at most one traversal
    /// of the torus: its optical depth is at most `k · side`. Without the cap the box
    /// is 65 m wide on a 64 m torus, and the optical depth is 64.5 k.
    #[test]
    fn optical_depth_at_the_lateral_cap_does_not_double_count() {
        let cfg = GrowConfig::open_sky(5);
        let n = cfg.n();
        let v = cfg.voxel_m;
        let side = n as f64 * v;
        let trunk = (n / 2, n / 2);
        let mut list = Vec::new();
        for ix in 0..n {
            for iy in 0..n {
                list.push((ix, iy, 2, 0.5));
            }
        }
        let t = GrowTree::from_voxels(cfg, trunk, &list);
        let rb = t.lateral_extent();
        assert!(2.0 * rb <= side - 2.0 * v + 1e-12, "box width {} must be below the torus {}", 2.0 * rb, side);

        let fld = Field { k: t.extinction_field(), top_z: t.height_m() + v, rb };
        let k = fld.k[index(n, 0, 0, 2)];
        assert!(k > 0.0, "layer 2 is leafy");
        // Ray along +x, starting at the low edge of the box, inside layer 2.
        let cx = (trunk.0 as f64 + 0.5) * v;
        let cy = (trunk.1 as f64 + 0.5) * v;
        let p = [cx - rb, cy, 2.5 * v];
        let tau = t.optical_depth(&fld, p, [1.0, 0.0, 0.0]);
        assert!(tau > 0.0 && tau <= k * side + 1e-9, "tau {tau} must not exceed k·side = {}", k * side);
    }

    /// The real registry, as the CLI reads it.
    fn registry() -> crate::params::Registry {
        crate::params::Registry::parse(include_str!("../../tuning/registry.csv")).expect("registry parses")
    }

    fn params_with(sets: &str) -> Params {
        Params::parse(sets, &registry()).expect("test parameters resolve")
    }

    /// Voxel size changes the voxel counts: voxels per torus side, layers, and the whole
    /// domain. Halving the voxel side doubles each side count and multiplies the cell
    /// count by 8.
    /// The overhang curve never goes below zero, also past its last knot, where it
    /// extrapolates along a falling last segment.
    #[test]
    fn overhang_curve_is_floored_at_zero_past_the_last_knot() {
        let c = OverhangCurve::new(&[(0.0, 0.0), (25.0, 5.0), (100.0, 20.0), (400.0, 10.0)]);
        assert_eq!(c.eval(2048.0), 0.0, "the falling extrapolation would be about -45");
        assert!(c.eval(500.0) >= 0.0);
        assert!((c.eval(400.0) - 10.0).abs() < 1e-12, "knots are reproduced");
        let flat = OverhangCurve::new(&[(0.0, 3.0), (10.0, 3.0)]);
        assert_eq!(flat.eval(1000.0), 3.0);
    }

    /// The direction and geometry rows that were code constants reach the config, and
    /// invalid values are refused with an error, not a panic.
    #[test]
    fn direction_and_geometry_rows_are_read_and_checked() {
        let cfg = GrowConfig::from_params(1, &params_with("sky_directions = 20\nsummer_strata_per_hour = 2\nsun_min_alt_deg = 10\nsky_min_z = 0.1\nstart_height_m = 2.0\ndomain_depth_m = 20")).expect("valid values");
        assert_eq!((cfg.sky_directions, cfg.strata_per_hour), (20, 2));
        assert_eq!((cfg.sun_min_alt_deg, cfg.sky_min_z), (10.0, 0.1));
        assert_eq!((cfg.start_height_m, cfg.nz), (2.0, 40));
        let dc = cfg.dir_config();
        assert_eq!((dc.sky_directions, dc.strata_per_hour, dc.sun_min_alt_deg, dc.sky_min_z), (20, 2, 10.0, 0.1));
        // Refused either by the registry range (out of domain) or by the cross-row check.
        for bad in [
            "sky_directions = 9.5",
            "summer_strata_per_hour = 1.5",
            "sun_min_alt_deg = 90",
            "sky_min_z = 1",
            "start_height_m = 45",
            "domain_depth_m = 0",
        ] {
            let refused = Params::parse(bad, &registry())
                .map_or(true, |p| GrowConfig::from_params(1, &p).is_err());
            assert!(refused, "{bad} must be refused");
        }
    }

    #[test]
    fn voxel_size_change_alters_voxel_counts() {
        let coarse = GrowConfig::from_params(1, &params_with("voxel_m = 1.0")).expect("1 m voxels");
        let default = GrowConfig::from_params(1, &params_with("voxel_m = 0.5")).expect("0.5 m voxels");
        let fine = GrowConfig::from_params(1, &params_with("voxel_m = 0.25")).expect("0.25 m voxels");
        assert_eq!((coarse.n(), coarse.nz), (64, 40));
        assert_eq!((default.n(), default.nz), (128, 80));
        assert_eq!((fine.n(), fine.nz), (256, 160));
        let cells = |c: &GrowConfig| c.n() * c.n() * c.nz;
        assert_eq!(cells(&fine), 8 * cells(&default));
        assert_eq!(cells(&default), 8 * cells(&coarse));
        // The registry defaults reproduce open_sky exactly.
        let open = GrowConfig::open_sky(1);
        let from_registry = GrowConfig::from_params(1, &params_with("")).expect("registry defaults");
        assert_eq!((from_registry.n(), from_registry.nz), (open.n(), open.nz));
        assert_eq!(from_registry.overhang, open.overhang);
        assert!(GrowConfig::from_params(1, &params_with("voxel_m = 0.3")).is_err(), "0.3 m does not divide 64 m");
    }

    /// The sun scale multiplies the light, so the year-one absorbed light of a seedling
    /// (taken before any growth) scales linearly with it.
    #[test]
    fn sun_scale_scales_absorbed_light_linearly() {
        let year_one = |par: &str| {
            let cfg = GrowConfig::from_params(3, &params_with(par)).expect("sun scale resolves");
            GrowTree::seedling(cfg).step().mean_absorbed_per_leaf_area
        };
        let base = year_one("par_scale = 3.5");
        let doubled = year_one("par_scale = 7.0");
        assert!(base > 0.0, "the seedling must absorb light");
        assert!((doubled / base - 2.0).abs() < 1e-9, "ratio {} must be 2", doubled / base);
    }

    /// A flat knot set is a constant penalty at every distance. The default curve equals
    /// the old fixed form `k_L · (dx² + dy²)` at every distance, past the last knot too.
    #[test]
    fn flat_overhang_curve_is_the_constant_penalty() {
        let flat = OverhangCurve::new(&[(0.0, 0.3), (25.0, 0.3), (100.0, 0.3), (400.0, 0.3)]);
        for s in [0.0, 7.3, 25.0, 100.0, 399.0, 400.0, 2500.0] {
            assert_eq!(flat.eval(s), 0.3, "flat curve at s = {s}");
        }
        let default = OverhangCurve::default_curve();
        for s in [0.0, 1.0, 9.0, 25.0, 60.0, 100.0, 250.0, 400.0, 1000.0] {
            assert!((default.eval(s) - K_L_PLACEHOLDER * s).abs() < 1e-12, "default curve at s = {s}");
        }
        assert!(OverhangCurve::try_new(&[(0.0, 0.0), (0.0, 1.0)]).is_err(), "x must increase");
        assert!(OverhangCurve::try_new(&[(0.0, 0.0)]).is_err(), "needs two knots");
        assert!(OverhangCurve::try_new(&[(0.0, -1.0), (1.0, 1.0)]).is_err(), "y must be ≥ 0");
    }
}
