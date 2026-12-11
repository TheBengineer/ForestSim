//! Recruitment (T25, wave-2 fixes M8): seed arrival, germination, seedling
//! survival on light, seedling cohorts, and handover of seedlings to trees at
//! 1.37 m (SPEC §8, PLAN_V4 §6.5).
//!
//! Order within one simulation year ([`step`]):
//! 1. Seed arrival. The seed density at each cell comes from [`seed_field`].
//!    Under the default rule ([`BoundaryRule::UniformPlusLocal`], option B) it is
//!    a uniform outside seed rain plus a local kernel from in-plot seed trees.
//!    Under [`BoundaryRule::Torus`] (option A) the block is a torus and the
//!    kernel from the in-plot trees carries the whole input. Germination is not
//!    light-limited, so every arriving seed becomes a seedling at its position.
//!    Germination is already folded into the effective seed input (WAVE1_DECISIONS Q6).
//! 2. Survival. Each seedling survives this year with probability
//!    `S_spring(r_spring) · S_summer(r_summer)`, where `r` is the relative floor
//!    light at its position (`FloorGrid::sample` ÷ incident light, per pass).
//!    The draw is keyed by the seedling's id, so a seedling's fate does not
//!    depend on the other seedlings in its cohort.
//! 3. Growth of surviving seedlings, by a placeholder rule.
//! 4. Handover. Each seedling whose own height reaches
//!    [`RecruitParams::handover_height_m`] (1.37 m) becomes a tree at its
//!    position, taking the next id from `Stand::next_tree_id`. Each new tree's
//!    lagged light per unit leaf area comes from the light that its
//!    crown intercepts (see [`handover_light_per_leaf_area`]), not from the
//!    floor light times leaf area, which overstated light when LAI exceeded 1.
//!
//! Random draws use [`Stream::SeedArrival`] for arrival, [`Stream::Mast`] for mast and [`Stream::SeedlingSurvival`] for survival
//! draws. Each draw is keyed by a counter, so the result does not depend on
//! iteration order or thread count. Survival draws use entity ids with the top
//! bit set, which cannot collide with arrival entities (those are below 2⁶³).
//! `SeedlingSurvival` (7) and `Handover` (8) were approved in WAVE3 and are in `rng.rs`.
//!
//! **Placeholders.** Every value in [`RecruitParams::default`] is `[ph]` (a
//! placeholder). No row in `tools/tuning/registry.csv` covers the seedling
//! survival curve, dispersal scale, mast frequency, seedling allometry, or the
//! local fecundity and outside species mix, and PLAN_V4 §5 drops seedling
//! survival from `params.rs`. The values are therefore passed in through this
//! struct until registry rows exist.

use std::f64::consts::PI;

use crate::geom;
use crate::light::{LightResult, Pass, PerPass};
use crate::rng::{u01, Stream};
use crate::species::Species;
use crate::state::{Cohort, CrownCells, Seedling, Stand, Tree, HANDOVER_HEIGHT_M};

/// Number of species; must equal `Species::ALL.len()`.
pub const N_SPECIES: usize = 8;

/// Seedling survival as a saturating function of relative light.
///
/// `S(r) = s_max · r / (r + half)`, with `r` clamped to `[0, 1]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SurvivalCurve {
    /// Survival at full relative light, dimensionless in `[0, 1]`. `[ph]`
    pub s_max: f64,
    /// Relative light at half of `s_max`, dimensionless, > 0. `[ph]`
    pub half_rel_light: f64,
}

impl SurvivalCurve {
    /// Survival probability for one year at relative light `rel`.
    pub fn at(&self, rel: f64) -> f64 {
        let r = if rel.is_finite() { rel.clamp(0.0, 1.0) } else { 0.0 };
        self.s_max * r / (r + self.half_rel_light)
    }
}

/// Seed-boundary rule (WAVE1 / BUILD_PLAN R6, WAVE2 Q20).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoundaryRule {
    /// Option A: the block is a torus. Each in-plot seed tree contributes to
    /// every point through its nearest periodic image. `seed_input_per_m2_yr`
    /// is the block-mean seed density, split across cells by the kernel. A
    /// pasture with no seed sources gets no seed.
    Torus,
    /// Option B (default): a uniform outside seed rain at
    /// `seed_input_per_m2_yr`, split across species by
    /// [`RecruitParams::outside_species_mix`], plus a local kernel from the
    /// in-plot seed trees. Each tree produces
    /// [`RecruitParams::local_fecundity_per_m2_ba`] × basal area seedlings per
    /// year, spread by the dispersal kernel. A pasture start therefore receives
    /// seed rain.
    UniformPlusLocal,
}

/// Recruitment parameters. Every default is a placeholder (`[ph]`); see the
/// module docs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecruitParams {
    /// Seed-boundary rule (R6).
    pub boundary: BoundaryRule,
    /// Years of light history kept per cohort, 1 to MAX_HISTORY_YEARS. Default HISTORY_YEARS.
    pub history_years: usize,
    /// Equal-volume shells per broadleaf crown (registry `crown_cells_shell`). Default 3.
    pub crown_shell: u8,
    /// Height slices per crown (registry `crown_cells_slice`). Default 4.
    pub crown_slice: u8,
    /// Dispersal kernel scale λ, m. The kernel is `exp(−d/λ) / (2πλ²)`, which integrates to 1 over the plane. `[ph]`
    pub dispersal_scale_m: f64,
    /// Smallest DBH of a seed source, cm. `[ph]`
    pub seed_source_min_dbh_cm: f64,
    /// Local seed production per m² of basal area, seedlings per m² BA per year, ≥ 0.
    /// Used by [`BoundaryRule::UniformPlusLocal`] only. `[ph]`
    pub local_fecundity_per_m2_ba: f64,
    /// Species share of the outside seed rain, dimensionless, each ≥ 0, summing to 1.
    /// Used by [`BoundaryRule::UniformPlusLocal`] only. `[ph]`
    pub outside_species_mix: [f64; N_SPECIES],
    /// Probability that a year is a mast year, in `[0, 1)`. `[ph]`
    pub mast_probability: f64,
    /// Seed-input multiplier in a mast year, ≥ 0. Non-mast years take the
    /// multiplier that makes the long-run mean 1. Requires
    /// `mast_probability · mast_multiplier ≤ 1`. `[ph]`
    pub mast_multiplier: f64,
    /// Target seed-field cell size, m. The block is divided into
    /// `round(side / target)` cells per side, so the cell is exact. `[ph]`
    pub grid_cell_target_m: f64,
    /// Survival on spring leaf-off light (SPEC §2.1). `[ph]`
    pub spring_survival: SurvivalCurve,
    /// Survival on summer leaf-on light (SPEC §2.2). `[ph]`
    pub summer_survival: SurvivalCurve,
    /// Height of a new seedling, m. `[ph]`
    pub seedling_height_m: f64,
    /// Maximum height growth per year, m. Scaled by `r / (r + half)`, where `r`
    /// is the seedling's relative summer light. `[ph]`
    pub height_growth_max_m_per_yr: f64,
    /// Relative light at half of maximum growth. `[ph]`
    pub height_growth_half_rel_light: f64,
    /// Height at which a seedling becomes a tree, m (1.37 m, DBH height). Fixed by definition.
    pub handover_height_m: f64,
    /// Height-to-DBH ratio, cm of height per cm of DBH, > 0. `[ph]`
    pub hd_ratio: f64,
    /// Leaf-area density of a handed-over crown, m² m⁻³, ≥ 0. The foliage is this
    /// density times the crown volume from the same geometry the tree uses after
    /// handover ([`crate::geom::crown_geometry`]), so the density stays fixed as the
    /// crown is born. Same placeholder as the demo stand (`sim::DEMO_LAD_M2_M3`). `[ph]`
    pub leaf_area_density_m2_m3: f64,
    /// Stem dry mass per metre of height, g m⁻¹, ≥ 0. `[ph]`
    pub stem_g_per_height_m: f64,
    /// Extinction per crown cell, m⁻¹, ≥ 0. Placeholder for k = 0.5·Ω·LAD (SPEC §12 item 1). `[ph]`
    pub extinction_per_m: f64,
    /// Crown radius per metre of height, dimensionless, ≥ 0. `[ph]`
    pub crown_radius_per_height: f64,
    /// Crown base height as a fraction of height, in `[0, 1]`. `[ph]`
    pub crown_base_per_height: f64,
}

impl Default for RecruitParams {
    fn default() -> Self {
        RecruitParams {
            boundary: BoundaryRule::UniformPlusLocal,
            history_years: crate::state::HISTORY_YEARS,
            crown_shell: 3,
            crown_slice: 4,
            dispersal_scale_m: 20.0,
            seed_source_min_dbh_cm: 10.0,
            local_fecundity_per_m2_ba: 200.0,
            outside_species_mix: [1.0 / N_SPECIES as f64; N_SPECIES],
            mast_probability: 0.2,
            mast_multiplier: 4.0,
            grid_cell_target_m: 1.0,
            spring_survival: SurvivalCurve { s_max: 0.9, half_rel_light: 0.05 },
            summer_survival: SurvivalCurve { s_max: 0.9, half_rel_light: 0.05 },
            seedling_height_m: 0.05,
            height_growth_max_m_per_yr: 0.5,
            height_growth_half_rel_light: 0.2,
            handover_height_m: 1.37,
            hd_ratio: 80.0,
            leaf_area_density_m2_m3: 0.25,
            stem_g_per_height_m: 1000.0,
            extinction_per_m: 0.5,
            crown_radius_per_height: 0.3,
            crown_base_per_height: 0.5,
        }
    }
}

impl RecruitParams {
    /// Check every field against its domain. Called by [`step`].
    pub fn validate(&self) -> Result<(), String> {
        let fin = |v: f64| v.is_finite();
        let pos = |v: f64| fin(v) && v > 0.0;
        let nonneg = |v: f64| fin(v) && v >= 0.0;
        if !pos(self.dispersal_scale_m) {
            return Err("dispersal scale must be finite and > 0".into());
        }
        if !nonneg(self.seed_source_min_dbh_cm) {
            return Err("seed source DBH threshold must be finite and ≥ 0".into());
        }
        if !nonneg(self.local_fecundity_per_m2_ba) {
            return Err("local fecundity must be finite and ≥ 0".into());
        }
        if self.outside_species_mix.iter().any(|&m| !nonneg(m)) {
            return Err("outside species mix must be finite and ≥ 0".into());
        }
        let mix_sum: f64 = self.outside_species_mix.iter().sum();
        if (mix_sum - 1.0).abs() > 1e-9 {
            return Err("outside species mix must sum to 1".into());
        }
        if !(fin(self.mast_probability) && (0.0..1.0).contains(&self.mast_probability)) {
            return Err("mast probability must lie in [0, 1)".into());
        }
        if !nonneg(self.mast_multiplier) || self.mast_probability * self.mast_multiplier > 1.0 {
            return Err("mast multiplier must be ≥ 0 and p·multiplier ≤ 1".into());
        }
        if !pos(self.grid_cell_target_m) {
            return Err("grid cell target must be finite and > 0".into());
        }
        for (name, c) in [("spring", &self.spring_survival), ("summer", &self.summer_survival)] {
            if !(fin(c.s_max) && (0.0..=1.0).contains(&c.s_max)) {
                return Err(format!("{name} survival s_max must lie in [0, 1]"));
            }
            if !pos(c.half_rel_light) {
                return Err(format!("{name} survival half-light must be finite and > 0"));
            }
        }
        if !pos(self.seedling_height_m) {
            return Err("seedling height must be finite and > 0".into());
        }
        if !nonneg(self.height_growth_max_m_per_yr) {
            return Err("height growth must be finite and ≥ 0".into());
        }
        if !pos(self.height_growth_half_rel_light) {
            return Err("height growth half-light must be finite and > 0".into());
        }
        if self.handover_height_m != HANDOVER_HEIGHT_M {
            return Err("handover height is fixed at 1.37 m".into());
        }
        if !pos(self.hd_ratio) {
            return Err("height:DBH ratio must be finite and > 0".into());
        }
        if !nonneg(self.leaf_area_density_m2_m3)
            || !nonneg(self.stem_g_per_height_m)
            || !nonneg(self.extinction_per_m)
            || !nonneg(self.crown_radius_per_height)
        {
            return Err("handover allometry values must be finite and ≥ 0".into());
        }
        if !(fin(self.crown_base_per_height) && (0.0..=1.0).contains(&self.crown_base_per_height)) {
            return Err("crown base fraction must lie in [0, 1]".into());
        }
        Ok(())
    }
}

/// Mast multiplier for one year. Drawn from [`Stream::Mast`], entity 0, draw 0.
///
/// Mast years take `mast_multiplier`. Other years take the value that makes
/// the long-run mean 1.
pub fn mast_factor(seed: u64, year: i32, p: &RecruitParams) -> f64 {
    let u = u01(seed, Stream::Mast, year, 0, 0);
    let off = (1.0 - p.mast_probability * p.mast_multiplier) / (1.0 - p.mast_probability);
    if u < p.mast_probability {
        p.mast_multiplier
    } else {
        off
    }
}

/// Seed density on the seed grid, by cell and species.
#[derive(Clone, Debug, PartialEq)]
pub struct SeedField {
    /// Cells per side.
    pub n: usize,
    /// Cell size, m (`block side / n`).
    pub cell_m: f64,
    /// Per cell (row-major, `iy * n + ix`), per species, seedlings per m² of
    /// ground per year before the mast factor.
    pub density: Vec<[f64; N_SPECIES]>,
}

/// Index of a species in [`Species::ALL`].
pub fn species_index(s: Species) -> usize {
    Species::ALL
        .iter()
        .position(|&x| x == s)
        .expect("every species is in Species::ALL")
}

/// Minimum-image offset on a torus of side `side`, m.
fn min_image(d: f64, side: f64) -> f64 {
    d - side * (d / side).round()
}

/// Grid cells per side and cell size, m.
fn grid(stand: &Stand, p: &RecruitParams) -> (usize, f64) {
    let side = stand.site.block_side_m;
    let n = ((side / p.grid_cell_target_m).round() as usize).max(1);
    (n, side / n as f64)
}

/// Seed sources: (x, y, DBH², species index) for every tree at or above the DBH threshold.
fn seed_sources(stand: &Stand, p: &RecruitParams) -> Vec<(f64, f64, f64, usize)> {
    stand
        .trees
        .iter()
        .filter(|t| t.dbh_cm >= p.seed_source_min_dbh_cm && t.dbh_cm > 0.0)
        .map(|t| (t.x_m, t.y_m, t.dbh_cm * t.dbh_cm, species_index(t.species)))
        .collect()
}

/// Option A shares: the torus kernel from DBH²-weighted seed sources, normalised
/// so the mean over cells of the sum over species is 1. `None` with no sources.
fn torus_shares(stand: &Stand, p: &RecruitParams, n: usize, cell: f64) -> Option<Vec<[f64; N_SPECIES]>> {
    let side = stand.site.block_side_m;
    let sources = seed_sources(stand, p);
    if sources.is_empty() {
        return None;
    }
    let lam = p.dispersal_scale_m;
    let norm = 1.0 / (2.0 * PI * lam * lam);
    let mut field = vec![[0.0f64; N_SPECIES]; n * n];
    for iy in 0..n {
        for ix in 0..n {
            let cx = (ix as f64 + 0.5) * cell;
            let cy = (iy as f64 + 0.5) * cell;
            let cell_field = &mut field[iy * n + ix];
            for &(x, y, w, s) in &sources {
                let (dx, dy) = (min_image(cx - x, side), min_image(cy - y, side));
                let d = (dx * dx + dy * dy).sqrt();
                cell_field[s] += w * norm * (-d / lam).exp();
            }
        }
    }
    let total: f64 = field.iter().map(|f| f.iter().sum::<f64>()).sum();
    let mean = total / (n * n) as f64;
    if !(mean.is_finite() && mean > 0.0) {
        return None;
    }
    for f in &mut field {
        for v in f.iter_mut() {
            *v /= mean;
        }
    }
    Some(field)
}

/// Option B local term: seeds per m² of ground per year from in-plot seed
/// trees. Each tree produces `local_fecundity_per_m2_ba × basal area` seedlings
/// per year, spread by the dispersal kernel (min-image on the block torus).
fn local_density(stand: &Stand, p: &RecruitParams, n: usize, cell: f64) -> Vec<[f64; N_SPECIES]> {
    let side = stand.site.block_side_m;
    let lam = p.dispersal_scale_m;
    let norm = 1.0 / (2.0 * PI * lam * lam);
    // Seedlings per year from each source tree, from its basal area.
    let sources: Vec<(f64, f64, f64, usize)> = stand
        .trees
        .iter()
        .filter(|t| t.dbh_cm >= p.seed_source_min_dbh_cm && t.dbh_cm > 0.0)
        .map(|t| {
            let ba_m2 = PI * (t.dbh_cm / 200.0) * (t.dbh_cm / 200.0);
            (t.x_m, t.y_m, p.local_fecundity_per_m2_ba * ba_m2, species_index(t.species))
        })
        .collect();
    let mut field = vec![[0.0f64; N_SPECIES]; n * n];
    if p.local_fecundity_per_m2_ba == 0.0 {
        return field;
    }
    for iy in 0..n {
        for ix in 0..n {
            let cx = (ix as f64 + 0.5) * cell;
            let cy = (iy as f64 + 0.5) * cell;
            let cell_field = &mut field[iy * n + ix];
            for &(x, y, produce, s) in &sources {
                let (dx, dy) = (min_image(cx - x, side), min_image(cy - y, side));
                let d = (dx * dx + dy * dy).sqrt();
                cell_field[s] += produce * norm * (-d / lam).exp();
            }
        }
    }
    field
}

/// Seed density by cell and species, seedlings per m² of ground per year, before the mast factor.
///
/// Option A ([`BoundaryRule::Torus`]): `seed_input_per_m2_yr` × the normalised torus
/// shares, or `None` with no seed sources.
///
/// Option B ([`BoundaryRule::UniformPlusLocal`]): the uniform outside rain
/// `seed_input_per_m2_yr × outside_species_mix`, plus the local kernel. Always `Some`.
pub fn seed_field(stand: &Stand, p: &RecruitParams) -> Option<SeedField> {
    let (n, cell) = grid(stand, p);
    let input = stand.seed_input_per_m2_yr;
    let density: Vec<[f64; N_SPECIES]> = match p.boundary {
        BoundaryRule::Torus => torus_shares(stand, p, n, cell)?
            .iter()
            .map(|f| f.map(|v| v * input))
            .collect(),
        BoundaryRule::UniformPlusLocal => {
            let outside = p.outside_species_mix.map(|m| m * input);
            let mut d = local_density(stand, p, n, cell);
            for f in d.iter_mut() {
                for s in 0..N_SPECIES {
                    f[s] += outside[s];
                }
            }
            d
        }
    };
    Some(SeedField { n, cell_m: cell, density })
}

/// Draw entity for a seedling's survival, keyed by its stable id. The top bit
/// is set, so the entity cannot collide with arrival entities
/// (`c · N_SPECIES + s`, below 2⁶³).
fn survival_entity(id: u32) -> u64 {
    (id as u64) | (1u64 << 63)
}

/// Largest seedling id in the stand, plus one, or 0 when there are none.
fn next_free_seedling_id(stand: &Stand) -> u32 {
    stand
        .cohorts
        .iter()
        .flat_map(|c| c.seedlings.iter().map(|s| s.id))
        .max()
        .map_or(0, |m| m.checked_add(1).expect("seedling id space exhausted"))
}

/// Largest tree id in the stand, plus one, or 0 when there are none.
fn next_free_tree_id(stand: &Stand) -> u32 {
    stand.trees.iter().map(|t| t.id).max().map_or(0, |m| m.checked_add(1).expect("tree id space exhausted"))
}

/// Seed arrivals for one year, grouped by species index.
///
/// Germination is everywhere, so each arriving seed is a seedling at its
/// position. Per (cell, species), the expected count is
/// `mast · cell_area · density`. The integer part is taken whole, and the
/// fraction is a Bernoulli draw.
pub fn arrivals(stand: &Stand, p: &RecruitParams, seed: u64) -> Vec<Vec<[f64; 2]>> {
    let mut out: Vec<Vec<[f64; 2]>> = vec![Vec::new(); N_SPECIES];
    let Some(field) = seed_field(stand, p) else {
        return out;
    };
    let year = stand.year;
    let mast = mast_factor(seed, year, p);
    let cell = field.cell_m;
    let rate = mast * cell * cell;
    if !(rate > 0.0) {
        return out;
    }
    let side = stand.site.block_side_m;
    let n = field.n;
    for c in 0..n * n {
        let (ix, iy) = (c % n, c / n);
        for s in 0..N_SPECIES {
            let mu = rate * field.density[c][s];
            if !(mu > 0.0) {
                continue;
            }
            let entity = (c * N_SPECIES + s) as u64;
            let base = mu.floor();
            let extra = u01(seed, Stream::SeedArrival, year, entity, 0) < mu - base;
            let count = base as u64 + extra as u64;
            for k in 0..count {
                let ux = u01(seed, Stream::SeedArrival, year, entity, 1 + 2 * k);
                let uy = u01(seed, Stream::SeedArrival, year, entity, 2 + 2 * k);
                let x = ((ix as f64 + ux) * cell).min(side - 1e-9);
                let y = ((iy as f64 + uy) * cell).min(side - 1e-9);
                out[s].push([x, y]);
            }
        }
    }
    out
}

/// Floor relative light for one pass at (x, y), clamped to `[0, 1]`.
fn rel_light(light: &LightResult, pass: Pass, x: f64, y: f64) -> f64 {
    let inc = *light.incident.get(pass);
    if !(inc > 0.0) {
        return 0.0;
    }
    (light.floor.sample(x, y, pass) / inc).clamp(0.0, 1.0)
}

/// Survival and growth for every seedling. Returns the number of seedlings that died.
///
/// Each seedling's draw is keyed by its stable id, so the fate of one seedling
/// does not depend on which neighbours survived. Survivors grow individually on
/// their own summer relative light. Cohorts with no survivors are removed. Each
/// surviving cohort records its mean floor light for the year, capped at
/// [`HISTORY_YEARS`]. This is O(seedlings) with one floor sample per seedling per pass.
pub fn survive_and_grow(stand: &mut Stand, light: &LightResult, p: &RecruitParams, seed: u64) -> u64 {
    let year = stand.year;
    let mut died = 0u64;
    for cohort in stand.cohorts.iter_mut() {
        let before = cohort.seedlings.len();
        let mut kept: Vec<Seedling> = Vec::with_capacity(before);
        let (mut sum_sp, mut sum_su) = (0.0f64, 0.0f64);
        for sd in cohort.seedlings.drain(..) {
            let (x, y) = (sd.pos_m[0], sd.pos_m[1]);
            let rs = rel_light(light, Pass::Spring, x, y);
            let ru = rel_light(light, Pass::Summer, x, y);
            let prob = p.spring_survival.at(rs) * p.summer_survival.at(ru);
            if u01(seed, Stream::SeedlingSurvival, year, survival_entity(sd.id), 0) < prob {
                let growth = p.height_growth_max_m_per_yr * ru / (ru + p.height_growth_half_rel_light);
                kept.push(Seedling { height_m: sd.height_m + growth, ..sd });
                sum_sp += light.floor.sample(x, y, Pass::Spring);
                sum_su += light.floor.sample(x, y, Pass::Summer);
            }
        }
        died += (before - kept.len()) as u64;
        let n = kept.len();
        cohort.seedlings = kept;
        if n == 0 {
            continue;
        }
        let nf = n as f64;
        cohort.light_history.push([sum_sp / nf, sum_su / nf]);
        if cohort.light_history.len() > p.history_years {
            let drop = cohort.light_history.len() - p.history_years;
            cohort.light_history.drain(0..drop);
        }
    }
    stand.cohorts.retain(|c| !c.seedlings.is_empty());
    died
}

/// Light per unit leaf area reaching a crown at one position, for one pass, FSE per m² of leaf.
///
/// The crown intercepts `floor × A_proj × (1 − e^(−k·LAI))`, with LAI = leaf
/// area ÷ A_proj (Beer–Lambert over the projected footprint). Dividing by leaf
/// area gives `floor × (1 − e^(−k·LAI)) / LAI`. The factor is clamped to 1, so
/// the result never exceeds the floor light at the position. Total absorbed
/// light is therefore at most `floor × A_proj`, not `floor × leaf area`.
pub fn handover_light_per_leaf_area(floor: f64, k: f64, lai: f64) -> f64 {
    if !(floor > 0.0 && lai > 0.0 && k >= 0.0) {
        return 0.0;
    }
    let shape = -(-k * lai).exp_m1() / lai;
    floor * shape.min(1.0)
}

/// Build a tree from a seedling at the handover height.
///
/// The tree stands on the seedling's position. Its lagged light is the light
/// its crown intercepts at that position (see
/// [`handover_light_per_leaf_area`]), split across cells by leaf area.
fn seedling_to_tree(id: u32, species: Species, pos: [f64; 2], height: f64, year: i32, light: &LightResult, p: &RecruitParams) -> Tree {
    let (x, y) = (pos[0], pos[1]);
    let (n_shell, n_slice) = species.crown_shape_with(p.crown_shell, p.crown_slice);
    let cells = CrownCells::new(n_shell, n_slice);
    let n = cells.n_cells();
    let stem = p.stem_g_per_height_m * height;
    let crown_radius = p.crown_radius_per_height * height;
    let mut tree = Tree {
        id,
        species,
        x_m: x,
        y_m: y,
        crown_offset_m: [0.0, 0.0],
        height_m: height,
        crown_base_m: p.crown_base_per_height * height,
        dbh_cm: height * 100.0 / p.hd_ratio,
        crown_radius_m: crown_radius,
        cells,
        stem_dry_g: stem,
        sapwood_dry_g: stem,
        reserve_g_c: 0.0,
        born_year: year,
        lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
        npp_history_g_c: Vec::new(),
    };
    // Foliage is leaf-area density times the cell volumes of the crown geometry that the
    // tree will carry in later years, so its density does not jump at handover.
    let vols: Vec<f64> = match geom::crown_geometry(&tree) {
        Some(c) => c.cell_volumes(tree.cells.n_shell as usize, tree.cells.n_slice as usize),
        None => vec![0.0; n],
    };
    for (a, v) in tree.cells.leaf_area_m2.iter_mut().zip(&vols) {
        *a = p.leaf_area_density_m2_m3 * v;
    }
    let k = p.extinction_per_m;
    let la_total = tree.cells.leaf_area_total_m2();
    let proj = PI * crown_radius * crown_radius;
    let lai = if proj > 0.0 { la_total / proj } else { 0.0 };
    let per_leaf = |pass: Pass| handover_light_per_leaf_area(light.floor.sample(x, y, pass), k, lai);
    let (sp, su, sk) = (per_leaf(Pass::Spring), per_leaf(Pass::Summer), per_leaf(Pass::Sky));
    let lagged = |per: f64| -> Vec<f64> { tree.cells.leaf_area_m2.iter().map(|&a| per * a).collect() };
    tree.lagged_light = PerPass { spring: lagged(sp), summer: lagged(su), sky: lagged(sk) };
    for c in 0..n {
        tree.cells.k_per_m[c] = k;
    }
    tree
}

/// Convert every seedling at or above the handover height into a tree. Returns the number of trees created.
///
/// Each seedling hands over on its own height. It takes the next tree id from
/// [`Stand::next_tree_id`], which then advances, so ids are never reused. A
/// cohort left with no seedlings is removed.
pub fn handover(stand: &mut Stand, light: &LightResult, p: &RecruitParams) -> u64 {
    let year = stand.year;
    let mut next_id = stand.next_tree_id.max(next_free_tree_id(stand));
    let mut created = 0u64;
    let mut cohorts = std::mem::take(&mut stand.cohorts);
    for c in cohorts.iter_mut() {
        let (ripe, rest): (Vec<Seedling>, Vec<Seedling>) =
            c.seedlings.drain(..).partition(|s| s.height_m >= p.handover_height_m);
        c.seedlings = rest;
        for sd in ripe {
            let tree = seedling_to_tree(next_id, c.species, sd.pos_m, sd.height_m, year, light, p);
            stand.trees.push(tree);
            next_id = next_id.checked_add(1).expect("tree id space exhausted");
            created += 1;
        }
    }
    cohorts.retain(|c| !c.seedlings.is_empty());
    stand.cohorts = cohorts;
    stand.next_tree_id = next_id;
    created
}

/// Counts from one recruitment year.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecruitReport {
    /// Seedlings that arrived and germinated this year.
    pub seeds_arrived: u64,
    /// Seedlings that died on this year's light.
    pub seedlings_died: u64,
    /// Trees created by handover.
    pub trees_created: u64,
}

/// One recruitment year: arrival, survival and growth, then handover.
///
/// `light` must be this year's light result for `stand`. The function uses
/// only its floor and incident fields. Arrivals take the next free cohort id.
/// Returns an error if the parameters are invalid.
pub fn step(stand: &mut Stand, light: &LightResult, p: &RecruitParams, seed: u64) -> Result<RecruitReport, String> {
    p.validate()?;
    let mut report = RecruitReport::default();
    let year = stand.year;
    let mut next_cohort = stand.cohorts.iter().map(|c| c.id).max().map_or(0, |m| m + 1);
    let mut next_seedling = stand.next_seedling_id.max(next_free_seedling_id(stand));
    for (s, positions) in arrivals(stand, p, seed).into_iter().enumerate() {
        if positions.is_empty() {
            continue;
        }
        report.seeds_arrived += positions.len() as u64;
        let seedlings: Vec<Seedling> = positions
            .into_iter()
            .map(|pos_m| {
                let id = next_seedling;
                next_seedling = next_seedling.checked_add(1).expect("seedling id space exhausted");
                Seedling { id, pos_m, height_m: p.seedling_height_m }
            })
            .collect();
        stand.cohorts.push(Cohort {
            id: next_cohort,
            species: Species::ALL[s],
            born_year: year,
            seedlings,
            light_history: Vec::new(),
        });
        next_cohort += 1;
    }
    stand.next_seedling_id = next_seedling;
    report.seedlings_died = survive_and_grow(stand, light, p, seed);
    report.trees_created = handover(stand, light, p);
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::light::{Direction, LightConfig, LightModel, OpenSky};
    use crate::state::{Site, Stand};

    fn seed_tree(id: u32, x: f64, y: f64, dbh_cm: f64, species: Species) -> Tree {
        let mut cells = CrownCells::for_species(species);
        for c in 0..cells.n_cells() {
            cells.leaf_area_m2[c] = 2.0;
            cells.k_per_m[c] = 0.5;
        }
        let n = cells.n_cells();
        Tree {
            id,
            species,
            x_m: x,
            y_m: y,
            crown_offset_m: [0.0, 0.0],
            height_m: 15.0,
            crown_base_m: 5.0,
            dbh_cm,
            crown_radius_m: 3.0,
            cells,
            stem_dry_g: 50_000.0,
            sapwood_dry_g: 10_000.0,
            reserve_g_c: 100.0,
            born_year: 1950,
            lagged_light: PerPass { spring: vec![1.0; n], summer: vec![1.0; n], sky: vec![1.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    fn open_light(stand: &Stand) -> LightResult {
        let dirs = [
            Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Spring },
            Direction { dir: [0.0, 0.0, 1.0], weight: 1.0, pass: Pass::Summer },
        ];
        OpenSky.compute(stand, &dirs, &LightConfig::with_defaults(1.0, true))
    }

    /// Set every floor cell of every pass from `f(x, y, pass)`.
    fn paint(light: &mut LightResult, f: impl Fn(f64, f64, Pass) -> f64) {
        let n = light.floor.n;
        let cell = light.floor.cell_m;
        for pass in Pass::ALL {
            for iy in 0..n {
                for ix in 0..n {
                    let v = f((ix as f64 + 0.5) * cell, (iy as f64 + 0.5) * cell, pass);
                    let idx = iy * n + ix;
                    match pass {
                        Pass::Spring => light.floor.values.spring[idx] = v,
                        Pass::Summer => light.floor.values.summer[idx] = v,
                        Pass::Sky => light.floor.values.sky[idx] = v,
                    }
                }
            }
        }
    }

    /// Seedlings at `pts`, with ids `first_id, first_id + 1, …`.
    fn seedlings_at(first_id: u32, pts: &[[f64; 2]], height: f64) -> Vec<Seedling> {
        pts.iter()
            .enumerate()
            .map(|(k, &pos_m)| Seedling { id: first_id + k as u32, pos_m, height_m: height })
            .collect()
    }

    /// A cohort of seedlings at `pts`. Ids are `id · 1_000_000 + k`, unique across cohorts.
    fn cohort(id: u32, species: Species, pts: Vec<[f64; 2]>, height: f64) -> Cohort {
        Cohort {
            id,
            species,
            born_year: 2000,
            seedlings: seedlings_at(id * 1_000_000, &pts, height),
            light_history: Vec::new(),
        }
    }

    fn total_arrivals(arr: &[Vec<[f64; 2]>]) -> usize {
        arr.iter().map(|v| v.len()).sum()
    }

    /// Option A parameters: the torus kernel carries the whole seed input.
    fn torus_params() -> RecruitParams {
        RecruitParams { boundary: BoundaryRule::Torus, ..RecruitParams::default() }
    }

    #[test]
    fn survival_curve_is_bounded_and_monotone() {
        let c = SurvivalCurve { s_max: 0.8, half_rel_light: 0.1 };
        assert_eq!(c.at(0.0), 0.0);
        assert!((c.at(1.0) - 0.8 / 1.1).abs() < 1e-12);
        let mut prev = -1.0;
        for i in 0..=100 {
            let v = c.at(i as f64 / 100.0);
            assert!((0.0..=0.8).contains(&v));
            assert!(v >= prev);
            prev = v;
        }
        assert_eq!(c.at(f64::NAN), 0.0);
    }

    #[test]
    fn mast_factor_takes_two_values_with_mean_one() {
        let p = RecruitParams::default();
        let off = (1.0 - p.mast_probability * p.mast_multiplier) / (1.0 - p.mast_probability);
        let n = 20_000;
        let mut sum = 0.0;
        let mut mast_years = 0;
        for y in 0..n {
            let f = mast_factor(42, y, &p);
            assert!(f == p.mast_multiplier || (f - off).abs() < 1e-12);
            if f == p.mast_multiplier {
                mast_years += 1;
            }
            sum += f;
        }
        assert!((sum / n as f64 - 1.0).abs() < 0.02, "mean {}", sum / n as f64);
        let frac = mast_years as f64 / n as f64;
        assert!((frac - p.mast_probability).abs() < 0.01);
    }

    #[test]
    fn no_seed_means_no_recruits() {
        let p = RecruitParams::default();
        // Seed trees present, but outside rain and local fecundity are both zero.
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(1, 32.0, 32.0, 40.0, Species::SugarMaple));
        stand.seed_input_per_m2_yr = 0.0;
        let light = open_light(&stand);
        let no_local = RecruitParams { local_fecundity_per_m2_ba: 0.0, ..p };
        let r = step(&mut stand, &light, &no_local, 7).unwrap();
        assert_eq!(r.seeds_arrived, 0);
        assert!(stand.cohorts.is_empty());

        // Option A, input positive, but no seed source in the block: empty pasture gets nothing.
        let mut pasture = Stand::empty(Site::default_ne(), 2000);
        pasture.seed_input_per_m2_yr = 2.0;
        let light = open_light(&pasture);
        let r = step(&mut pasture, &light, &torus_params(), 7).unwrap();
        assert_eq!(r.seeds_arrived, 0);
        assert!(pasture.cohorts.is_empty());

        // Option A, trees below the seed-source DBH threshold do not seed.
        let mut small = Stand::empty(Site::default_ne(), 2000);
        small.trees.push(seed_tree(1, 10.0, 10.0, p.seed_source_min_dbh_cm - 1.0, Species::RedMaple));
        small.seed_input_per_m2_yr = 2.0;
        let light = open_light(&small);
        assert_eq!(step(&mut small, &light, &torus_params(), 7).unwrap().seeds_arrived, 0);
    }

    #[test]
    fn pasture_start_receives_outside_seed_rain() {
        // Option B (the default): an empty block still receives the outside rain.
        let mut p = RecruitParams::default();
        assert_eq!(p.boundary, BoundaryRule::UniformPlusLocal);
        p.mast_probability = 0.0; // mast factor exactly 1
        let mut pasture = Stand::empty(Site::default_ne(), 2000);
        pasture.seed_input_per_m2_yr = 0.5;
        let arr = arrivals(&pasture, &p, 11);
        let total = total_arrivals(&arr) as f64;
        let expected = 0.5 * 64.0 * 64.0;
        assert!((total - expected).abs() / expected < 0.05, "total {total} expected {expected}");
        // Equal species mix by default.
        for (s, a) in arr.iter().enumerate() {
            let share = a.len() as f64 / total;
            assert!((share - p.outside_species_mix[s]).abs() < 0.02, "species {s} share {share}");
        }
        // Outside rain is uniform, so the seed field is flat over the block.
        let field = seed_field(&pasture, &p).unwrap();
        for f in &field.density {
            assert!((f[0] - 0.5 * p.outside_species_mix[0]).abs() < 1e-12);
        }
    }

    #[test]
    fn outside_rain_follows_the_species_mix() {
        let mut p = RecruitParams::default();
        p.mast_probability = 0.0;
        p.outside_species_mix = [0.0; N_SPECIES];
        p.outside_species_mix[species_index(Species::EasternHemlock)] = 1.0;
        let mut pasture = Stand::empty(Site::default_ne(), 2000);
        pasture.seed_input_per_m2_yr = 0.3;
        let arr = arrivals(&pasture, &p, 4);
        let hemlock = arr[species_index(Species::EasternHemlock)].len();
        assert_eq!(hemlock, total_arrivals(&arr));
        assert!(hemlock > 0);
    }

    #[test]
    fn local_term_is_zero_for_trees_below_threshold() {
        // Option B: a small tree adds no local seed, so the field equals the outside rain exactly.
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(1, 10.0, 10.0, p.seed_source_min_dbh_cm - 1.0, Species::RedMaple));
        stand.seed_input_per_m2_yr = 0.4;
        let field = seed_field(&stand, &p).unwrap();
        for f in &field.density {
            for s in 0..N_SPECIES {
                assert_eq!(f[s], 0.4 * p.outside_species_mix[s]);
            }
        }
    }

    #[test]
    fn local_kernel_peaks_at_the_seed_tree_and_decays() {
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(1, 32.0, 32.0, 30.0, Species::SugarMaple));
        stand.seed_input_per_m2_yr = 0.0; // local term only
        let field = seed_field(&stand, &p).unwrap();
        let s = species_index(Species::SugarMaple);
        let n = field.n;
        let near = field.density[32 * n + 32][s];
        let mid = field.density[32 * n + 52][s]; // 20 m away
        let far = field.density[32 * n + 62][s]; // 30 m away
        assert!(near > mid && mid > far && far > 0.0, "near {near} mid {mid} far {far}");
        // The kernel integrates to at most 1, so the block total is at most F × basal area.
        let ba = PI * (30.0f64 / 200.0).powi(2);
        let produced = p.local_fecundity_per_m2_ba * ba;
        let c2 = field.cell_m * field.cell_m;
        let captured: f64 = field.density.iter().map(|f| f[s] * c2).sum::<f64>() / produced;
        assert!(captured > 0.45 && captured <= 1.0 + 1e-9, "captured fraction {captured}");
    }

    #[test]
    fn arrivals_match_the_input_rate_and_fall_off_with_distance() {
        let mut p = torus_params();
        p.mast_probability = 0.0; // mast factor is exactly 1
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(1, 32.0, 32.0, 30.0, Species::SugarMaple));
        stand.seed_input_per_m2_yr = 0.5;

        // Mean density over the block equals the input rate (expected total = 0.5 × 4096).
        let arr = arrivals(&stand, &p, 11);
        let total = total_arrivals(&arr);
        let expected = 0.5 * 64.0 * 64.0;
        assert!(((total as f64) - expected).abs() / expected < 0.05, "total {total}");

        // Seedlings cluster near the seed tree (the single seed tree at (32, 32)).
        let field = seed_field(&stand, &p).unwrap();
        let near = field.density[32 * field.n + 32][species_index(Species::SugarMaple)];
        let far = field.density[2 * field.n + 2][species_index(Species::SugarMaple)];
        assert!(near > 5.0 * far, "near {near} far {far}");

        // Every arrival is inside the block.
        for s in &arr {
            for pos in s {
                assert!(pos[0] >= 0.0 && pos[0] < 64.0 && pos[1] >= 0.0 && pos[1] < 64.0);
            }
        }
    }

    #[test]
    fn torus_kernel_wraps_across_the_block_edge() {
        // A seed tree at the corner (0.5, 0.5) reaches the opposite corner through the torus.
        let p = torus_params();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(1, 0.5, 0.5, 30.0, Species::RedOak));
        stand.seed_input_per_m2_yr = 1.0;
        let field = seed_field(&stand, &p).unwrap();
        let s = species_index(Species::RedOak);
        let wrapped = field.density[63 * field.n + 63][s]; // (63.5, 63.5): 1.4 m away through the corner
        let across = field.density[32 * field.n + 32][s]; // about 44 m away
        // Unwrapped, the corner would be about 88 m away (kernel ratio about 0.01); wrapped it is about 1.4 m.
        assert!(wrapped > across * 5.0, "wrapped {wrapped} across {across}");
    }

    #[test]
    fn survival_in_shade_is_zero_and_in_sun_matches_the_curve() {
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        let n = 10_000;
        let pts: Vec<[f64; 2]> = (0..n)
            .map(|k| [((k * 37) % 6400) as f64 / 100.0, ((k * 91) % 6400) as f64 / 100.0])
            .collect();
        stand.cohorts.push(cohort(1, Species::SugarMaple, pts.clone(), 0.1));

        // Deep shade: relative light 0 on both passes, so every seedling dies.
        let mut shade = open_light(&stand);
        paint(&mut shade, |_, _, _| 0.0);
        let mut dark = stand.clone();
        let died = survive_and_grow(&mut dark, &shade, &p, 5);
        assert_eq!(died, n as u64);
        assert!(dark.cohorts.is_empty());

        // Full sun: survival fraction equals the product of the curves at r = 1.
        let sun = open_light(&stand);
        let mut lit = stand.clone();
        let died = survive_and_grow(&mut lit, &sun, &p, 5);
        let survived = (n as u64 - died) as f64;
        let expected = p.spring_survival.at(1.0) * p.summer_survival.at(1.0);
        let frac = survived / n as f64;
        assert!((frac - expected).abs() < 0.02, "frac {frac} expected {expected}");
    }

    #[test]
    fn survival_under_closed_canopy_light_follows_the_curve_at_that_light() {
        // Closed-canopy floor light, about 2 % of incident on both passes. The survivors
        // must match the product of the curves at r = 0.02, which shows the mechanism
        // is light-driven. The constants themselves are placeholders (see module docs).
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        let n = 10_000;
        let pts: Vec<[f64; 2]> = (0..n)
            .map(|k| [((k * 37) % 6400) as f64 / 100.0, ((k * 91) % 6400) as f64 / 100.0])
            .collect();
        stand.cohorts.push(cohort(1, Species::SugarMaple, pts, 0.1));

        let mut dim = open_light(&stand);
        let inc_sp = *dim.incident.get(Pass::Spring);
        let inc_su = *dim.incident.get(Pass::Summer);
        paint(&mut dim, |_, _, pass| match pass {
            Pass::Spring => 0.02 * inc_sp,
            _ => 0.02 * inc_su,
        });
        let mut closed = stand.clone();
        let died = survive_and_grow(&mut closed, &dim, &p, 5);
        let survived = (n as u64 - died) as f64;
        let expected = p.spring_survival.at(0.02) * p.summer_survival.at(0.02);
        let frac = survived / n as f64;
        assert!((frac - expected).abs() < 0.02, "frac {frac} expected {expected}");

        // Survival under closed light is below survival in full sun.
        let sun_expected = p.spring_survival.at(1.0) * p.summer_survival.at(1.0);
        assert!(expected < sun_expected);
    }

    #[test]
    fn survival_is_keyed_by_seedling_identity_not_cohort_position() {
        // Removing neighbours must not change any surviving seedling's fate.
        let p = RecruitParams::default();
        let base = Stand::empty(Site::default_ne(), 2000);
        let mut light = open_light(&base);
        paint(&mut light, |x, y, _| 0.5 + 0.5 * ((x * 0.4).sin() * (y * 0.3).cos()));
        let pts: Vec<[f64; 2]> = (0..400)
            .map(|k| [(k % 20) as f64 * 3.1 + 0.7, (k / 20) as f64 * 3.1 + 0.7])
            .collect();

        let all = seedlings_at(0, &pts, 0.1);
        let mut full = base.clone();
        full.cohorts.push(Cohort { id: 1, species: Species::SugarMaple, born_year: 2000, seedlings: all.clone(), light_history: Vec::new() });
        survive_and_grow(&mut full, &light, &p, 77);
        let survivors_full: Vec<u32> = full.cohorts.first().map_or(Vec::new(), |c| c.seedlings.iter().map(|s| s.id).collect());

        // Same seedlings (same ids), first half removed: the second half's fates must match.
        let mut thinned = base.clone();
        thinned.cohorts.push(Cohort { id: 1, species: Species::SugarMaple, born_year: 2000, seedlings: all[200..].to_vec(), light_history: Vec::new() });
        survive_and_grow(&mut thinned, &light, &p, 77);
        let survivors_thin: Vec<u32> = thinned.cohorts.first().map_or(Vec::new(), |c| c.seedlings.iter().map(|s| s.id).collect());

        let expected: Vec<u32> = (200..400).filter(|id| survivors_full.contains(id)).collect();
        assert_eq!(survivors_thin, expected);
        assert!(!expected.is_empty());
    }

    #[test]
    fn survival_entity_is_keyed_by_id_and_cannot_collide_with_arrivals() {
        assert_eq!(survival_entity(5) >> 63, 1);
        assert_ne!(survival_entity(5), survival_entity(6));
        // Arrival entities are c · N_SPECIES + s, far below 2⁶³ for any realistic count.
        assert!(survival_entity(0) > (1u64 << 62));
    }

    #[test]
    fn survival_draw_for_one_seedling_is_unchanged_by_its_neighbours() {
        // The raw draw depends only on (seed, year, id), never on the cohort around it.
        let a = u01(77, Stream::SeedlingSurvival, 2000, survival_entity(42), 0);
        let b = u01(77, Stream::SeedlingSurvival, 2000, survival_entity(42), 0);
        assert_eq!(a, b);
        assert_ne!(a, u01(77, Stream::SeedlingSurvival, 2000, survival_entity(43), 0));
    }

    #[test]
    fn handover_is_per_seedling_and_takes_next_tree_ids() {
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.next_tree_id = 10;
        let mut c = cohort(1, Species::SugarMaple, vec![[5.0, 5.0], [6.0, 5.0], [7.0, 5.0]], 0.5);
        c.seedlings[0].height_m = HANDOVER_HEIGHT_M;
        c.seedlings[1].height_m = 0.5;
        c.seedlings[2].height_m = HANDOVER_HEIGHT_M + 0.2;
        stand.cohorts.push(c);
        let light = open_light(&stand);

        assert_eq!(handover(&mut stand, &light, &p), 2);
        let ids: Vec<u32> = stand.trees.iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![10, 11]);
        assert_eq!(stand.next_tree_id, 12);
        // The short seedling stays in its cohort, unchanged.
        assert_eq!(stand.cohorts.len(), 1);
        assert_eq!(stand.cohorts[0].count(), 1);
        assert_eq!(stand.cohorts[0].seedlings[0].pos_m, [6.0, 5.0]);
        assert_eq!(stand.cohorts[0].seedlings[0].height_m, 0.5);
        stand.validate().expect("stand validates after handover");

        // A later handover never reuses an id, even after the trees are removed.
        stand.trees.clear();
        stand.cohorts[0].seedlings[0].height_m = HANDOVER_HEIGHT_M;
        assert_eq!(handover(&mut stand, &light, &p), 1);
        assert_eq!(stand.trees[0].id, 12);
        assert_eq!(stand.next_tree_id, 13);
        assert!(stand.cohorts.is_empty());
    }

    #[test]
    fn handover_counter_skips_ids_already_in_use() {
        // A stand whose counter lags its trees must still hand out a fresh id.
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(seed_tree(7, 30.0, 30.0, 30.0, Species::RedOak));
        stand.next_tree_id = 3;
        stand.cohorts.push(cohort(1, Species::SugarMaple, vec![[20.0, 20.0]], HANDOVER_HEIGHT_M));
        let light = open_light(&stand);
        handover(&mut stand, &light, &p);
        assert_eq!(stand.trees[1].id, 8);
        assert_eq!(stand.next_tree_id, 9);
        stand.validate().expect("no duplicate tree ids");
    }

    #[test]
    fn arrivals_get_unique_monotone_seedling_ids_and_birth_year() {
        let p = RecruitParams { mast_probability: 0.0, ..RecruitParams::default() };
        let mut stand = Stand::empty(Site::default_ne(), 2010);
        stand.seed_input_per_m2_yr = 0.2;
        let light = open_light(&stand);
        let r = step(&mut stand, &light, &p, 5).unwrap();
        assert!(r.seeds_arrived > 0);
        // Ids start at 0 and are never reused, so the counter equals the number handed out.
        assert_eq!(stand.next_seedling_id as u64, r.seeds_arrived);
        let mut ids: Vec<u32> = stand.cohorts.iter().flat_map(|c| c.seedlings.iter().map(|s| s.id)).collect();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len() as u64, r.seeds_arrived - r.seedlings_died);
        assert!(stand.cohorts.iter().all(|c| c.born_year == 2010));
        stand.validate().expect("arrivals validate");

        // A later year continues the counter: no new seedling reuses an old id.
        let before = stand.next_seedling_id;
        stand.year = 2011;
        let light = open_light(&stand);
        let r2 = step(&mut stand, &light, &p, 5).unwrap();
        assert_eq!(stand.next_seedling_id as u64, before as u64 + r2.seeds_arrived);
        stand.validate().expect("second-year arrivals validate");
    }

    #[test]
    fn handover_height_is_fixed_at_breast_height() {
        let mut p = RecruitParams::default();
        p.handover_height_m = 1.0;
        assert!(p.validate().is_err());
        assert!(RecruitParams::default().validate().is_ok());
    }

    #[test]
    fn light_per_leaf_area_is_bounded_by_floor_and_crown_footprint() {
        // Low LAI: close to the floor times the extinction coefficient.
        let v = handover_light_per_leaf_area(1.0, 0.5, 0.01);
        assert!((v - 0.5).abs() < 0.01, "low-LAI value {v}");
        // High LAI: per-leaf light falls as 1/LAI, and total absorbed stays within the footprint.
        let lai = 50.0;
        let per_leaf = handover_light_per_leaf_area(2.0, 0.5, lai);
        assert!(per_leaf <= 2.0 && per_leaf > 0.0);
        assert!(per_leaf * lai <= 2.0 + 1e-12, "absorbed {} exceeds footprint light", per_leaf * lai);
        // Steep extinction cannot push per-leaf light above the floor.
        assert!(handover_light_per_leaf_area(1.0, 5.0, 0.01) <= 1.0 + 1e-12);
        // No floor light or no leaves gives zero.
        assert_eq!(handover_light_per_leaf_area(0.0, 0.5, 2.0), 0.0);
        assert_eq!(handover_light_per_leaf_area(1.0, 0.5, 0.0), 0.0);
    }

    #[test]
    fn handover_light_follows_the_crown_interception() {
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        let pts = vec![[10.3, 20.7], [41.9, 3.2], [63.5, 63.5]];
        stand.cohorts.push(cohort(4, Species::EasternHemlock, pts.clone(), p.handover_height_m));
        let mut light = open_light(&stand);
        // A patterned, non-uniform field, so a misplaced sample would show.
        paint(&mut light, |x, y, pass| {
            let base = match pass {
                Pass::Spring => 0.3,
                Pass::Summer => 0.5,
                Pass::Sky => 0.2,
            };
            base + 0.4 * ((x * 0.37 + y * 0.11).sin() * 0.5 + 0.5)
        });

        let created = handover(&mut stand, &light, &p);
        assert_eq!(created, 3);
        assert!(stand.cohorts.is_empty());
        stand.validate().expect("stand with handed-over trees validates");

        for (tree, pos) in stand.trees.iter().zip(&pts) {
            assert_eq!((tree.x_m, tree.y_m), (pos[0], pos[1]));
            assert!((tree.height_m - p.handover_height_m).abs() < 1e-12);
            let la = tree.cells.leaf_area_total_m2();
            let proj = PI * tree.crown_radius_m * tree.crown_radius_m;
            let lai = la / proj;
            for pass in Pass::ALL {
                let floor = light.floor.sample(pos[0], pos[1], pass);
                let expected = handover_light_per_leaf_area(floor, p.extinction_per_m, lai);
                let lagged = tree.lagged_light.get(pass);
                let absorbed: f64 = lagged.iter().sum();
                for c in 0..tree.cells.n_cells() {
                    let per_leaf = lagged[c] / tree.cells.leaf_area_m2[c];
                    assert!((per_leaf - expected).abs() < 1e-12, "pass {pass:?} cell {c}: {per_leaf} vs {expected}");
                    assert!(per_leaf <= floor + 1e-12);
                }
                assert!(absorbed <= floor * proj + 1e-12, "absorbed {absorbed} exceeds footprint light");
            }
        }
    }

    #[test]
    fn high_lai_crown_cannot_absorb_more_than_its_footprint() {
        // Old units gave floor × leaf area. With LAI far above 1 that overstates the light.
        let mut p = RecruitParams::default();
        p.leaf_area_density_m2_m3 = 200.0; // leaf area about 48 m² on a 0.53 m² footprint
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.cohorts.push(cohort(1, Species::SugarMaple, vec![[20.0, 20.0]], p.handover_height_m));
        let mut light = open_light(&stand);
        paint(&mut light, |_, _, _| 1.0);
        handover(&mut stand, &light, &p);
        let tree = &stand.trees[0];
        let absorbed: f64 = tree.lagged_light.summer.iter().sum();
        let proj = PI * tree.crown_radius_m * tree.crown_radius_m;
        let la = tree.cells.leaf_area_total_m2();
        assert!(absorbed <= proj + 1e-12, "absorbed {absorbed} footprint {proj}");
        assert!(absorbed < 0.1 * la, "absorbed {absorbed} would be about {la} under floor × leaf area");
    }

    #[test]
    fn seedling_below_threshold_is_not_handed_over() {
        let p = RecruitParams::default();
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.cohorts.push(cohort(1, Species::YellowBirch, vec![[5.0, 5.0]], p.handover_height_m - 0.01));
        let light = open_light(&stand);
        assert_eq!(handover(&mut stand, &light, &p), 0);
        assert_eq!(stand.cohorts.len(), 1);
        assert!(stand.trees.is_empty());
    }

    #[test]
    fn multi_year_run_validates_and_is_deterministic() {
        let p = RecruitParams::default();
        let build = || {
            let mut stand = Stand::empty(Site::default_ne(), 2000);
            stand.trees.push(seed_tree(1, 20.0, 20.0, 35.0, Species::SugarMaple));
            stand.trees.push(seed_tree(2, 50.0, 40.0, 25.0, Species::AmericanBeech));
            stand.seed_input_per_m2_yr = 0.3;
            stand
        };
        let run = || {
            let mut stand = build();
            let mut reports = Vec::new();
            for y in 0..15 {
                stand.year = 2000 + y;
                let light = open_light(&stand);
                reports.push(step(&mut stand, &light, &p, 2026).unwrap());
                stand.validate().expect("stand validates each year");
            }
            (stand, reports)
        };
        let (a, ra) = run();
        let (b, rb) = run();
        assert_eq!(a, b);
        assert_eq!(ra, rb);
        assert!(ra.iter().map(|r| r.seeds_arrived).sum::<u64>() > 0);
    }

    #[test]
    fn invalid_params_are_rejected() {
        let mut p = RecruitParams::default();
        p.spring_survival.half_rel_light = 0.0;
        assert!(p.validate().is_err());
        let mut p = RecruitParams::default();
        p.mast_probability = 0.5;
        p.mast_multiplier = 3.0; // 0.5 · 3 > 1 would make non-mast years negative
        assert!(p.validate().is_err());
        let mut p = RecruitParams::default();
        p.local_fecundity_per_m2_ba = -1.0;
        assert!(p.validate().is_err());
        let mut p = RecruitParams::default();
        p.outside_species_mix[0] = 0.5; // mix now sums to 1.375
        assert!(p.validate().is_err());
    }

    /// Benchmark: 20,000 seedlings in cohorts. Time one survival and growth pass at 5,000 and 20,000
    /// seedlings. Linear work gives a ratio near 4. Quadratic work gives about 16.
    #[test]
    fn benchmark_20k_seedlings_is_not_quadratic() {
        use std::time::Instant;
        let p = RecruitParams::default();
        let make = |total: usize| {
            let mut stand = Stand::empty(Site::default_ne(), 2000);
            let per = total / N_SPECIES;
            for s in 0..N_SPECIES {
                let pts: Vec<[f64; 2]> = (0..per)
                    .map(|k| {
                        let h = (k as u64).wrapping_mul(2654435761).wrapping_add(s as u64 * 97);
                        [(h % 6400) as f64 / 100.0, ((h / 6400) % 6400) as f64 / 100.0]
                    })
                    .collect();
                stand.cohorts.push(cohort(s as u32, Species::ALL[s], pts, 0.1));
            }
            stand
        };
        let time_pass = |total: usize| {
            let base = make(total);
            let light = open_light(&base);
            let mut best = f64::MAX;
            for _ in 0..5 {
                let mut s = base.clone();
                let t0 = Instant::now();
                let _ = survive_and_grow(&mut s, &light, &p, 9);
                best = best.min(t0.elapsed().as_secs_f64());
            }
            best
        };
        let t_small = time_pass(5_000);
        let t_big = time_pass(20_000);
        eprintln!(
            "recruit benchmark: survive_and_grow 5k = {:.3} ms, 20k = {:.3} ms, ratio {:.2}",
            t_small * 1e3,
            t_big * 1e3,
            t_big / t_small.max(1e-9)
        );
        assert!(t_big / t_small.max(1e-9) < 12.0, "scaling looks super-linear");

        // Full year with seed arrivals from 10 seed trees, on the same light model.
        let mut stand = make(20_000);
        for i in 0..10 {
            stand.trees.push(seed_tree(i, 6.0 * i as f64 + 1.0, 30.0, 30.0, Species::SugarMaple));
        }
        stand.seed_input_per_m2_yr = 0.5;
        let light = open_light(&stand);
        let t0 = Instant::now();
        let r = step(&mut stand, &light, &p, 3).unwrap();
        eprintln!("recruit benchmark: full step with 20k seedlings = {:.3} ms ({r:?})", t0.elapsed().as_secs_f64() * 1e3);
        stand.validate().expect("benchmark stand validates");
    }
}

/// A whole-number registry value in `1..=255`, or the default when the name is not in the
/// registry. Used for the crown cell counts, which are stored as `u8`.
fn whole_or(p: &crate::params::Params, name: &str, default: u8) -> Result<u8, String> {
    let v = p.value_or(name, default as f64)?;
    if v.fract() != 0.0 || !(1.0..=255.0).contains(&v) {
        return Err(format!("{name} must be a whole number from 1 to 255, got {v}"));
    }
    Ok(v as u8)
}

impl RecruitParams {
    /// Recruitment and seedling parameters from the registry. Names that are not
    /// in the registry take the `Default` value. The boundary rule, the species
    /// mix and the handover height are structural and stay in code.
    pub fn from_params(p: &crate::params::Params) -> Result<RecruitParams, String> {
        let d = RecruitParams::default();
        let h = p.value_or("history_years", d.history_years as f64)?;
        if h.fract() != 0.0 || h < 1.0 || h > crate::state::MAX_HISTORY_YEARS as f64 {
            return Err(format!("history_years must be a whole number from 1 to {}", crate::state::MAX_HISTORY_YEARS));
        }
        // Outside seed-rain shares, one row per species, normalised to sum to 1. The
        // defaults (1/8 each) are already normalised.
        let mut outside_species_mix = d.outside_species_mix;
        for (i, sp) in Species::ALL.iter().enumerate() {
            outside_species_mix[i] = p.value_or(&format!("outside_mix_{}_frac", sp.code()), outside_species_mix[i])?;
        }
        let mix_total: f64 = outside_species_mix.iter().sum();
        if !(mix_total.is_finite() && mix_total > 0.0) {
            return Err("outside_mix shares must sum to a positive number".into());
        }
        for m in outside_species_mix.iter_mut() {
            *m /= mix_total;
        }
        Ok(RecruitParams {
            history_years: h as usize,
            crown_shell: whole_or(p, "crown_cells_shell", d.crown_shell)?,
            crown_slice: whole_or(p, "crown_cells_slice", d.crown_slice)?,
            dispersal_scale_m: p.value_or("dispersal_scale_m", d.dispersal_scale_m)?,
            seed_source_min_dbh_cm: p.value_or("seed_source_min_dbh_cm", d.seed_source_min_dbh_cm)?,
            local_fecundity_per_m2_ba: p.value_or("local_fecundity_per_m2_ba", d.local_fecundity_per_m2_ba)?,
            mast_probability: p.value_or("mast_probability", d.mast_probability)?,
            mast_multiplier: p.value_or("mast_multiplier", d.mast_multiplier)?,
            grid_cell_target_m: p.value_or("grid_cell_target_m", d.grid_cell_target_m)?,
            spring_survival: SurvivalCurve {
                s_max: p.value_or("spring_s_max", d.spring_survival.s_max)?,
                half_rel_light: p.value_or("spring_half_rel_light", d.spring_survival.half_rel_light)?,
            },
            summer_survival: SurvivalCurve {
                s_max: p.value_or("summer_s_max", d.summer_survival.s_max)?,
                half_rel_light: p.value_or("summer_half_rel_light", d.summer_survival.half_rel_light)?,
            },
            seedling_height_m: p.value_or("seedling_height_m", d.seedling_height_m)?,
            height_growth_max_m_per_yr: p.value_or("height_growth_max_m_per_yr", d.height_growth_max_m_per_yr)?,
            height_growth_half_rel_light: p.value_or("height_growth_half_rel_light", d.height_growth_half_rel_light)?,
            hd_ratio: p.value_or("hd_ratio", d.hd_ratio)?,
            leaf_area_density_m2_m3: p.value_or("leaf_area_density_m2_m3", d.leaf_area_density_m2_m3)?,
            stem_g_per_height_m: p.value_or("stem_g_per_height_m", d.stem_g_per_height_m)?,
            extinction_per_m: p.value_or("extinction_per_m", d.extinction_per_m)?,
            crown_radius_per_height: p.value_or("crown_radius_per_height", d.crown_radius_per_height)?,
            crown_base_per_height: p.value_or("crown_base_per_height", d.crown_base_per_height)?,
            outside_species_mix,
            ..d
        })
    }
}
