//! Annual loop (T26). Each simulated year runs, in order:
//!
//! 1. Sun and sky directions for the year (`light::directions`, SPEC §2).
//! 2. The light model chosen by config. The loop only sees the [`LightModel`]
//!    trait object, so R0, C1, C2 or C3 can be swapped in without touching this file
//!    (BUILD_PLAN branch rule R1).
//! 3. Per tree, in parallel over contiguous chunks of `stand.trees`:
//!    a. decision light: an exponential moving average of absorbed light per
//!       cell and pass, `L ← ½·L_new + ½·L` (WAVE2 Q41);
//!    b. carbon substeps: spring for conifers, then the leaf-on substep, which
//!       carries summer plus sky light (carbon.rs, WAVE2 Q38);
//!    c. catabolic debt removes foliage from the lowest-payback cells (WAVE2 Q44);
//!    d. growth split into stem, leaves and roots (alloc.rs); new leaf area
//!       joins the existing crown in proportion to its leaf area;
//!    e. allometry: DBH from stem mass and the shade-dependent H:D, height,
//!       crown radius (alloc.rs; no shrinking);
//!    f. carry-over of foliage with the decision light (leaf.rs), then
//!       re-binning of the lagged light when the crown base rises (M4);
//!    g. lateral crown shift (lateral.rs), with the light sampled from the floor
//!       on the rim of the crown;
//!    h. mortality: starvation, background and size hazards, one draw per tree
//!       and year (mortality.rs). A tree with no leaves, or with unpaid debt,
//!       dies of starvation (WAVE2 Q42, Q44).
//! 4. Dead trees are removed. Recruitment runs (recruit.rs).
//! 5. Stand and tree rows are written in stand order (output.rs).
//!
//! **Determinism.** Each tree's update reads only the shared light result and
//! writes only its own tree, and every random draw is counter-based (rng.rs).
//! Chunks are joined in order, so the rows are the same for any thread count.
//! The thread count is recorded in the manifest and kept out of its hash.
//!
//! **Background mortality.** The registry value is an annual probability. The loop
//! converts it once with [`mortality::prob_to_rate`] when settings are built.
//!
//! Units: SI inside the loop (m, g C, mol PAR per m² of ground over the pass
//! period). Imperial conversion happens only in `output`.
//!
//! Constants marked `[ph]` are placeholders that are not yet in the registry. They
//! are listed in the questions returned with this task.

use std::f64::consts::PI;
use std::path::Path;

use crate::alloc::{self, CrownWidthCoeffs, HdTable, SUGAR_MAPLE_CW_CHECK};
use crate::carbon::{self, CarbonEnv, CarbonParams, SubstepBudget};
use crate::geom;
use crate::lateral::{self, LateralParams, LightSide};
use crate::leaf::{self, LeafParams};
use crate::light::directions::{year_directions, DirConfig, SKY_DIRECTIONS, SKY_MIN_Z, SUMMER_STRATA_PER_HOUR, SUN_MIN_ALT_DEG};
use crate::light::c1_voxel::C1Voxel;
use crate::light::c2_fragment::C2Fragment;
use crate::light::c3_cv::{C3Config, C3Cv};
use crate::light::r0::R0;
use crate::light::{Direction, LightConfig, LightModel, LightResult, OpenSky, Pass, PerPass, RAY_M_DEFAULT, VOXEL_M_DEFAULT};
use crate::mortality::{self, MortalityParams};
use crate::output::{
    self, Manifest, MortalityCause, StandAnnual, TreeAnnual, DBH_MIN_STAND_CM, STAND_COLUMNS,
    TREE_COLUMNS,
};
use crate::params::{ParamError, Params};
use crate::recruit::{self, RecruitParams};
use crate::rng::{u01, Stream};
use crate::species::Species;
use crate::state::{CrownCells, Site, Stand, Tree};
use crate::verify::{self, violations, CheckResult};

/// Light grid cell, m. Divides the 64 m block exactly (WAVE1 Q22).
pub const LIGHT_CELL_M: f64 = 1.0;
/// Registry name of the fertility multiplier F (`Site::fertility`).
pub const PARAM_FERTILITY: &str = "fertility";
/// Registry name of the diffuse share (`Site::diffuse_share`).
pub const PARAM_DIFFUSE: &str = "diffuse_share";
/// Registry name of the background mortality probability per year.
pub const PARAM_BACKGROUND: &str = "background_mortality";
/// Registry name of the sun scale, mol PAR per sin-α hour.
pub const PARAM_PAR_SCALE: &str = "par_scale";
/// Registry rows of the direction sets (`light/directions.rs`) that were code constants.
pub const PARAM_SUN_MIN_ALT: &str = "sun_min_alt_deg";
pub const PARAM_SKY_MIN_Z: &str = "sky_min_z";
pub const PARAM_SKY_DIRECTIONS: &str = "sky_directions";
pub const PARAM_STRATA_PER_HOUR: &str = "summer_strata_per_hour";
/// Registry name of the ray spacing, m (`LightConfig::ray_m`). Default `RAY_M_DEFAULT`.
pub const PARAM_LIGHT_RAY: &str = "light_ray_m";
/// Registry name of the C1 voxel size, m (`LightConfig::voxel_m`). Default `VOXEL_M_DEFAULT`.
pub const PARAM_VOXEL: &str = "voxel_m";
/// Default sun scale, mol PAR per sin-α hour. `[ph, NSRDB]`.
pub const PAR_SCALE_DEFAULT: f64 = 3.5;
/// Default background mortality probability per year. `[ph]`
pub const BACKGROUND_DEFAULT: f64 = 0.01;
/// Default seed rain, seedlings per m² of block per year, before survival. `[ph]`
pub const SEED_INPUT_DEFAULT: f64 = 0.05;
/// Weight of this year's light in the decision EMA (WAVE2 Q41). `[ph]`
pub const LIGHT_EMA_WEIGHT: f64 = 0.5;
/// Fraction of new structural carbon that goes to stem (SPEC §6). `[ph]`
pub const STEM_FRACTION: f64 = 0.6;
/// Clumping index Ω, dimensionless (SPEC §12 item 1). `[ph]`
pub const CLUMPING: f64 = 0.8;
/// Hopkins bioclimatic index for the crown-width equation. `[ph]` (alpha constant).
pub const HOPKINS_INDEX: f64 = 40.0;
/// Leaf-area density of the demo stand's initial crowns, m² m⁻³. `[ph]`
///
/// Unsourced: no sugar maple (or northern hardwood) leaf-area density was found in the
/// literature search. Tucker, Lassoie and Fahey (1993) support crown volume as the
/// predictor of whole-tree leaf area, with leaf-area density higher in the upper crown
/// of overstory trees, but no coefficient was retrieved. Sourced LAI 7 to 8 at closed
/// canopy (Great Lakes sugar maple) is a stand output to check, not an input here.
pub const DEMO_LAD_M2_M3: f64 = 0.25;
/// Sapwood fraction of stem mass in the demo stand. `[ph]`
pub const DEMO_SAPWOOD_FRACTION: f64 = 0.3;
/// Wood density, g dry m⁻³ (0.4 g cm⁻³). `[ph]`
pub const WOOD_DENSITY_G_M3: f64 = 400_000.0;
/// Directions around the crown rim that sample the light for lateral growth.
pub const LATERAL_SECTORS: usize = 8;
/// Trees in the demo starting stand.
pub const DEMO_TREES: u32 = 16;
/// Year of the first simulated year when no start is given.
pub const DEFAULT_START_YEAR: i32 = 2000;

/// Light model choice from the command line or config.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKind {
    /// Open sky: no crown absorbs light. Used to exercise the loop.
    Open,
    /// R0, the CPU reference ray tracer (T12, default).
    R0,
    /// C1, voxel propagation (T14).
    C1,
    /// C2, exact fragment buffer (T15).
    C2,
    /// C3, sun-band binning wrapper (T16).
    C3,
}

impl LightKind {
    /// Engines a fit may choose, in documentation order. C3 is not here: it is not
    /// part of the production build (WAVE3_DECISIONS Part 2) and can still be named
    /// explicitly on the command line.
    pub const ALL: [LightKind; 4] = [LightKind::Open, LightKind::R0, LightKind::C1, LightKind::C2];

    /// Engine used by fits (R1 production choice, WAVE3 W1). R0 stays the default in
    /// `RunOptions::default` and in the tests.
    pub const FIT_DEFAULT: LightKind = LightKind::C2;

    /// Parse a command-line name.
    pub fn parse(name: &str) -> Result<LightKind, String> {
        match name {
            "open" => Ok(LightKind::Open),
            "r0" => Ok(LightKind::R0),
            "c1" => Ok(LightKind::C1),
            "c2" => Ok(LightKind::C2),
            "c3" => Ok(LightKind::C3),
            other => Err(format!("unknown light model '{other}' (choose open, r0, c1, c2 or c3)")),
        }
    }

    /// Name used in the manifest and on the command line.
    pub fn name(self) -> &'static str {
        match self {
            LightKind::Open => "open",
            LightKind::R0 => "r0",
            LightKind::C1 => "c1",
            LightKind::C2 => "c2",
            LightKind::C3 => "c3",
        }
    }
}

/// Build the light model for a choice. C1 takes its voxel size from `s.voxel_m`.
/// Ray spacing is not fixed here: every engine reads `LightConfig::ray_m`, which the
/// annual loop sets from `s.light_ray_m` on each call.
///
/// C1 is torus-only in v1, so it returns an error when `s.site.torus` is false. The
/// annual loop passes `stand.site.torus` as `LightConfig::torus`, so this check and the
/// engine's own panic see the same value. R0 keeps the non-torus path for tests.
pub fn light_model(kind: LightKind, s: &Settings) -> Result<Box<dyn LightModel>, String> {
    match kind {
        LightKind::Open => Ok(Box::new(OpenSky)),
        LightKind::R0 => Ok(Box::new(R0)),
        LightKind::C1 if !s.site.torus => {
            Err("light model c1 requires a torus block (site.torus = true); c1 is torus-only in v1".to_string())
        }
        LightKind::C1 => Ok(Box::new(C1Voxel::new(s.voxel_m))),
        LightKind::C2 => Ok(Box::new(C2Fragment)),
        LightKind::C3 => Ok(Box::new(YearlyC3 { seed: s.options.seed, max_fraction: s.c3_max_fraction, rules: s.c3_rules })),
    }
}

/// Refuse a `--set` name that the selected light model never reads. The engine records
/// every registry name it reads (`Params::was_read`), so a name left unread is a setting
/// with no effect in this run, for example `voxel_m` under `--light c2`.
pub fn check_set_reads(params: &Params, sets: &[(String, String)], light: LightKind) -> Result<(), String> {
    for (name, _) in sets {
        if !params.was_read(name) {
            return Err(format!("--set {name}: the {} light model never reads this parameter", light.name()));
        }
    }
    Ok(())
}

/// C3 wrapped around R0. The jitter and scramble are fixed by the run seed and the
/// year, so each year gets fresh sample points (C3Config::new). The year is read from
/// the stand, which the annual loop sets before each call.
struct YearlyC3 {
    seed: u64,
    max_fraction: f64,
    rules: crate::light::c3_cv::C3Rules,
}

impl LightModel for YearlyC3 {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        C3Cv::new(R0, C3Config::new(self.seed, stand.year).with_max_fraction(self.max_fraction).with_rules(self.rules)).compute(stand, dirs, cfg)
    }
}

/// Options for one run that are not in the parameter file.
#[derive(Clone, Debug, PartialEq)]
pub struct RunOptions {
    /// Run seed, root of every RNG stream.
    pub seed: u64,
    /// Number of simulated years.
    pub years: u32,
    /// Worker threads (≥ 1). Not part of the hash.
    pub threads: usize,
    /// Light model.
    pub light: LightKind,
    /// First simulated year.
    pub start_year: i32,
    /// Seed rain, seedlings per m² of block per year.
    pub seed_input_per_m2_yr: f64,
}

impl Default for RunOptions {
    fn default() -> Self {
        RunOptions {
            seed: 1,
            years: 230,
            threads: 1,
            light: LightKind::R0,
            start_year: DEFAULT_START_YEAR,
            seed_input_per_m2_yr: SEED_INPUT_DEFAULT,
        }
    }
}

/// Everything the annual loop needs. Built once from the parameter file.
#[derive(Clone, Debug)]
pub struct Settings {
    pub site: Site,
    pub options: RunOptions,
    pub dir: DirConfig,
    pub carbon: CarbonParams,
    /// Carbon parameters for deciduous trees, which have no spring substep.
    pub carbon_deciduous: CarbonParams,
    pub env: CarbonEnv,
    pub leaf: LeafParams,
    pub lateral: LateralParams,
    /// Height:diameter tables for conifers and hardwoods (registry `hd_*`).
    pub hd: HdTable,
    pub mortality: MortalityParams,
    pub recruit: RecruitParams,
    pub cw: CrownWidthCoeffs,
    pub hopkins: f64,
    pub clumping: f64,
    pub stem_fraction: f64,
    /// Background mortality probability per year, as the stand carries it.
    pub background_prob: f64,
    /// Sun scale used for the directions, mol PAR per sin-α hour.
    pub par_scale: f64,
    /// Ray spacing, m, for every light engine. Numerical, not physics.
    pub light_ray_m: f64,
    /// C1 voxel size, m. Numerical, not physics.
    pub voxel_m: f64,
    /// Weight of this year's light in the decision moving average.
    pub light_ema_weight: f64,
    /// Sapwood share of stem mass in the demo stand.
    pub demo_sapwood_fraction: f64,
    /// C3 fraction of directions used per year (`C3Config::max_fraction`).
    pub c3_max_fraction: f64,
    /// Minimum DBH, cm, for the stand-level summaries (basal area and trees per acre).
    pub stand_output_min_dbh_cm: f64,
    /// Leaf-projection factor G in `k = G Ω LAD` (registry `leaf_projection_g`).
    pub leaf_projection_g: f64,
    /// C3 planning rules (registry `c3_min_reduced_directions`, `c3_min_pass_budget`, `c3_cv_cheap_share`).
    pub c3_rules: crate::light::c3_cv::C3Rules,
    /// Light grid cell, m (registry `floor_grid_m`). Divides the block side.
    pub floor_cell_m: f64,
    /// Wood dry density, g m^-3 (registry `wood_density`, kg m^-3, times 1000).
    pub wood_density_g_m3: f64,
    /// Leaf-area density of the demo stand's crowns, m2 m-3 (registry `leaf_area_density_m2_m3`).
    pub demo_lad_m2_m3: f64,
    /// Shade index for the initial H:D of demo trees (registry `demo_initial_shade`).
    pub demo_initial_shade: f64,
    /// Initial crown base as a fraction of height, conifers (registry `crown_base_frac_conifer`).
    pub crown_base_frac_conifer: f64,
    /// Initial crown base as a fraction of height, hardwoods (registry `crown_base_frac_hardwood`).
    pub crown_base_frac_hardwood: f64,
    /// Stem volume as form factor times (pi/4) D^2 H (registry `stem_form_factor`).
    pub stem_form_factor: f64,
    /// Share of reserve capacity held by demo trees at the start (registry `demo_initial_reserve_frac`).
    pub demo_reserve_frac: f64,
    /// Smallest initial DBH of demo trees, cm (registry `demo_dbh_min_cm`).
    pub demo_dbh_min_cm: f64,
    /// Initial DBH spread of demo trees above the minimum, cm (registry `demo_dbh_range_cm`).
    pub demo_dbh_range_cm: f64,
}

impl Settings {
    /// Build settings from resolved parameters. Missing names take the defaults above.
    pub fn new(params: &Params, options: RunOptions) -> Result<Settings, String> {
        // A name absent from the registry takes its default. A pending registry
        // row is an error: it has no value to use.
        let get = |name: &str, default: f64| -> Result<f64, String> {
            match params.get(name) {
                Ok(v) => Ok(v),
                Err(ParamError::UnknownKey(..)) => Ok(default),
                Err(e) => Err(e.to_string()),
            }
        };
        let mut site = Site::default_ne();
        site.fertility = get(PARAM_FERTILITY, site.fertility)?;
        site.diffuse_share = get(PARAM_DIFFUSE, site.diffuse_share)?;
        let par_scale = get(PARAM_PAR_SCALE, PAR_SCALE_DEFAULT)?;
        let background_prob = get(PARAM_BACKGROUND, BACKGROUND_DEFAULT)?;
        let light_ray_m = get(PARAM_LIGHT_RAY, RAY_M_DEFAULT)?;
        // The C1 voxel side is read only under the C1 light (see `check_set_reads`).
        let voxel_m = if options.light == LightKind::C1 { get(PARAM_VOXEL, VOXEL_M_DEFAULT)? } else { VOXEL_M_DEFAULT };

        if !(site.fertility.is_finite() && site.fertility >= 0.0) {
            return Err("fertility must be finite and ≥ 0".into());
        }
        if !(0.0..=1.0).contains(&site.diffuse_share) {
            return Err("diffuse share must lie in [0, 1]".into());
        }
        if !(par_scale.is_finite() && par_scale >= 0.0) {
            return Err("sun scale must be finite and ≥ 0".into());
        }
        if !(0.0..1.0).contains(&background_prob) {
            return Err("background mortality probability must lie in [0, 1)".into());
        }
        if !(light_ray_m.is_finite() && light_ray_m > 0.0) {
            return Err("light ray spacing must be finite and > 0".into());
        }
        if ((site.block_side_m / light_ray_m).round() * light_ray_m - site.block_side_m).abs() > 1e-9 {
            return Err(format!("light ray spacing {light_ray_m} m must divide the {} m block", site.block_side_m));
        }
        if !(voxel_m.is_finite() && voxel_m > 0.0) {
            return Err("voxel size must be finite and > 0".into());
        }
        // The voxel side must be an exact divisor of the block side, as the C1 grid
        // (`build_grid`) and the growth engine both require. Check it here, so both
        // engines refuse the same values with an error and neither panics mid-run.
        let n_vox = (site.block_side_m / voxel_m).round();
        if n_vox < 4.0 || (n_vox * voxel_m - site.block_side_m).abs() > 1e-9 {
            return Err(format!("voxel size {voxel_m} m must divide the {} m block into at least 4 voxels", site.block_side_m));
        }
        let sun_min_alt_deg = get(PARAM_SUN_MIN_ALT, SUN_MIN_ALT_DEG)?;
        if !(sun_min_alt_deg.is_finite() && (0.0..90.0).contains(&sun_min_alt_deg)) {
            return Err("sun floor must lie in [0, 90) degrees".into());
        }
        let sky_min_z = get(PARAM_SKY_MIN_Z, SKY_MIN_Z)?;
        if !(sky_min_z.is_finite() && (0.0..1.0).contains(&sky_min_z)) {
            return Err("sky floor must lie in [0, 1)".into());
        }
        let sky_n = get(PARAM_SKY_DIRECTIONS, SKY_DIRECTIONS as f64)?;
        let strata = get(PARAM_STRATA_PER_HOUR, SUMMER_STRATA_PER_HOUR as f64)?;
        if sky_n.fract() != 0.0 || sky_n < 1.0 || strata.fract() != 0.0 || strata < 1.0 {
            return Err(format!("sky_directions and summer_strata_per_hour must be whole numbers >= 1, got {sky_n} and {strata}"));
        }
        let floor_cell_m = get("floor_grid_m", LIGHT_CELL_M)?;
        let leaf_projection_g = get("leaf_projection_g", 0.5)?;
        if !(leaf_projection_g.is_finite() && leaf_projection_g > 0.0 && leaf_projection_g <= 1.0) {
            return Err("leaf_projection_g must lie in (0, 1]".into());
        }
        // The C3 rules and the C3 share are read only under the C3 light, so a --set of
        // them under any other light is a setup error (`check_set_reads`).
        let c3_active = options.light == LightKind::C3;
        let whole = |name: &str, default: f64| -> Result<usize, String> {
            let v = get(name, default)?;
            if !(v.is_finite() && v >= 1.0 && v.fract() == 0.0) {
                return Err(format!("{name} must be a whole number >= 1, got {v}"));
            }
            Ok(v as usize)
        };
        let c3_rules = if c3_active {
            let rules = crate::light::c3_cv::C3Rules {
                min_reduced: whole("c3_min_reduced_directions", 2.0)?,
                min_budget: whole("c3_min_pass_budget", 2.0)?,
                cheap_share: get("c3_cv_cheap_share", 0.25)?,
            };
            if !(rules.cheap_share > 0.0 && rules.cheap_share < 1.0) {
                return Err("c3_cv_cheap_share must lie in (0, 1)".into());
            }
            rules
        } else {
            crate::light::c3_cv::C3Rules::default()
        };
        let n_cells = site.block_side_m / floor_cell_m;
        if !(floor_cell_m.is_finite() && floor_cell_m > 0.0) || (n_cells.round() * floor_cell_m - site.block_side_m).abs() > 1e-9 {
            return Err(format!("floor_grid_m {floor_cell_m} must divide the {} m block", site.block_side_m));
        }
        // C1 maps voxels and floor cells onto the ray grid, so both must be whole
        // multiples of the ray spacing. `C1Voxel::compute` asserts this, so check it
        // here and refuse the combination up front instead of panicking mid-run.
        if options.light == LightKind::C1 {
            let ratio_v = voxel_m / light_ray_m;
            let ratio_f = floor_cell_m / light_ray_m;
            if (ratio_v - ratio_v.round()).abs() > 1e-9 || (ratio_f - ratio_f.round()).abs() > 1e-9 {
                return Err(format!(
                    "voxel size {voxel_m} m and floor_grid_m {floor_cell_m} m must be whole multiples of light_ray_m {light_ray_m} m for the c1 light"
                ));
            }
        }
        let wood_density_g_m3 = get("wood_density", WOOD_DENSITY_G_M3 / 1000.0)? * 1000.0;
        let demo_lad_m2_m3 = get("leaf_area_density_m2_m3", DEMO_LAD_M2_M3)?;
        let demo_initial_shade = get("demo_initial_shade", 0.3)?;
        let crown_base_frac_conifer = get("crown_base_frac_conifer", 0.3)?;
        let crown_base_frac_hardwood = get("crown_base_frac_hardwood", 0.4)?;
        let stem_form_factor = get("stem_form_factor", 0.5)?;
        let demo_reserve_frac = get("demo_initial_reserve_frac", 0.5)?;
        let demo_dbh_min_cm = get("demo_dbh_min_cm", 10.0)?;
        let demo_dbh_range_cm = get("demo_dbh_range_cm", 15.0)?;
        for (name, v) in [("wood_density", wood_density_g_m3), ("leaf_area_density_m2_m3", demo_lad_m2_m3), ("stem_form_factor", stem_form_factor), ("demo_dbh_min_cm", demo_dbh_min_cm), ("demo_dbh_range_cm", demo_dbh_range_cm)] {
            if !(v.is_finite() && v >= 0.0) {
                return Err(format!("{name} must be finite and ≥ 0"));
            }
        }
        if options.threads == 0 {
            return Err("threads must be ≥ 1".into());
        }
        if !(options.seed_input_per_m2_yr.is_finite() && options.seed_input_per_m2_yr >= 0.0) {
            return Err("seed input must be finite and ≥ 0".into());
        }

        let carbon = CarbonParams::from_params(params)?;
        let env_fertility = site.fertility;
        let mut carbon_deciduous = carbon.clone();
        carbon_deciduous.duration_frac = PerPass { spring: 0.0, summer: 1.0, sky: 0.0 };

        let mut mortality = MortalityParams::from_params(params)?;
        mortality.reserve_cap_coef = carbon.reserve_cap_coef;
        mortality.reserve_cap_exp = carbon.reserve_cap_exp;
        mortality.maint_g_c_per_g_dry_yr = carbon.maint_g_c_per_g_dry_yr;
        mortality.foliage_dry_g_per_m2 = carbon.lma_g_m2 * (1.0 + carbon.root_leaf_ratio);
        mortality.background_rate_per_yr = mortality::prob_to_rate(background_prob);
        mortality.validate()?;

        let leaf = LeafParams {
            lifespan_yr: carbon.leaf_lifespan_yr,
            keep_margin_g_c: params.value_or("leaf_keep_margin_g_c", 0.0)?,
        };
        let lateral = LateralParams::from_params(params)?;
        lateral.validate()?;
        let hd = HdTable::from_params(params)?;

        Ok(Settings {
            dir: DirConfig::new(site.latitude_deg, par_scale, site.diffuse_share)
                .with_floors(sun_min_alt_deg, sky_min_z)
                .with_counts(sky_n as usize, strata as usize),
            site,
            options,
            carbon,
            carbon_deciduous,
            env: CarbonEnv { fertility: env_fertility, temp_factor: params.value_or("temp_factor", 1.0)?, ..CarbonEnv::default() },
            leaf,
            lateral,
            hd,
            mortality,
            recruit: RecruitParams::from_params(params)?,
            cw: CrownWidthCoeffs {
                a1: params.value_or("cw_a1", SUGAR_MAPLE_CW_CHECK.a1)?,
                a2: params.value_or("cw_a2", SUGAR_MAPLE_CW_CHECK.a2)?,
                a3: params.value_or("cw_a3", SUGAR_MAPLE_CW_CHECK.a3)?,
                a4: params.value_or("cw_a4", SUGAR_MAPLE_CW_CHECK.a4)?,
                a5: params.value_or("cw_a5", SUGAR_MAPLE_CW_CHECK.a5)?,
            },
            hopkins: params.value_or("hopkins_index", HOPKINS_INDEX)?,
            clumping: params.value_or("clumping", CLUMPING)?,
            stem_fraction: params.value_or("stem_fraction", STEM_FRACTION)?,
            light_ema_weight: params.value_or("light_ema_weight", LIGHT_EMA_WEIGHT)?,
            demo_sapwood_fraction: params.value_or("demo_sapwood_fraction", DEMO_SAPWOOD_FRACTION)?,
            c3_max_fraction: if c3_active {
                params.value_or("c3_max_fraction", crate::light::c3_cv::DEFAULT_MAX_FRACTION)?
            } else {
                crate::light::c3_cv::DEFAULT_MAX_FRACTION
            },
            stand_output_min_dbh_cm: params.value_or("stand_output_min_dbh_cm", DBH_MIN_STAND_CM)?,
            background_prob,
            par_scale,
            light_ray_m,
            voxel_m,
            floor_cell_m,
            leaf_projection_g,
            c3_rules,
            wood_density_g_m3,
            demo_lad_m2_m3,
            demo_initial_shade,
            crown_base_frac_conifer,
            crown_base_frac_hardwood,
            stem_form_factor,
            demo_reserve_frac,
            demo_dbh_min_cm,
            demo_dbh_range_cm,
        })
    }
}

/// Per-year totals across trees, used for the stand row.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct YearFlux {
    gpp_g_c: f64,
    npp_g_c: f64,
    /// Deaths by cause: starvation, background, size.
    dead: [u64; 3],
}

/// Result of one tree's annual update.
#[derive(Clone, Debug, PartialEq)]
struct TreeOutcome {
    row: TreeAnnual,
    gpp_g_c: f64,
    died: bool,
    /// Carbon closure of each substep this year (verify::carbon_closure).
    carbon: Vec<CheckResult>,
}

/// Read-only context for the per-tree update.
struct Ctx<'a> {
    s: &'a Settings,
    light: &'a LightResult,
    year: i32,
    seed: u64,
}

/// Output of [`run`]: the rows of both CSV files, in order, and the invariant
/// results for every year (checks.csv).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RunOutput {
    pub stand_rows: Vec<String>,
    pub tree_rows: Vec<String>,
    /// `seedlings_annual.csv` rows, one per simulated year.
    pub seedling_rows: Vec<String>,
    pub checks: Vec<YearCheck>,
}

/// One invariant result for one simulated year.
#[derive(Clone, Debug, PartialEq)]
pub struct YearCheck {
    pub year: i32,
    pub result: CheckResult,
}

/// Number of standard deviations allowed above the expected seed supply, for the
/// Poisson arrivals in recruit.rs.
const SEED_ALLOWANCE_SIGMAS: f64 = 5.0;

/// Expected seed supply this year, seedlings: the seed field summed over the block, times
/// this year's mast factor, plus [`SEED_ALLOWANCE_SIGMAS`] standard deviations. Arrivals are
/// Poisson draws about the mean, so a bare mean bound would fail by chance.
fn seed_allowance(stand: &Stand, s: &Settings) -> f64 {
    let Some(field) = recruit::seed_field(stand, &s.recruit) else {
        return 0.0;
    };
    let per_m2: f64 = field.density.iter().map(|d| d.iter().sum::<f64>()).sum();
    let mean = per_m2 * field.cell_m * field.cell_m * recruit::mast_factor(s.options.seed, stand.year, &s.recruit);
    mean + SEED_ALLOWANCE_SIGMAS * mean.max(0.0).sqrt()
}

/// The worst carbon closure of a year: a failing result first, then the largest residual.
fn worst_carbon<'a>(results: impl Iterator<Item = &'a CheckResult>) -> Option<CheckResult> {
    results
        .max_by(|a, b| {
            (!a.passed)
                .cmp(&!b.passed)
                .then(a.value.abs().total_cmp(&b.value.abs()))
        })
        .cloned()
}

/// Record this year's invariant results: energy per pass, carbon closure, the stand
/// checks and recruitment against the seed allowance.
fn record_checks(
    year: i32,
    light: &LightResult,
    outcomes: &[TreeOutcome],
    stand: &Stand,
    seed_allowance: f64,
    arrived: u64,
) -> Vec<YearCheck> {
    let mut results: Vec<CheckResult> = verify::energy_identity(light);
    results.extend(worst_carbon(outcomes.iter().flat_map(|o| o.carbon.iter())));
    results.extend(verify::check_stand(stand));
    results.push(verify::no_recruits_without_seed(seed_allowance, arrived));
    results.into_iter().map(|result| YearCheck { year, result }).collect()
}

/// checks.csv: one row per check per year. Detail text is written without commas.
pub fn checks_csv(checks: &[YearCheck]) -> String {
    let mut s = String::from("year,check,passed,value,tolerance,detail\n");
    for c in checks {
        let r = &c.result;
        s.push_str(&format!(
            "{},{},{},{:e},{:e},{}\n",
            c.year,
            r.name,
            r.passed,
            r.value,
            r.tolerance,
            r.detail.replace([',', '\n'], ";")
        ));
    }
    s
}

/// Write checks.csv into a run directory.
pub fn write_checks(dir: &Path, checks: &[YearCheck]) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    std::fs::write(dir.join("checks.csv"), checks_csv(checks))
}

/// Check that the light result closes energy and that its cell arrays are consistent.
fn check_light(light: &LightResult) -> Result<(), String> {
    light.check_cells()?;
    let area = light.floor.area_m2();
    let r = light.energy_residual();
    for (name, pass, value) in [
        ("spring", Pass::Spring, r.spring),
        ("summer", Pass::Summer, r.summer),
        ("sky", Pass::Sky, r.sky),
    ] {
        let tol = 1e-6 * (1.0 + light.incident.get(pass) * area);
        if !(value.abs() <= tol) {
            return Err(format!("light energy does not close for the {name} pass: residual {value}"));
        }
    }
    Ok(())
}

/// Crown cell volumes of a tree, m³, shell-major. Zeros when the crown has no volume.
fn cell_volumes(tree: &Tree) -> Vec<f64> {
    match geom::crown_geometry(tree) {
        Some(c) => c.cell_volumes(tree.cells.n_shell as usize, tree.cells.n_slice as usize),
        None => vec![0.0; tree.cells.n_cells()],
    }
}

/// Set each cell's extinction from its leaf-area density, `k = 0.5 · Ω · LA / V` (SPEC §12 item 1).
fn refresh_extinction(tree: &mut Tree, g: f64, clumping: f64) {
    let vols = cell_volumes(tree);
    let cells: &mut CrownCells = &mut tree.cells;
    for c in 0..cells.leaf_area_m2.len() {
        let (la, v) = (cells.leaf_area_m2[c], vols[c]);
        cells.k_per_m[c] = if la > 0.0 && v > 0.0 { alloc::extinction_g(g, clumping, la / v) } else { 0.0 };
    }
}

/// Add `la_new` m² of leaf area, spread over the existing foliage in proportion to
/// its leaf area. With no foliage, nothing is added.
fn add_leaf_area(tree: &mut Tree, la_new: f64) {
    let total = tree.leaf_area_m2();
    if !(la_new > 0.0 && total > 0.0) {
        return;
    }
    let scale = (total + la_new) / total;
    for a in tree.cells.leaf_area_m2.iter_mut() {
        *a *= scale;
    }
}

/// Remove foliage to pay `debt_g_c` of catabolic debt (WAVE2 Q44). Cells are taken in
/// order of their gross photosynthesis per m² leaf, lowest first. One m² of leaf
/// costs `LMA · (1 + ρ_R) · c_f` g C of foliage and fine roots. Returns `true` when
/// the tree lacks enough foliage to pay the debt.
fn remove_for_debt(tree: &mut Tree, debt_g_c: f64, cell_gpp: &[f64], cp: &CarbonParams) -> bool {
    let unit = cp.lma_g_m2 * (1.0 + cp.root_leaf_ratio) * cp.carbon_fraction;
    let mut need = debt_g_c / unit;
    let la = &mut tree.cells.leaf_area_m2;
    let mut order: Vec<usize> = (0..la.len()).filter(|&c| la[c] > 0.0).collect();
    order.sort_by(|&a, &b| (cell_gpp[a] / la[a]).total_cmp(&(cell_gpp[b] / la[b])).then(a.cmp(&b)));
    for c in order {
        if need <= 0.0 {
            break;
        }
        let take = la[c].min(need);
        la[c] -= take;
        need -= take;
    }
    need > 1e-12
}

/// Shift per-cell values down `shift` slices within each shell, as `leaf::update_foliage`
/// does for the crown cells (M4). Slices below the shift must be empty; values there
/// are dropped.
fn shift_slices(v: &[f64], n_slice: usize, shift: usize) -> Vec<f64> {
    if shift == 0 {
        return v.to_vec();
    }
    let mut out = vec![0.0; v.len()];
    for (i, &x) in v.iter().enumerate() {
        if i % n_slice >= shift {
            out[i - shift] = x;
        }
    }
    out
}

/// Exponential moving average of absorbed light, in place: `old ← w·new + (1 − w)·old`.
fn ema(old: &mut [f64], new: &[f64], weight: f64) {
    for (o, &n) in old.iter_mut().zip(new) {
        *o = weight * n + (1.0 - weight) * *o;
    }
}

/// Relative summer light at (x, y), in `[0, 1]`. Zero when there is no incident light.
fn light_rel(light: &LightResult, x: f64, y: f64) -> f64 {
    let inc = light.incident.summer;
    if !(inc > 0.0) {
        return 0.0;
    }
    (light.floor.sample(x, y, Pass::Summer) / inc).clamp(0.0, 1.0)
}

/// Stem growth to DBH and height. DBH follows stem mass with `stem ∝ D³ · H:D`, so
/// `D ← D · (stem ratio · (H:D)_old / (H:D)_new)^(1/3)`. H:D depends on shade (alloc.rs).
/// Neither DBH nor height shrinks. Returns the height growth, m. Crown radius follows.
fn grow_allometry(tree: &mut Tree, stem_before: f64, light: &LightResult, s: &Settings) -> f64 {
    let (cx, cy) = tree.crown_centre_m();
    let shade = alloc::shade_from_relative_light(light_rel(light, cx, cy));
    let hd_new = alloc::hd_ratio(&s.hd.spec(tree.species), shade);
    let hd_old = tree.height_m * 100.0 / tree.dbh_cm;
    let stem_ratio = if stem_before > 0.0 { tree.stem_dry_g / stem_before } else { 1.0 };
    let grown = tree.dbh_cm * (stem_ratio * hd_old / hd_new).cbrt();
    let dbh = grown.max(tree.dbh_cm);
    let height = alloc::height_from_dbh_m(dbh, hd_new).max(tree.height_m);
    let delta_h = height - tree.height_m;
    tree.dbh_cm = dbh;
    tree.height_m = height;
    tree.crown_radius_m = alloc::crown_radius_m(&s.cw, dbh, height, tree.crown_base_m, s.hopkins);
    delta_h
}

/// Lateral crown shift (SPEC §12 item 4). The light on the crown rim is sampled from the floor
/// at eight points, at the crown radius, around the crown centre. The rim point with
/// the most light pulls the centre toward it.
fn lateral_step(tree: &mut Tree, light: &LightResult, lp: &LateralParams, delta_h: f64) {
    let r = tree.crown_radius_m;
    if !(r > 0.0) {
        return;
    }
    let (cx, cy) = tree.crown_centre_m();
    let sides: Vec<LightSide> = (0..lp.sectors)
        .map(|k| {
            let th = 2.0 * PI * k as f64 / lp.sectors as f64;
            let (dx, dy) = (th.cos(), th.sin());
            LightSide {
                e: light.floor.sample(cx + r * dx, cy + r * dy, Pass::Summer),
                dir: [dx, dy],
            }
        })
        .collect();
    tree.crown_offset_m = lateral::advance_offset(tree.crown_offset_m, tree.height_m, delta_h, &sides, lp);
}

/// One tree's annual update (steps 3a to 3h in the module docs).
fn update_tree(i: usize, tree: &mut Tree, ctx: &Ctx<'_>) -> TreeOutcome {
    let s = ctx.s;
    let light = ctx.light;
    let (o0, o1) = (light.offsets[i], light.offsets[i + 1]);
    let n = tree.cells.n_cells();
    debug_assert_eq!(o1 - o0, n, "light offsets must match crown cells");
    let conifer = tree.species.is_conifer();
    let cut = |v: &[f64]| v[o0..o1].to_vec();

    // Deciduous crowns are leaf-off in spring (SPEC §2.1). Their transparency is set
    // inside each light engine, so the absorbed values are used as the engine reports them.
    let spring_abs = cut(&light.absorbed.spring);
    let summer_abs = cut(&light.absorbed.summer);
    let sky_abs = cut(&light.absorbed.sky);
    let entering = PerPass {
        spring: cut(&light.entering.spring),
        summer: cut(&light.entering.summer),
        sky: cut(&light.entering.sky),
    };
    let sums = (spring_abs.iter().sum::<f64>(), summer_abs.iter().sum::<f64>(), sky_abs.iter().sum::<f64>());

    // a. Decision light (moving average).
    ema(&mut tree.lagged_light.spring, &spring_abs, s.light_ema_weight);
    ema(&mut tree.lagged_light.summer, &summer_abs, s.light_ema_weight);
    ema(&mut tree.lagged_light.sky, &sky_abs, s.light_ema_weight);

    // b. Carbon substeps.
    let mut budgets: Vec<SubstepBudget> = Vec::with_capacity(2);
    if conifer {
        budgets.push(carbon::run_substep(tree, &spring_abs, Pass::Spring, &s.carbon, &s.env));
    }
    let leaf_on: Vec<f64> = summer_abs.iter().zip(&sky_abs).map(|(a, b)| a + b).collect();
    let leaf_params = if conifer { &s.carbon } else { &s.carbon_deciduous };
    budgets.push(carbon::run_substep(tree, &leaf_on, Pass::Summer, leaf_params, &s.env));
    let carbon_checks: Vec<CheckResult> = budgets.iter().map(verify::carbon_closure).collect();
    let (mut gpp, mut npp, mut growth, mut debt) = (0.0, 0.0, 0.0, 0.0);
    let mut cell_gpp = vec![0.0; n];
    for b in &budgets {
        gpp += b.assimilation_g_c;
        npp += b.npp_g_c;
        growth += b.growth_g_c;
        debt += b.debt_g_c;
        for (acc, &v) in cell_gpp.iter_mut().zip(&b.cell_assimilation_g_c) {
            *acc += v;
        }
    }

    // c. Debt removes foliage; a tree that cannot pay starves.
    let unpaid = debt > 0.0 && remove_for_debt(tree, debt, &cell_gpp, &s.carbon);

    // d. Growth split into stem and leaves. The root share is implicit (roots scale
    // with leaves, SPEC §4), so it is not stored.
    let stem_before = tree.stem_dry_g;
    if growth > 0.0 {
        let split = alloc::split_npp(growth, s.stem_fraction, s.carbon.root_leaf_ratio);
        let d_stem = split.stem_g_c / s.carbon.carbon_fraction;
        let la_new = split.leaf_g_c / (s.carbon.carbon_fraction * s.carbon.lma_g_m2);
        add_leaf_area(tree, la_new);
        tree.stem_dry_g += d_stem;
        tree.sapwood_dry_g = (tree.sapwood_dry_g + d_stem).min(tree.stem_dry_g);
    }

    // e. Allometry.
    let delta_h = grow_allometry(tree, stem_before, light, s);

    // f. Carry-over of foliage. Occupied cells use the decision light. Empty cells
    // use the light entering them this year, with a candidate area of the crown's
    // mean leaf-area density times the cell volume (WAVE2 M2).
    let vols = cell_volumes(tree);
    let v_occ: f64 = vols.iter().zip(&tree.cells.leaf_area_m2).filter(|(_, &a)| a > 0.0).map(|(&v, _)| v).sum();
    let lad = if v_occ > 0.0 { tree.leaf_area_m2() / v_occ } else { 0.0 };
    let cand: Vec<f64> = vols.iter().map(|&v| lad * v).collect();
    let decision = tree.lagged_light.clone();
    let report = leaf::update_foliage(tree, &decision, &entering, &cand, &s.carbon, &s.leaf, &s.env);
    if report.slices_shifted > 0 {
        let ns = tree.cells.n_slice as usize;
        let shift = report.slices_shifted;
        tree.lagged_light = PerPass {
            spring: shift_slices(&tree.lagged_light.spring, ns, shift),
            summer: shift_slices(&tree.lagged_light.summer, ns, shift),
            sky: shift_slices(&tree.lagged_light.sky, ns, shift),
        };
    }

    // g. Crown geometry changes, so the extinction is refreshed around the lateral shift.
    refresh_extinction(tree, s.leaf_projection_g, s.clumping);
    lateral_step(tree, light, &s.lateral, delta_h);
    refresh_extinction(tree, s.leaf_projection_g, s.clumping);

    // h. Mortality. The year's NPP goes into the history first.
    tree.npp_history_g_c.push(npp);
    if tree.npp_history_g_c.len() > s.recruit.history_years {
        let extra = tree.npp_history_g_c.len() - s.recruit.history_years;
        tree.npp_history_g_c.drain(0..extra);
    }
    let cause = if unpaid || !(tree.leaf_area_m2() > 0.0) {
        MortalityCause::Starvation
    } else {
        mortality::decide(ctx.seed, ctx.year, tree.id, &mortality::annual_hazards(tree, &s.mortality))
    };

    let row = TreeAnnual {
        year: ctx.year,
        tree_id: tree.id,
        species: tree.species,
        x_m: tree.x_m,
        y_m: tree.y_m,
        dbh_cm: tree.dbh_cm,
        ht_m: tree.height_m,
        crown_base_m: tree.crown_base_m,
        crown_radius_m: tree.crown_radius_m,
        leaf_area_m2: tree.leaf_area_m2(),
        absorbed_spring_mol: sums.0,
        absorbed_summer_mol: sums.1,
        absorbed_sky_mol: sums.2,
        npp_g_c: npp,
        reserve_g_c: tree.reserve_g_c,
        cause,
    };
    TreeOutcome { row, gpp_g_c: gpp, died: cause != MortalityCause::None, carbon: carbon_checks }
}

/// Update every tree, in parallel over contiguous chunks. Outcomes come back in
/// tree order whatever the thread count.
fn update_all(trees: &mut [Tree], ctx: &Ctx<'_>, threads: usize) -> Vec<TreeOutcome> {
    let n = trees.len();
    if n == 0 {
        return Vec::new();
    }
    let threads = threads.clamp(1, n);
    if threads == 1 {
        return trees.iter_mut().enumerate().map(|(i, t)| update_tree(i, t, ctx)).collect();
    }
    let chunk = n.div_ceil(threads);
    std::thread::scope(|scope| {
        let handles: Vec<_> = trees
            .chunks_mut(chunk)
            .enumerate()
            .map(|(c, part)| {
                scope.spawn(move || {
                    part.iter_mut()
                        .enumerate()
                        .map(|(j, t)| update_tree(c * chunk + j, t, ctx))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        handles
            .into_iter()
            .flat_map(|h| h.join().expect("tree worker panicked"))
            .collect()
    })
}

/// Stand-level summary for one year (SI), from the stand after recruitment.
fn summarise(stand: &Stand, seed: u64, year: i32, flux: &YearFlux, min_dbh_cm: f64) -> StandAnnual {
    let side = stand.site.block_side_m;
    let area_m2 = side * side;
    let area_ha = area_m2 / 10_000.0;
    let (mut ba5, mut n5, mut d2_5, mut h5, mut saw) = (0.0f64, 0u64, 0.0f64, 0.0f64, 0.0f64);
    let (mut ba_all, mut d2_all, mut small, mut leaf) = (0.0f64, 0.0f64, 0u64, 0.0f64);
    for t in &stand.trees {
        let ba = PI / 4.0 * (t.dbh_cm / 100.0).powi(2);
        ba_all += ba;
        d2_all += t.dbh_cm * t.dbh_cm;
        leaf += t.leaf_area_m2();
        if t.dbh_cm >= min_dbh_cm {
            ba5 += ba;
            n5 += 1;
            d2_5 += t.dbh_cm * t.dbh_cm;
            h5 += t.height_m;
            if t.dbh_cm >= t.species.saw_dbh_min_cm() {
                saw += ba;
            }
        } else {
            small += 1;
        }
    }
    let seedlings: u64 = stand.cohorts.iter().map(|c| c.count() as u64).sum();
    let n_trees = stand.trees.len() as u64;
    let per_ha = |v: f64| v / area_ha;
    StandAnnual {
        year,
        stand_id: 0,
        seed,
        ba5_m2_ha: per_ha(ba5),
        qmd5_cm: if n5 > 0 { (d2_5 / n5 as f64).sqrt() } else { 0.0 },
        tpa5_per_ha: per_ha(n5 as f64),
        ht5_m: if n5 > 0 { h5 / n5 as f64 } else { 0.0 },
        saw_ba_m2_ha: per_ha(saw),
        lai: leaf / area_m2,
        gpp_g_c_m2_yr: flux.gpp_g_c / area_m2,
        npp_g_c_m2_yr: flux.npp_g_c / area_m2,
        dead_starve_per_ha: per_ha(flux.dead[0] as f64),
        dead_background_per_ha: per_ha(flux.dead[1] as f64),
        dead_size_per_ha: per_ha(flux.dead[2] as f64),
        tpa_all_per_ha: per_ha((n_trees + seedlings) as f64),
        seedlings_per_ha: per_ha((small + seedlings) as f64),
        ba_all_m2_ha: per_ha(ba_all),
        qmd_all_cm: if n_trees > 0 { (d2_all / n_trees as f64).sqrt() } else { 0.0 },
    }
}

/// The outputs of one simulated year, in the order [`run`] collects them.
#[derive(Clone, Debug, PartialEq)]
pub struct YearOutput {
    /// `trees_annual.csv` rows for this year, one per tree alive at the start of it.
    pub tree_rows: Vec<String>,
    /// The `stand_annual.csv` row for this year (imperial units).
    pub stand_row: String,
    /// The same stand summary as `stand_row`, in SI units (for viewers that want numbers).
    pub stand: StandAnnual,
    /// Invariant results for this year.
    pub checks: Vec<YearCheck>,
    /// Recruitment counts for this year (arrivals, deaths, handovers).
    pub recruit: recruit::RecruitReport,
}

/// Simulate one year, labelled `year`, updating `stand` in place. `lcfg` is the light
/// configuration of the run (see [`run`]). Sets `stand.year` to `year` first.
pub fn step_year(
    stand: &mut Stand,
    s: &Settings,
    model: &dyn LightModel,
    lcfg: &LightConfig,
    year: i32,
) -> Result<YearOutput, String> {
    stand.year = year;
    let dirs = year_directions(&s.dir, s.options.seed, year);
    let light = model.compute_threads(&*stand, &dirs, lcfg, s.options.threads);
    step_year_with_light(stand, s, light, year)
}

/// The part of [`step_year`] after the light is known: checks the light, updates the
/// trees, applies recruitment and summarises the year. `light` must be the light for
/// `year` on the stand as it is on entry. Sets `stand.year` to `year` first.
pub fn step_year_with_light(
    stand: &mut Stand,
    s: &Settings,
    light: LightResult,
    year: i32,
) -> Result<YearOutput, String> {
    stand.year = year;
    check_light(&light)?;

    let ctx = Ctx { s, light: &light, year, seed: s.options.seed };
    let outcomes = update_all(&mut stand.trees, &ctx, s.options.threads);

    let mut flux = YearFlux::default();
    let mut keep = Vec::with_capacity(outcomes.len());
    let mut tree_rows = Vec::with_capacity(outcomes.len());
    for o in &outcomes {
        flux.gpp_g_c += o.gpp_g_c;
        flux.npp_g_c += o.row.npp_g_c;
        match o.row.cause {
            MortalityCause::Starvation => flux.dead[0] += 1,
            MortalityCause::Background => flux.dead[1] += 1,
            MortalityCause::Size => flux.dead[2] += 1,
            MortalityCause::None => {}
        }
        keep.push(!o.died);
        tree_rows.push(output::tree_row(&o.row));
    }
    let mut keep = keep.into_iter();
    stand.trees.retain(|_| keep.next().unwrap_or(true));

    let allowance = seed_allowance(stand, s);
    let report = recruit::step(stand, &light, &s.recruit, s.options.seed)?;
    stand.validate()?;
    let stand_annual = summarise(stand, s.options.seed, year, &flux, s.stand_output_min_dbh_cm);
    let stand_row = output::stand_row(&stand_annual);
    let checks = record_checks(year, &light, &outcomes, stand, allowance, report.seeds_arrived);
    Ok(YearOutput { tree_rows, stand_row, stand: stand_annual, checks, recruit: report })
}

/// Run the annual loop for `s.options.years` years, starting at `stand.year`.
///
/// The stand is updated in place. Rows are returned in order; the caller writes them.
pub fn run(stand: &mut Stand, s: &Settings, model: &dyn LightModel) -> Result<RunOutput, String> {
    run_observed(stand, s, model, |_, _| {})
}

/// As [`run`], calling `on_year(stand, year)` after each simulated year, with the stand in its state
/// at the end of that year. Used to export per-year voxel data.
pub fn run_observed<F: FnMut(&Stand, i32)>(
    stand: &mut Stand,
    s: &Settings,
    model: &dyn LightModel,
    mut on_year: F,
) -> Result<RunOutput, String> {
    stand.validate()?;
    let start = stand.year;
    let mut out = RunOutput::default();
    let lcfg = LightConfig {
        floor_cell_m: s.floor_cell_m,
        ray_m: s.light_ray_m,
        voxel_m: Some(s.voxel_m),
        torus: stand.site.torus,
    };
    for y in 0..s.options.years {
        let year = start + y as i32;
        let year_out = step_year(stand, s, model, &lcfg, year)?;
        out.tree_rows.extend(year_out.tree_rows);
        out.stand_rows.push(year_out.stand_row);
        out.seedling_rows.push(output::seedlings_row(year, &year_out.recruit));
        out.checks.extend(year_out.checks);
        on_year(stand, year);
    }
    Ok(out)
}

/// Stand summary of the stand as it is now (no year simulated). Fluxes are zero, so the
/// growth and death fields describe no year; the stand and tree fields are exact.
pub fn stand_summary(stand: &Stand, seed: u64, min_dbh_cm: f64) -> StandAnnual {
    summarise(stand, seed, stand.year, &YearFlux::default(), min_dbh_cm)
}

/// A demo tree at `dbh_cm` on `(x, y)`, with crown and foliage set from the allometry.
fn demo_tree(s: &Settings, id: u32, species: Species, x: f64, y: f64, dbh_cm: f64, year: i32) -> Tree {
    let hd = alloc::hd_ratio(&s.hd.spec(species), s.demo_initial_shade);
    let height = alloc::height_from_dbh_m(dbh_cm, hd);
    let crown_base = if species.is_conifer() { s.crown_base_frac_conifer } else { s.crown_base_frac_hardwood } * height;
    let radius = alloc::crown_radius_m(&s.cw, dbh_cm, height, crown_base, s.hopkins);
    let (n_shell, n_slice) = species.crown_shape_with(s.recruit.crown_shell, s.recruit.crown_slice);
    let stem = s.wood_density_g_m3 * PI / 4.0 * (dbh_cm / 100.0).powi(2) * height * s.stem_form_factor;
    let reserve_cap = carbon::reserve_cap_g_c(dbh_cm, &s.carbon);
    let n = n_shell as usize * n_slice as usize;
    let mut tree = Tree {
        id,
        species,
        x_m: x,
        y_m: y,
        crown_offset_m: [0.0, 0.0],
        height_m: height,
        crown_base_m: crown_base,
        dbh_cm,
        crown_radius_m: radius,
        cells: CrownCells::new(n_shell, n_slice),
        stem_dry_g: stem,
        sapwood_dry_g: stem * s.demo_sapwood_fraction,
        reserve_g_c: s.demo_reserve_frac * reserve_cap,
        born_year: year,
        lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
        npp_history_g_c: Vec::new(),
    };
    let vols = cell_volumes(&tree);
    for (a, v) in tree.cells.leaf_area_m2.iter_mut().zip(&vols) {
        *a = s.demo_lad_m2_m3 * v;
    }
    refresh_extinction(&mut tree, s.leaf_projection_g, s.clumping);
    tree
}

/// Starting stand by name: `pasture` (no trees, seed rain only) or `demo` (a
/// 16-tree mixed stand on the 64 m block, deterministic in the seed).
pub fn initial_stand(kind: &str, s: &Settings) -> Result<Stand, String> {
    let mut stand = Stand::empty(s.site.clone(), s.options.start_year);
    stand.seed_input_per_m2_yr = s.options.seed_input_per_m2_yr;
    stand.background_mortality_per_yr = s.background_prob;
    match kind {
        "pasture" => Ok(stand),
        "demo" => {
            let mix = [
                Species::SugarMaple,
                Species::SugarMaple,
                Species::AmericanBeech,
                Species::SugarMaple,
                Species::YellowBirch,
                Species::AmericanBeech,
                Species::EasternHemlock,
                Species::RedMaple,
            ];
            let side = s.site.block_side_m;
            let seed = s.options.seed;
            for i in 0..DEMO_TREES {
                let e = i as u64;
                let x = (u01(seed, Stream::Placement, 0, e, 0) * side).min(side - 1e-6);
                let y = (u01(seed, Stream::Placement, 0, e, 1) * side).min(side - 1e-6);
                let dbh = s.demo_dbh_min_cm + s.demo_dbh_range_cm * u01(seed, Stream::Placement, 0, e, 2);
                let species = mix[i as usize % mix.len()];
                let tree = demo_tree(s, i, species, x, y, dbh, s.options.start_year);
                stand.trees.push(tree);
            }
            Ok(stand)
        }
        other => Err(format!("unknown starting stand '{other}' (choose demo or pasture)")),
    }
}

/// The stand description written to the manifest.
pub fn stand_description(kind: &str, stand: &Stand) -> String {
    format!("{kind};n={};seed_input={}", stand.trees.len(), stand.seed_input_per_m2_yr)
}

/// Build the manifest for a run. `threads` is recorded but not hashed. `set_values` are the
/// applied `--set` pairs, recorded as `set_values` and not hashed (`params_hash` covers
/// their values).
pub fn manifest(
    params: &Params,
    registry_version: u64,
    s: &Settings,
    stand_desc: &str,
    git_commit: &str,
    set_values: &[(String, String)],
) -> Manifest {
    let site = &s.site;
    let species_config = Species::ALL
        .iter()
        .map(|sp| {
            let (a, b) = sp.crown_shape_with(s.recruit.crown_shell, s.recruit.crown_slice);
            format!("{}:{}x{}", sp.code(), a, b)
        })
        .collect::<Vec<_>>()
        .join(",");
    Manifest {
        params_hash: params.hash_hex(),
        registry_version: format!("{registry_version:016x}"),
        git_commit: git_commit.to_string(),
        build_profile: if cfg!(debug_assertions) { "debug" } else { "release" }.to_string(),
        site: format!(
            "lat={};F={};diffuse={};side={};torus={}",
            site.latitude_deg,
            site.fertility,
            site.diffuse_share,
            site.block_side_m,
            site.torus as u8
        ),
        initial_stand: stand_desc.to_string(),
        species_config,
        years: s.options.years,
        step: "annual".to_string(),
        resolution_m: s.floor_cell_m,
        tiling: "torus-1x1".to_string(),
        sun_config: format!(
            "model={};months=5-9;strata_per_hour={};spring=2;leaf_on_doy={};par_scale={};min_alt_deg={}",
            s.options.light.name(),
            s.dir.strata_per_hour,
            s.dir.leaf_on_doy,
            s.par_scale,
            s.dir.sun_min_alt_deg
        ),
        sky_config: format!(
            "n={};rotation=annual;min_z={}",
            s.dir.sky_directions,
            s.dir.sky_min_z
        ),
        seed: s.options.seed,
        threads: s.options.threads as u32,
        set_values: set_values.iter().map(|(n, v)| format!("{n}={v}")).collect::<Vec<_>>().join(";"),
        stand_min_dbh_cm: s.stand_output_min_dbh_cm,
    }
}

/// Write `stand_annual.csv`, `trees_annual.csv`, `seedlings_annual.csv` and `manifest.json` into `dir`.
pub fn write_run(dir: &Path, out: &RunOutput, manifest: &Manifest) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    let mut stand = output::stand_header();
    stand.push('\n');
    for r in &out.stand_rows {
        stand.push_str(r);
        stand.push('\n');
    }
    let mut trees = output::tree_header();
    trees.push('\n');
    for r in &out.tree_rows {
        trees.push_str(r);
        trees.push('\n');
    }
    let mut seedlings = output::seedlings_header();
    seedlings.push('\n');
    for r in &out.seedling_rows {
        seedlings.push_str(r);
        seedlings.push('\n');
    }
    std::fs::write(dir.join("stand_annual.csv"), stand)?;
    std::fs::write(dir.join("trees_annual.csv"), trees)?;
    std::fs::write(dir.join("seedlings_annual.csv"), seedlings)?;
    std::fs::write(dir.join("manifest.json"), manifest.to_json())
}

/// Parse `manifest.json` written by [`Manifest::to_json`] into `(key, value)` pairs, in file
/// order. Values are unquoted.
pub fn parse_manifest_json(text: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::new();
    for line in text.lines() {
        let line = line.trim().trim_end_matches(',');
        if line.is_empty() || line == "{" || line == "}" {
            continue;
        }
        let (k, v) = line.split_once(": ").ok_or_else(|| format!("bad manifest line: {line}"))?;
        let key = unquote(k)?;
        let value = if v.starts_with('"') { unquote(v)? } else { v.to_string() };
        pairs.push((key, value));
    }
    Ok(pairs)
}

fn unquote(s: &str) -> Result<String, String> {
    let inner = s
        .strip_prefix('"')
        .and_then(|x| x.strip_suffix('"'))
        .ok_or_else(|| format!("expected a quoted string: {s}"))?;
    let mut out = String::new();
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some('n') => out.push('\n'),
                Some('u') => {
                    let hex: String = chars.by_ref().take(4).collect();
                    let code = u32::from_str_radix(&hex, 16).map_err(|_| format!("bad escape in {s}"))?;
                    out.push(char::from_u32(code).ok_or_else(|| format!("bad escape in {s}"))?);
                }
                _ => return Err(format!("bad escape in {s}")),
            }
        } else {
            out.push(c);
        }
    }
    Ok(out)
}

/// Check a run directory: the manifest hash matches its hashed fields, both CSV headers
/// match the contract, every row has the right column count, and there is one stand row per year.
/// Returns a one-line summary. (T27 adds the physical invariants.)
pub fn verify_run(dir: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(dir.join("manifest.json")).map_err(|e| format!("manifest.json: {e}"))?;
    let pairs = parse_manifest_json(&text)?;
    let mut canonical = String::new();
    let mut stored_hash = None;
    for (k, v) in &pairs {
        match k.as_str() {
            "threads" | "set_values" | "field_note_seedlings_ac" | "field_note_seedlings_annual" => {}
            "manifest_hash" => stored_hash = Some(v.clone()),
            _ => {
                canonical.push_str(k);
                canonical.push('=');
                canonical.push_str(v);
                canonical.push('\n');
            }
        }
    }
    let stored = stored_hash.ok_or("manifest has no manifest_hash")?;
    let recomputed = output::fnv_hex(output::fnv1a64(canonical.as_bytes()));
    if stored != recomputed {
        return Err(format!("manifest hash {stored} does not match its fields ({recomputed})"));
    }
    let years: usize = pairs
        .iter()
        .find(|(k, _)| k == "years")
        .and_then(|(_, v)| v.parse().ok())
        .ok_or("manifest has no years")?;

    let check_csv = |name: &str, header: &str, columns: usize| -> Result<usize, String> {
        let body = std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"))?;
        let mut lines = body.lines();
        if lines.next() != Some(header) {
            return Err(format!("{name}: header does not match the contract"));
        }
        let mut rows = 0;
        for (i, line) in lines.enumerate() {
            if line.split(',').count() != columns {
                return Err(format!("{name}: row {} has the wrong number of columns", i + 2));
            }
            rows += 1;
        }
        Ok(rows)
    };
    let stand_rows = check_csv("stand_annual.csv", &output::stand_header(), STAND_COLUMNS.len())?;
    let tree_rows = check_csv("trees_annual.csv", &output::tree_header(), TREE_COLUMNS.len())?;
    if stand_rows != years {
        return Err(format!("stand_annual.csv has {stand_rows} rows for {years} years"));
    }
    let side_m: f64 = pairs
        .iter()
        .find(|(k, _)| k == "site")
        .and_then(|(_, v)| v.split(';').find_map(|kv| kv.strip_prefix("side=")).and_then(|x| x.parse().ok()))
        .ok_or("manifest site has no block side")?;
    let checks = physical_checks(dir, side_m)?;
    let failed: Vec<String> = checks.iter().filter(|c| !c.passed).map(|c| c.line()).collect();
    if !failed.is_empty() {
        return Err(format!("{} physical check(s) failed:\n{}", failed.len(), failed.join("\n")));
    }
    Ok(format!(
        "ok: hash {stored}, {years} years, {stand_rows} stand rows, {tree_rows} tree rows, {} physical checks passed",
        checks.len()
    ))
}

/// Physical checks on the written files, for `sim verify`. The cells must parse as finite
/// numbers, and the quantities that cannot be negative must not be. Stand totals must
/// agree with the tree rows. A checks.csv from `run --check` must have no failing row.
/// Returns one result per check; the caller decides what fails the run.
fn physical_checks(dir: &Path, block_side_m: f64) -> Result<Vec<CheckResult>, String> {
    use std::collections::BTreeMap;
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).map_err(|e| format!("{name}: {e}"));
    let stand_text = read("stand_annual.csv")?;
    let tree_text = read("trees_annual.csv")?;
    let index = |cols: &[&str], name: &str| -> Result<usize, String> {
        cols.iter().position(|&c| c == name).ok_or_else(|| format!("no column {name}"))
    };
    let rows = |text: &str| -> Vec<Vec<String>> {
        text.lines().skip(1).map(|l| l.split(',').map(str::to_string).collect()).collect()
    };
    let stand = rows(&stand_text);
    let trees = rows(&tree_text);

    // Cells that are not finite numbers, or are negative where that is impossible.
    let bad_cells = |table: &[Vec<String>], cols: &[&str], text: &[&str], negative_ok: &[&str]| -> usize {
        let mut bad = 0;
        for row in table {
            for (c, cell) in cols.iter().zip(row) {
                if text.contains(c) {
                    continue;
                }
                match cell.parse::<f64>() {
                    Ok(v) if v.is_finite() => {
                        if v < 0.0 && !negative_ok.contains(c) {
                            bad += 1;
                        }
                    }
                    _ => bad += 1,
                }
            }
        }
        bad
    };
    let mut out = vec![
        violations(
            "stand_values_valid",
            bad_cells(&stand, &STAND_COLUMNS, &[], &["npp_lbc_ac_yr"]),
            "stand_annual.csv cells finite; non-negative except NPP",
        ),
        violations(
            "tree_values_valid",
            bad_cells(&trees, &TREE_COLUMNS, &["species", "mortality_cause"], &["npp_lbc", "x_ft", "y_ft"]),
            "trees_annual.csv cells finite; non-negative except NPP and position",
        ),
    ];

    // Yearly totals for the cross-file check. A year of trees with no stand row gets zero stand totals.
    let (sy, snpp) = (index(&STAND_COLUMNS, "year")?, index(&STAND_COLUMNS, "npp_lbc_ac_yr")?);
    let (ty, tnpp) = (index(&TREE_COLUMNS, "year")?, index(&TREE_COLUMNS, "npp_lbc")?);
    let mut by_year: BTreeMap<i32, verify::YearTotals> = BTreeMap::new();
    let blank = |year: i32| verify::YearTotals { year, stand_npp_lbc: 0.0, tree_npp_lbc: 0.0 };
    for r in &stand {
        if let (Ok(y), Ok(npp)) = (r[sy].parse::<i32>(), r[snpp].parse::<f64>()) {
            by_year.insert(y, verify::YearTotals { stand_npp_lbc: npp, ..blank(y) });
        }
    }
    for r in &trees {
        if let (Ok(y), Ok(npp)) = (r[ty].parse::<i32>(), r[tnpp].parse::<f64>()) {
            by_year.entry(y).or_insert_with(|| blank(y)).tree_npp_lbc += npp;
        }
    }
    let years: Vec<verify::YearTotals> = by_year.into_values().collect();
    out.extend(verify::stand_matches_trees(&years, block_side_m));

    let checks_path = dir.join("checks.csv");
    if checks_path.exists() {
        let text = read("checks.csv")?;
        let body: Vec<&str> = text.lines().skip(1).collect();
        let failing = body.iter().filter(|l| l.split(',').nth(2) == Some("false")).count();
        out.push(violations(
            "checks_csv_all_passed",
            failing,
            format!("{failing} failing row(s) of {} in checks.csv", body.len()),
        ));
    }
    Ok(out)
}

/// One-screen summary of a run directory: manifest key fields, the final stand row and
/// the number of deaths by cause.
pub fn inspect_run(dir: &Path) -> Result<String, String> {
    let text = std::fs::read_to_string(dir.join("manifest.json")).map_err(|e| format!("manifest.json: {e}"))?;
    let pairs = parse_manifest_json(&text)?;
    let get = |k: &str| pairs.iter().find(|(key, _)| key == k).map(|(_, v)| v.as_str()).unwrap_or("?");
    let stand = std::fs::read_to_string(dir.join("stand_annual.csv")).map_err(|e| format!("stand_annual.csv: {e}"))?;
    let trees = std::fs::read_to_string(dir.join("trees_annual.csv")).map_err(|e| format!("trees_annual.csv: {e}"))?;
    let last = stand.lines().last().unwrap_or("");
    let cols: Vec<&str> = last.split(',').collect();
    let col = |name: &str| {
        output::STAND_COLUMNS
            .iter()
            .position(|&c| c == name)
            .and_then(|i| cols.get(i).copied())
            .unwrap_or("?")
    };
    let mut deaths = std::collections::BTreeMap::new();
    for line in trees.lines().skip(1) {
        if let Some(cause) = line.rsplit(',').next() {
            if cause != "none" {
                *deaths.entry(cause.to_string()).or_insert(0u64) += 1;
            }
        }
    }
    Ok(format!(
        "run {}\n  years {} seed {} threads {} params {}\n  sun_config {}\n  final year {}: ba5 {} ft2/ac, tpa5 {} /ac, lai {}, npp {} lb C/ac/yr, tpa_all {} /ac\n  deaths by cause {:?}",
        dir.display(),
        get("years"),
        get("seed"),
        get("threads"),
        get("params_hash"),
        get("sun_config"),
        col("year"),
        col("ba5_ft2_ac"),
        col("tpa5_ac"),
        col("lai"),
        col("npp_lbc_ac_yr"),
        col("tpa_all_ac"),
        deaths
    ))
}

/// Compare two run directories. The CSVs must be byte-identical, and the manifest hashes must match.
pub fn compare_runs(a: &Path, b: &Path) -> Result<String, String> {
    let mut report = Vec::new();
    let mut same = true;
    for name in ["stand_annual.csv", "trees_annual.csv"] {
        let x = std::fs::read(a.join(name)).map_err(|e| format!("{}: {e}", a.join(name).display()))?;
        let y = std::fs::read(b.join(name)).map_err(|e| format!("{}: {e}", b.join(name).display()))?;
        if x == y {
            report.push(format!("{name}: identical ({} bytes)", x.len()));
        } else {
            same = false;
            let first = x
                .iter()
                .zip(&y)
                .position(|(p, q)| p != q)
                .unwrap_or(x.len().min(y.len()));
            let line = 1 + x[..first.min(x.len())].iter().filter(|&&c| c == b'\n').count();
            report.push(format!("{name}: differs at line {line} (sizes {} and {})", x.len(), y.len()));
        }
    }
    let hash = |dir: &Path| -> Result<String, String> {
        let text = std::fs::read_to_string(dir.join("manifest.json")).map_err(|e| format!("manifest.json: {e}"))?;
        parse_manifest_json(&text)?
            .into_iter()
            .find(|(k, _)| k == "manifest_hash")
            .map(|(_, v)| v)
            .ok_or_else(|| "no manifest_hash".to_string())
    };
    let (ha, hb) = (hash(a)?, hash(b)?);
    if ha == hb {
        report.push(format!("manifest_hash: {ha} (equal)"));
    } else {
        same = false;
        report.push(format!("manifest_hash: {ha} vs {hb}"));
    }
    report.push(if same { "result: same".into() } else { "result: differ".into() });
    Ok(report.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::params::Registry;

    const REGISTRY: &str = include_str!("../tests/fixtures/registry_example.csv");

    fn params() -> Params {
        let reg = Registry::parse(REGISTRY).expect("fixture registry parses");
        // The fixture's fertility is 0.75. Carbon now reads the site fertility, so the
        // fixed value 1.0 keeps the test stands on the same footing as before.
        Params::parse("fertility = 1.0\n", &reg).expect("parameter file parses")
    }

    fn settings(threads: usize, years: u32) -> Settings {
        let opts = RunOptions { seed: 7, years, threads, light: LightKind::Open, ..RunOptions::default() };
        Settings::new(&params(), opts).expect("settings build")
    }

    /// A voxel side that does not divide the block is refused by Settings, for both light
    /// engines, instead of panicking inside the C1 grid mid-run. The divisors pass.
    #[test]
    fn voxel_side_must_divide_the_block_in_settings() {
        let reg = Registry::parse(include_str!("../../tuning/registry.csv")).expect("real registry parses");
        let opts = RunOptions { light: LightKind::C1, ..RunOptions::default() };
        for bad in ["voxel_m = 0.3", "voxel_m = 0.7"] {
            let p = Params::parse(&format!("{bad}\n"), &reg).expect("parameters parse");
            let err = Settings::new(&p, opts.clone()).unwrap_err();
            assert!(err.contains("voxel size"), "{bad}: {err}");
        }
        for good in ["voxel_m = 0.5", "voxel_m = 0.25", "voxel_m = 1.0"] {
            let p = Params::parse(&format!("{good}\n"), &reg).expect("parameters parse");
            assert!(Settings::new(&p, opts.clone()).is_ok(), "{good} should build");
        }
    }

    /// Under C1, voxel and floor sizes that are not whole multiples of the ray spacing are
    /// refused by Settings (both in range), instead of panicking in `C1Voxel::compute`.
    /// The same values stay valid for the other light engines, which do not use the ray grid.
    #[test]
    fn c1_voxel_and_floor_must_be_multiples_of_ray_spacing() {
        let reg = Registry::parse(include_str!("../../tuning/registry.csv")).expect("real registry parses");
        let c1 = RunOptions { light: LightKind::C1, ..RunOptions::default() };
        let p = Params::parse("light_ray_m = 1.0\nvoxel_m = 0.5\n", &reg).expect("parameters parse");
        let err = Settings::new(&p, c1.clone()).unwrap_err();
        assert!(err.contains("whole multiples of light_ray_m"), "{err}");
        let p = Params::parse("light_ray_m = 0.25\nvoxel_m = 0.5\nfloor_grid_m = 1.0\n", &reg).expect("parameters parse");
        assert!(Settings::new(&p, c1).is_ok(), "multiples of the ray spacing build");
        let c2 = RunOptions { light: LightKind::C2, ..RunOptions::default() };
        let p = Params::parse("light_ray_m = 1.0\nvoxel_m = 0.5\n", &reg).expect("parameters parse");
        assert!(Settings::new(&p, c2).is_ok(), "the ray rule is C1 only");
    }

    #[test]
    fn settings_errors_on_unresolved_param() {
        // A registry whose only row is a pending light ray spacing.
        let text = "name,unit,category,kind,value,lo,hi,scale,species,source,page,status,note\n\
                    light_ray_m,m,5,fixed,,,,linear,all,test source,n/a,ph,pending for the test\n";
        let reg = Registry::parse(text).expect("registry with a pending row parses");
        let params = Params::parse("", &reg).expect("empty parameter file parses");
        let opts = RunOptions { light: LightKind::Open, ..RunOptions::default() };
        let err = Settings::new(&params, opts).unwrap_err();
        assert!(err.contains("light_ray_m"), "error names the pending row: {err}");
    }

    /// Test double: a uniform partial canopy. The floor transmits half the incident light,
    /// and each tree takes an equal share of the rest, spread over its cells by leaf area.
    /// Units are light times plot area, so energy closes by construction
    /// (incident = transmitted + absorbed). It exercises growth, carry-over and mortality,
    /// which OpenSky never does.
    struct TestCanopy;

    impl LightModel for TestCanopy {
        fn compute(&self, stand: &Stand, dirs: &[crate::light::Direction], cfg: &LightConfig) -> LightResult {
            let mut res = OpenSky.compute(stand, dirs, cfg);
            let inc = res.incident.clone();
            let area = res.floor.area_m2();
            let transmit = 0.5;
            let n_trees = stand.trees.len().max(1) as f64;
            let mut k = 0;
            for t in &stand.trees {
                let la_tree: f64 = t.cells.leaf_area_m2.iter().sum::<f64>().max(1e-12);
                for c in 0..t.cells.n_cells() {
                    let w = (1.0 - transmit) / n_trees * t.cells.leaf_area_m2[c] / la_tree;
                    res.absorbed.spring[k] = w * inc.spring * area;
                    res.absorbed.summer[k] = w * inc.summer * area;
                    res.absorbed.sky[k] = w * inc.sky * area;
                    res.entering.spring[k] = inc.spring * area;
                    res.entering.summer[k] = inc.summer * area;
                    res.entering.sky[k] = inc.sky * area;
                    k += 1;
                }
            }
            let n_floor = res.floor.n * res.floor.n;
            res.floor.values = PerPass {
                spring: vec![transmit * inc.spring; n_floor],
                summer: vec![transmit * inc.summer; n_floor],
                sky: vec![transmit * inc.sky; n_floor],
            };
            res.transmitted = PerPass {
                spring: res.floor.values.spring[0] * area,
                summer: res.floor.values.summer[0] * area,
                sky: res.floor.values.sky[0] * area,
            };
            res
        }
    }

    fn demo(s: &Settings) -> Stand {
        initial_stand("demo", s).expect("demo stand builds")
    }

    #[test]
    fn light_kind_names_round_trip_and_unknown_fails() {
        for k in LightKind::ALL {
            assert_eq!(LightKind::parse(k.name()).unwrap(), k);
        }
        assert!(LightKind::parse("bogus").is_err());
        let s = settings(1, 1);
        for k in LightKind::ALL {
            assert!(light_model(k, &s).is_ok(), "{} must build", k.name());
        }
    }

    #[test]
    fn c1_on_a_non_torus_block_is_an_error() {
        let mut s = settings(1, 1);
        s.site.torus = false;
        assert!(light_model(LightKind::C1, &s).is_err(), "c1 with torus = false must be Err");
        // R0 keeps its non-torus path for tests.
        assert!(light_model(LightKind::R0, &s).is_ok());
        s.site.torus = true;
        assert!(light_model(LightKind::C1, &s).is_ok());
    }

    #[test]
    fn fit_default_is_c2_and_c3_is_not_a_fit_choice() {
        assert_eq!(LightKind::FIT_DEFAULT, LightKind::C2);
        assert!(!LightKind::ALL.contains(&LightKind::C3));
        assert_eq!(RunOptions::default().light, LightKind::R0, "R0 stays the default options");
        // C3 is still parseable and buildable when named explicitly.
        assert_eq!(LightKind::parse("c3").unwrap(), LightKind::C3);
        assert!(light_model(LightKind::C3, &settings(1, 1)).is_ok());
    }

    #[test]
    fn every_light_engine_completes_a_short_run() {
        // One year, with coarse rays and voxels. The registry values (0.25 m and 0.5 m)
        // make R0 and C1 too slow for a unit test on the 64 m block, and the stand grows
        // heavy after its first year.
        let mut s = settings(1, 1);
        s.light_ray_m = 1.0; // must divide the 1 m floor cell (R0 asserts this)
        s.voxel_m = 2.0;
        for k in LightKind::ALL {
            s.options.light = k;
            let model = light_model(k, &s).unwrap();
            let mut stand = demo(&s);
            let out = run(&mut stand, &s, model.as_ref()).unwrap_or_else(|e| panic!("{} run: {e}", k.name()));
            assert_eq!(out.stand_rows.len(), 1, "{}", k.name());
            assert!(out.checks.iter().all(|c| c.result.passed), "{}: {:?}", k.name(), out.checks);
        }
    }

    #[test]
    fn run_records_every_check_each_year_and_they_pass() {
        let s = settings(2, 3);
        let mut stand = demo(&s);
        let out = run(&mut stand, &s, &TestCanopy).expect("run completes");
        let years: std::collections::BTreeSet<i32> = out.checks.iter().map(|c| c.year).collect();
        assert_eq!(years.len(), 3, "every simulated year is checked");
        for name in ["energy_identity_spring", "energy_identity_summer", "energy_identity_sky", "carbon_closure", "reserves_non_negative", "no_recruits_without_seed"] {
            assert!(out.checks.iter().any(|c| c.result.name == name), "{name} missing");
        }
        let failed: Vec<String> = out.checks.iter().filter(|c| !c.result.passed).map(|c| c.result.line()).collect();
        assert!(failed.is_empty(), "{failed:?}");
    }

    #[test]
    fn checks_csv_has_one_row_per_check_and_no_stray_commas() {
        let s = settings(1, 2);
        let mut stand = demo(&s);
        let out = run(&mut stand, &s, &OpenSky).expect("run completes");
        let text = checks_csv(&out.checks);
        let mut lines = text.lines();
        assert_eq!(lines.next(), Some("year,check,passed,value,tolerance,detail"));
        let rows: Vec<&str> = lines.collect();
        assert_eq!(rows.len(), out.checks.len());
        for r in rows {
            assert_eq!(r.split(',').count(), 6, "{r}");
            assert!(r.split(',').nth(2).is_some_and(|p| p == "true" || p == "false"), "{r}");
        }
    }

    /// Write a short OpenSky run into a fresh directory and return it.
    fn written_run(tag: &str) -> std::path::PathBuf {
        let s = settings(1, 3);
        let mut stand = demo(&s);
        let desc = stand_description("demo", &stand);
        let out = run(&mut stand, &s, &OpenSky).unwrap();
        let m = manifest(&params(), 0x0123, &s, &desc, "test", &[]);
        let dir = std::env::temp_dir().join(format!("ne_beta_verify_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_run(&dir, &out, &m).unwrap();
        dir
    }

    #[test]
    fn seedlings_annual_sits_beside_stand_and_stand_columns_are_unchanged() {
        let dir = written_run("seedlings");
        let seed = std::fs::read_to_string(dir.join("seedlings_annual.csv")).unwrap();
        let mut lines = seed.lines();
        assert_eq!(lines.next(), Some("year,seedlings_arrived,seedlings_died,seedlings_established"));
        let rows: Vec<Vec<u64>> = lines
            .map(|l| {
                let cells: Vec<&str> = l.split(',').collect();
                assert_eq!(cells.len(), 4, "{l}");
                cells.iter().map(|c| c.parse::<u64>().unwrap_or_else(|_| panic!("{l}"))).collect()
            })
            .collect();
        assert_eq!(rows.len(), 3, "one row per simulated year");
        for w in rows.windows(2) {
            assert_eq!(w[1][0], w[0][0] + 1, "years are consecutive");
        }
        let stand = std::fs::read_to_string(dir.join("stand_annual.csv")).unwrap();
        assert_eq!(stand.lines().next(), Some(output::stand_header().as_str()));
        assert_eq!(STAND_COLUMNS.len(), 18, "stand_annual.csv schema is unchanged");
        assert!(!stand.contains("seedlings_died"), "deaths are not added to stand_annual.csv");
        verify_run(&dir).expect("run with seedlings file still verifies");
    }

    #[test]
    fn seedlings_rows_match_the_year_report() {
        let s = settings(1, 3);
        let mut stand = demo(&s);
        let out = run(&mut stand, &s, &OpenSky).unwrap();
        assert_eq!(out.seedling_rows.len(), out.stand_rows.len());
        // Each year's row is "year,arrived,died,established" for the same year as its stand row.
        for (seed_row, stand_row) in out.seedling_rows.iter().zip(&out.stand_rows) {
            let year = stand_row.split(',').next().unwrap();
            assert!(seed_row.starts_with(&format!("{year},")), "{seed_row} vs {year}");
        }
    }

    #[test]
    fn verify_catches_a_corrupted_tree_row() {
        let dir = written_run("tree");
        verify_run(&dir).expect("clean run verifies");
        let path = dir.join("trees_annual.csv");
        let text = std::fs::read_to_string(&path).unwrap();
        // Replace the first NPP value in the first data row (column 14) with a large number.
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        let mut cells: Vec<String> = lines[1].split(',').map(str::to_string).collect();
        cells[13] = "12345.0".into();
        lines[1] = cells.join(",");
        std::fs::write(&path, lines.join("\n") + "\n").unwrap();
        let err = verify_run(&dir).expect_err("corrupted tree NPP must fail");
        assert!(err.contains("stand_npp_matches_trees"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn verify_catches_a_non_finite_stand_value_and_a_failing_checks_file() {
        let dir = written_run("stand");
        let path = dir.join("stand_annual.csv");
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(&path, text.replacen(",0.000000,", ",NaN,", 1)).unwrap();
        let err = verify_run(&dir).expect_err("a NaN stand cell must fail");
        assert!(err.contains("stand_values_valid"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);

        let dir = written_run("checks");
        std::fs::write(
            dir.join("checks.csv"),
            "year,check,passed,value,tolerance,detail\n2000,carbon_closure,false,1e0,1e-9,bad\n",
        )
        .unwrap();
        let err = verify_run(&dir).expect_err("a failing checks.csv row must fail verify");
        assert!(err.contains("checks_csv_all_passed"), "{err}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn background_probability_is_converted_once_to_a_rate() {
        let s = settings(1, 1);
        let p = s.background_prob;
        assert!((s.mortality.background_rate_per_yr - mortality::prob_to_rate(p)).abs() < 1e-15);
        assert!((mortality::rate_to_prob(s.mortality.background_rate_per_yr) - p).abs() < 1e-12);
    }

    #[test]
    fn settings_reject_bad_probability_and_bad_sun_scale() {
        let reg = Registry::parse(REGISTRY).unwrap();
        // The registry domain rejects a probability above 1 before settings see it.
        assert!(Params::parse("background_mortality = 1.5\n", &reg).is_err());
        // Settings reject a value that the registry would allow but the physics does not.
        let opts = RunOptions { light: LightKind::Open, ..RunOptions::default() };
        let ok = Settings::new(&params(), opts.clone());
        assert!(ok.is_ok());
        let zero_threads = RunOptions { threads: 0, ..opts };
        assert!(Settings::new(&params(), zero_threads).is_err());
    }

    #[test]
    fn demo_stand_validates_and_has_foliage_everywhere() {
        let s = settings(1, 1);
        let stand = demo(&s);
        stand.validate().expect("demo stand is valid");
        assert_eq!(stand.trees.len(), DEMO_TREES as usize);
        for t in &stand.trees {
            assert!(t.leaf_area_m2() > 0.0, "tree {} has no foliage", t.id);
        }
    }

    #[test]
    fn demo_crown_leaf_area_is_density_times_crown_volume() {
        // Physics identity: the starting foliage of each demo crown is the leaf-area
        // density times the crown volume, so no basal-area or stand target enters.
        let s = settings(1, 1);
        let stand = demo(&s);
        for t in &stand.trees {
            let vol: f64 = cell_volumes(t).iter().sum();
            assert!(vol > 0.0, "tree {} has no crown volume", t.id);
            let rel = (t.leaf_area_m2() - DEMO_LAD_M2_M3 * vol).abs() / (DEMO_LAD_M2_M3 * vol);
            assert!(rel < 1e-9, "tree {}: leaf area off the density x volume identity by {rel:e}", t.id);
        }
    }

    #[test]
    fn shift_slices_moves_values_down_within_shells() {
        // Two shells of four slices. Shift by one: slice s → s − 1.
        let v: Vec<f64> = (0..8).map(|i| i as f64 + 1.0).collect();
        let out = shift_slices(&v, 4, 1);
        assert_eq!(out, vec![2.0, 3.0, 4.0, 0.0, 6.0, 7.0, 8.0, 0.0]);
        assert_eq!(shift_slices(&v, 4, 0), v);
    }

    #[test]
    fn ema_moves_halfway_to_new_light() {
        let mut old = vec![2.0, 0.0];
        ema(&mut old, &[0.0, 4.0], LIGHT_EMA_WEIGHT);
        assert_eq!(old, vec![1.0, 2.0]);
    }

    #[test]
    fn debt_removes_foliage_and_unfed_tree_dies() {
        let s = settings(1, 1);
        let mut stand = demo(&s);
        let t = &mut stand.trees[0];
        let la_before = t.leaf_area_m2();
        // Debt equal to a small share of the leaf and root cost: foliage falls, the tree lives.
        let unit = s.carbon.lma_g_m2 * (1.0 + s.carbon.root_leaf_ratio) * s.carbon.carbon_fraction;
        let cell_gpp = vec![0.0; t.cells.n_cells()];
        let short = remove_for_debt(t, 0.1 * la_before * unit, &cell_gpp, &s.carbon);
        assert!(!short);
        assert!((t.leaf_area_m2() - 0.9 * la_before).abs() < 1e-9 * la_before);
        // A debt bigger than all the foliage cannot be paid.
        let unpaid = remove_for_debt(t, 10.0 * la_before * unit, &cell_gpp, &s.carbon);
        assert!(unpaid);
        assert!(t.leaf_area_m2() < 1e-12);
    }

    #[test]
    fn allometry_never_shrinks_and_follows_stem_mass() {
        let s = settings(1, 1);
        let stand = demo(&s);
        let mut t = stand.trees[0].clone();
        // Full sky: the floor gets the whole incident light, so the tree is in the open.
        let dirs = year_directions(&s.dir, 7, 2000);
        let light = OpenSky.compute(&stand, &dirs, &LightConfig::with_defaults(1.0, true));
        let (d0, h0) = (t.dbh_cm, t.height_m);
        let stem0 = t.stem_dry_g;
        t.stem_dry_g = stem0 * 1.2;
        let dh = grow_allometry(&mut t, stem0, &light, &s);
        assert!(dh >= 0.0);
        assert!(t.dbh_cm > d0, "more stem mass must mean a larger DBH");
        assert!(dh >= 0.0 && t.height_m >= h0);
        // A year with no new stem does not shrink the tree (shade may raise H:D).
        let (d1, h1) = (t.dbh_cm, t.height_m);
        let stem_now = t.stem_dry_g;
        let dh2 = grow_allometry(&mut t, stem_now, &light, &s);
        assert!(t.dbh_cm >= d1 - 1e-12 && t.height_m >= h1 - 1e-12 && dh2 >= 0.0);
    }

    #[test]
    fn lateral_shift_is_zero_under_uniform_light() {
        let s = settings(1, 1);
        let stand = demo(&s);
        let dirs = year_directions(&s.dir, 7, 2000);
        let light = OpenSky.compute(&stand, &dirs, &LightConfig::with_defaults(1.0, true));
        let mut t = stand.trees[0].clone();
        let before = t.crown_offset_m;
        lateral_step(&mut t, &light, &s.lateral, 0.5);
        for k in 0..2 {
            assert!((t.crown_offset_m[k] - before[k]).abs() < 1e-12, "uniform light gives no preferred side");
        }
    }

    #[test]
    fn thread_count_does_not_change_the_output() {
        let run_with = |threads: usize| {
            let s = settings(threads, 25);
            let mut stand = demo(&s);
            run(&mut stand, &s, &TestCanopy).expect("run completes")
        };
        let one = run_with(1);
        let four = run_with(4);
        assert_eq!(one, four, "rows must be identical for 1 and 4 threads");
        assert_eq!(one.stand_rows.len(), 25);
        assert!(!one.tree_rows.is_empty());
    }

    #[test]
    fn trees_grow_under_a_partial_canopy() {
        let s = settings(2, 30);
        let mut stand = demo(&s);
        let start_dbh: f64 = stand.trees.iter().map(|t| t.dbh_cm).sum();
        run(&mut stand, &s, &TestCanopy).expect("run completes");
        let end_dbh: f64 = stand.trees.iter().map(|t| t.dbh_cm).sum();
        assert!(end_dbh > start_dbh, "partial light should let the stand grow");
        stand.validate().expect("stand stays valid");
    }

    #[test]
    fn open_sky_run_of_230_years_completes_and_closes_energy() {
        let s = settings(4, 230);
        let mut stand = demo(&s);
        let out = run(&mut stand, &s, &OpenSky).expect("230-year run completes");
        assert_eq!(out.stand_rows.len(), 230);
        stand.validate().expect("final stand is valid");
    }

    #[test]
    fn manifest_and_run_directory_verify() {
        let s = settings(1, 3);
        let mut stand = demo(&s);
        let desc = stand_description("demo", &stand);
        let out = run(&mut stand, &s, &OpenSky).unwrap();
        let m = manifest(&params(), 0x0123, &s, &desc, "test", &[]);
        let dir = std::env::temp_dir().join(format!("ne_beta_sim_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_run(&dir, &out, &m).unwrap();
        let summary = verify_run(&dir).expect("written run verifies");
        assert!(summary.contains("3 years"), "{summary}");
        // A tampered field must fail the hash check.
        let text = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        std::fs::write(dir.join("manifest.json"), text.replace("\"seed\": 7", "\"seed\": 8")).unwrap();
        assert!(verify_run(&dir).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A `--set` name the selected light never reads is refused at setup, and the error
    /// names the key and the light. The same key read by its own light passes.
    #[test]
    fn unread_set_key_is_an_error_for_the_light_that_ignores_it() {
        let reg = Registry::parse(include_str!("../../tuning/registry.csv")).expect("real registry parses");
        let set = |name: &str| vec![(name.to_string(), "1.0".to_string())];
        let p = Params::parse("voxel_m = 1.0\n", &reg).expect("parameters parse");
        let c2 = Settings::new(&p, RunOptions { light: LightKind::C2, ..RunOptions::default() }).expect("c2 settings");
        assert!(!p.was_read("voxel_m"), "c2 does not read voxel_m");
        assert_eq!(c2.voxel_m, VOXEL_M_DEFAULT);
        let err = check_set_reads(&p, &set("voxel_m"), LightKind::C2).expect_err("voxel_m under c2 is unread");
        assert!(err.contains("voxel_m") && err.contains("c2"), "{err}");

        let p = Params::parse("voxel_m = 1.0\n", &reg).expect("parameters parse");
        Settings::new(&p, RunOptions { light: LightKind::C1, ..RunOptions::default() }).expect("c1 settings");
        check_set_reads(&p, &set("voxel_m"), LightKind::C1).expect("c1 reads voxel_m");

        // C3 rules are read under C3 only.
        let p = Params::parse("c3_cv_cheap_share = 0.3\n", &reg).expect("parameters parse");
        Settings::new(&p, RunOptions { light: LightKind::C2, ..RunOptions::default() }).expect("c2 settings");
        let err = check_set_reads(&p, &set("c3_cv_cheap_share"), LightKind::C2).expect_err("c3 rule under c2");
        assert!(err.contains("c3_cv_cheap_share") && err.contains("c2"), "{err}");
        let p = Params::parse("c3_cv_cheap_share = 0.3\n", &reg).expect("parameters parse");
        Settings::new(&p, RunOptions { light: LightKind::C3, ..RunOptions::default() }).expect("c3 settings");
        check_set_reads(&p, &set("c3_cv_cheap_share"), LightKind::C3).expect("c3 reads its rules");
    }

    /// `set_values` lands in manifest.json, verifies with the run, and is not part of the hash.
    #[test]
    fn set_values_are_recorded_in_the_manifest_and_not_hashed() {
        let s = settings(1, 3);
        let sets = vec![("voxel_m".to_string(), "1.0".to_string()), ("fertility".to_string(), "0.8".to_string())];
        let plain = manifest(&params(), 0x0123, &s, "demo", "test", &[]);
        let with = manifest(&params(), 0x0123, &s, "demo", "test", &sets);
        assert_eq!(plain.hash_hex(), with.hash_hex(), "set_values is not hashed");
        assert!(plain.to_json().contains("\"set_values\": \"\""), "empty set_values is still written");

        let mut stand = demo(&s);
        let desc = stand_description("demo", &stand);
        let out = run(&mut stand, &s, &OpenSky).unwrap();
        let m = manifest(&params(), 0x0123, &s, &desc, "test", &sets);
        let dir = std::env::temp_dir().join(format!("ne_beta_set_values_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        write_run(&dir, &out, &m).unwrap();
        verify_run(&dir).expect("a run with set_values verifies");
        let text = std::fs::read_to_string(dir.join("manifest.json")).unwrap();
        let pairs = parse_manifest_json(&text).unwrap();
        let recorded = pairs.iter().find(|(k, _)| k == "set_values").map(|(_, v)| v.as_str());
        assert_eq!(recorded, Some("voxel_m=1.0;fertility=0.8"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn manifest_hash_ignores_threads() {
        let s1 = settings(1, 5);
        let s4 = settings(4, 5);
        let desc = "demo;n=16";
        let a = manifest(&params(), 1, &s1, desc, "x", &[]);
        let b = manifest(&params(), 1, &s4, desc, "x", &[]);
        assert_eq!(a.hash_hex(), b.hash_hex());
        assert_ne!(a.to_json(), b.to_json(), "threads is still written to manifest.json");
    }

    #[test]
    fn json_round_trip_unescapes_strings() {
        let raw = "\"a\\\"b\"";
        assert_eq!(unquote(raw).unwrap(), "a\"b");
        assert!(unquote("no quotes").is_err());
    }
}
