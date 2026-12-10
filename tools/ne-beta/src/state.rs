//! State structs and units (T02). See CONTRACTS.md for the full table.
//!
//! Units: metres (m) for lengths, cm for DBH, g dry mass, g C for carbon,
//! m² for leaf area, m⁻¹ for extinction, years for ages and years as `i32`
//! simulation calendar years. Light is in mol PAR. Irradiance, direction weights,
//! floor values and the per-year light histories are mol PAR per m² of ground over
//! the pass period. Absorbed light per tree cell is absolute mol PAR per pass (not
//! per m² of ground). Each light field's doc comment gives its unit.

use crate::light::PerPass;
use crate::species::Species;

/// Default crown shell count for deciduous species (SPEC §12 item 2).
pub const DEFAULT_N_SHELL: u8 = 3;
/// Default crown slice count (SPEC §12 item 2).
pub const DEFAULT_N_SLICE: u8 = 4;
/// Years of NPP history kept per tree (placeholder; Opus must-change 3).
pub const HISTORY_YEARS: usize = 5;
/// Largest history length the registry may set (`history_years`).
pub const MAX_HISTORY_YEARS: usize = 12;

/// Cell grid of one crown: `n_shell` equal-volume shells × `n_slice` height slices.
///
/// Cells are stored shell-major: index = `shell * n_slice + slice`.
#[derive(Clone, Debug, PartialEq)]
pub struct CrownCells {
    /// Number of shells (equal-volume), ≥ 1.
    pub n_shell: u8,
    /// Number of height slices, ≥ 1.
    pub n_slice: u8,
    /// Leaf area per cell, m². Length `n_cells()`.
    pub leaf_area_m2: Vec<f64>,
    /// Extinction coefficient per cell, m⁻¹ (k = 0.5 · Ω · LAD, SPEC §12 item 1).
    /// Length `n_cells()`.
    pub k_per_m: Vec<f64>,
}

impl CrownCells {
    /// A zero-filled cell grid. Panics if either dimension is zero.
    pub fn new(n_shell: u8, n_slice: u8) -> Self {
        assert!(n_shell >= 1 && n_slice >= 1, "crown cell dimensions must be ≥ 1");
        let n = n_shell as usize * n_slice as usize;
        CrownCells {
            n_shell,
            n_slice,
            leaf_area_m2: vec![0.0; n],
            k_per_m: vec![0.0; n],
        }
    }

    /// A zero-filled grid with the species' default shape.
    pub fn for_species(species: Species) -> Self {
        let (s, l) = species.crown_shape();
        CrownCells::new(s, l)
    }

    /// Total number of cells.
    pub fn n_cells(&self) -> usize {
        self.n_shell as usize * self.n_slice as usize
    }

    /// Flat index of a cell.
    pub fn index(&self, shell: u8, slice: u8) -> usize {
        debug_assert!(shell < self.n_shell && slice < self.n_slice);
        shell as usize * self.n_slice as usize + slice as usize
    }

    /// Total leaf area over all cells, m².
    pub fn leaf_area_total_m2(&self) -> f64 {
        self.leaf_area_m2.iter().sum()
    }

    /// Check dimensions, lengths, finiteness and signs.
    pub fn validate(&self) -> Result<(), String> {
        if self.n_shell == 0 || self.n_slice == 0 {
            return Err("crown cell dimensions must be ≥ 1".into());
        }
        let n = self.n_cells();
        if self.leaf_area_m2.len() != n || self.k_per_m.len() != n {
            return Err(format!("crown cell arrays must have length {n}"));
        }
        for (&a, &k) in self.leaf_area_m2.iter().zip(&self.k_per_m) {
            if !a.is_finite() || a < 0.0 {
                return Err("leaf area per cell must be finite and ≥ 0".into());
            }
            if !k.is_finite() || k < 0.0 {
                return Err("extinction per cell must be finite and ≥ 0".into());
            }
        }
        Ok(())
    }
}

/// One living tree. The `id` is stable across years and unique in a stand.
#[derive(Clone, Debug, PartialEq)]
pub struct Tree {
    /// Unique tree id within the stand; stable across years.
    pub id: u32,
    /// Species.
    pub species: Species,
    /// Stem base x coordinate in block coordinates, m, in `[0, block_side_m)`.
    pub x_m: f64,
    /// Stem base y coordinate in block coordinates, m, in `[0, block_side_m)`.
    pub y_m: f64,
    /// Crown-centre offset from the stem base, m, as (east, north).
    /// Moves laterally under SPEC §12 item 4.
    pub crown_offset_m: [f64; 2],
    /// Total height, m.
    pub height_m: f64,
    /// Height of the crown base above ground, m. `0 ≤ crown_base_m ≤ height_m`.
    pub crown_base_m: f64,
    /// Diameter at breast height (1.37 m), cm.
    pub dbh_cm: f64,
    /// Horizontal crown radius, m.
    pub crown_radius_m: f64,
    /// Crown cell grid with leaf area and extinction per cell.
    pub cells: CrownCells,
    /// Total stem dry mass, g.
    pub stem_dry_g: f64,
    /// Living sapwood dry mass, g. A subset of `stem_dry_g`, so ≤ `stem_dry_g`.
    pub sapwood_dry_g: f64,
    /// Stored carbon (reserve), g C.
    pub reserve_g_c: f64,
    /// Simulation year of establishment.
    pub born_year: i32,
    /// Decision light: an exponential moving average of absorbed light per cell,
    /// one vector per pass, each of length `cells.n_cells()`. Units are absolute
    /// mol PAR per pass per cell, not per m² of ground. The EMA weight of the
    /// current year is `LIGHT_EMA_WEIGHT` in `sim.rs`. Drives the carry-over rule
    /// (SPEC §12 item 3). Kept per pass, not summed: carbon runs per substep and
    /// the light response is nonlinear.
    pub lagged_light: PerPass<Vec<f64>>,
    /// Net primary production of the last [`HISTORY_YEARS`] years, g C, oldest first.
    /// Feeds the starvation hazard (SPEC §7).
    pub npp_history_g_c: Vec<f64>,
}

impl Tree {
    /// Total leaf area, m² (sum over cells).
    pub fn leaf_area_m2(&self) -> f64 {
        self.cells.leaf_area_total_m2()
    }

    /// Crown centre in block coordinates, m, as (x, y).
    pub fn crown_centre_m(&self) -> (f64, f64) {
        (self.x_m + self.crown_offset_m[0], self.y_m + self.crown_offset_m[1])
    }

    /// Check every field against its domain.
    pub fn validate(&self) -> Result<(), String> {
        let id = self.id;
        let fin = |v: f64| v.is_finite();
        if !(fin(self.x_m) && fin(self.y_m) && fin(self.crown_offset_m[0]) && fin(self.crown_offset_m[1])) {
            return Err(format!("tree {id}: non-finite position"));
        }
        if !(fin(self.height_m) && self.height_m > 0.0) {
            return Err(format!("tree {id}: height must be finite and > 0"));
        }
        if !(fin(self.crown_base_m) && self.crown_base_m >= 0.0 && self.crown_base_m <= self.height_m) {
            return Err(format!("tree {id}: crown base must lie in [0, height]"));
        }
        if !(fin(self.dbh_cm) && self.dbh_cm > 0.0) {
            return Err(format!("tree {id}: DBH must be finite and > 0"));
        }
        if !(fin(self.crown_radius_m) && self.crown_radius_m >= 0.0) {
            return Err(format!("tree {id}: crown radius must be finite and ≥ 0"));
        }
        if !(fin(self.stem_dry_g) && self.stem_dry_g >= 0.0) {
            return Err(format!("tree {id}: stem mass must be finite and ≥ 0"));
        }
        if !(fin(self.sapwood_dry_g) && self.sapwood_dry_g >= 0.0 && self.sapwood_dry_g <= self.stem_dry_g) {
            return Err(format!("tree {id}: sapwood mass must lie in [0, stem mass]"));
        }
        if !(fin(self.reserve_g_c) && self.reserve_g_c >= 0.0) {
            return Err(format!("tree {id}: reserve must be finite and ≥ 0"));
        }
        if self.npp_history_g_c.len() > MAX_HISTORY_YEARS {
            return Err(format!("tree {id}: npp history longer than {MAX_HISTORY_YEARS} years"));
        }
        if [&self.lagged_light.spring, &self.lagged_light.summer, &self.lagged_light.sky]
            .iter()
            .any(|v| v.len() != self.cells.n_cells())
        {
            return Err(format!("tree {id}: lagged_light length must equal n_cells"));
        }
        if [&self.lagged_light.spring, &self.lagged_light.summer, &self.lagged_light.sky]
            .iter()
            .any(|v| v.iter().any(|x| !x.is_finite() || *x < 0.0))
        {
            return Err(format!("tree {id}: lagged light must be finite and ≥ 0"));
        }
        self.cells.validate().map_err(|e| format!("tree {id}: {e}"))
    }
}

/// Height at which a seedling becomes a tree, m (1.37 m, breast height). Fixed by definition.
pub const HANDOVER_HEIGHT_M: f64 = 1.37;

/// One seedling. `id` is stable for the seedling's life and keys its survival draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seedling {
    /// Stable id, unique across all cohorts in the stand. Never reused.
    pub id: u32,
    /// Position in block coordinates, m, as (x, y).
    pub pos_m: [f64; 2],
    /// Height, m. Below [`HANDOVER_HEIGHT_M`] while the seedling is in a cohort.
    pub height_m: f64,
}

/// A seedling cohort: the seedlings that arrived in one year, of one species.
#[derive(Clone, Debug, PartialEq)]
pub struct Cohort {
    /// Cohort id, unique within the stand.
    pub id: u32,
    /// Species.
    pub species: Species,
    /// Simulation year in which the cohort arrived. Must be no later than `Stand.year`.
    pub born_year: i32,
    /// The living seedlings in the cohort.
    pub seedlings: Vec<Seedling>,
    /// Floor light per year, mol PAR per m² of ground over the pass period, as `[spring, summer]`.
    /// Cohort mean. Index 0 is the oldest year. Capped at [`HISTORY_YEARS`].
    pub light_history: Vec<[f64; 2]>,
}

impl Cohort {
    /// Number of seedlings in the cohort.
    pub fn count(&self) -> u32 {
        self.seedlings.len() as u32
    }

    /// Mean seedling height, m. Zero for an empty cohort.
    pub fn mean_height_m(&self) -> f64 {
        if self.seedlings.is_empty() {
            return 0.0;
        }
        self.seedlings.iter().map(|s| s.height_m).sum::<f64>() / self.seedlings.len() as f64
    }
}

/// Site constants.
#[derive(Clone, Debug, PartialEq)]
pub struct Site {
    /// Latitude, degrees north. 44.0 for the NE sites.
    pub latitude_deg: f64,
    /// Fertility multiplier F on photosynthetic capacity, dimensionless.
    /// 1.0 is the reference site (SPEC §12 item 5).
    pub fertility: f64,
    /// Diffuse share of incident light, dimensionless, in `[0, 1]`.
    pub diffuse_share: f64,
    /// Side length of the square block, m.
    pub block_side_m: f64,
    /// True when light and seed kernels wrap at the block edge (torus).
    pub torus: bool,
}

impl Site {
    /// Default NE test site: 44° N, F = 1.0, diffuse share 0.3, 64 m torus block.
    pub fn default_ne() -> Self {
        Site {
            latitude_deg: 44.0,
            fertility: 1.0,
            diffuse_share: 0.3,
            block_side_m: 64.0,
            torus: true,
        }
    }
}

/// The full stand at one simulation year.
#[derive(Clone, Debug, PartialEq)]
pub struct Stand {
    /// Site constants.
    pub site: Site,
    /// Current simulation calendar year.
    pub year: i32,
    /// Living trees.
    pub trees: Vec<Tree>,
    /// Seedling cohorts.
    pub cohorts: Vec<Cohort>,
    /// Next seedling id to hand out. Monotone; ids are never reused.
    pub next_seedling_id: u32,
    /// Next tree id to hand out. Monotone; ids are never reused.
    pub next_tree_id: u32,
    /// Seed input rate, seedlings per m² of block per year, before survival.
    pub seed_input_per_m2_yr: f64,
    /// Background mortality rate, fraction per year (`λ_bg` as a probability rate).
    pub background_mortality_per_yr: f64,
}

impl Stand {
    /// An empty stand at the given year.
    pub fn empty(site: Site, year: i32) -> Self {
        Stand {
            site,
            year,
            trees: Vec::new(),
            cohorts: Vec::new(),
            next_seedling_id: 0,
            next_tree_id: 0,
            seed_input_per_m2_yr: 0.0,
            background_mortality_per_yr: 0.0,
        }
    }

    /// Check ids, positions, seedling heights, cohort years and per-tree domains.
    ///
    /// Seedling rules: ids unique across all cohorts, positions inside the block,
    /// heights finite, ≥ 0 and below [`HANDOVER_HEIGHT_M`], and `born_year` no later
    /// than `year`.
    pub fn validate(&self) -> Result<(), String> {
        let side = self.site.block_side_m;
        let inside = |x: f64, y: f64| x >= 0.0 && x < side && y >= 0.0 && y < side;
        let mut ids = std::collections::BTreeSet::new();
        for t in &self.trees {
            t.validate()?;
            if !ids.insert(t.id) {
                return Err(format!("duplicate tree id {}", t.id));
            }
            if !inside(t.x_m, t.y_m) {
                return Err(format!("tree {} stem base outside block", t.id));
            }
        }
        let mut cids = std::collections::BTreeSet::new();
        let mut seedling_ids = std::collections::BTreeSet::new();
        for c in &self.cohorts {
            if !cids.insert(c.id) {
                return Err(format!("duplicate cohort id {}", c.id));
            }
            if c.born_year > self.year {
                return Err(format!("cohort {}: born in {} after stand year {}", c.id, c.born_year, self.year));
            }
            for s in &c.seedlings {
                if !seedling_ids.insert(s.id) {
                    return Err(format!("duplicate seedling id {}", s.id));
                }
                if !inside(s.pos_m[0], s.pos_m[1]) {
                    return Err(format!("seedling {}: outside block", s.id));
                }
                if !(s.height_m.is_finite() && s.height_m >= 0.0 && s.height_m < HANDOVER_HEIGHT_M) {
                    return Err(format!("seedling {}: height must be finite, ≥ 0 and below 1.37 m", s.id));
                }
            }
        }
        if !(self.seed_input_per_m2_yr.is_finite() && self.seed_input_per_m2_yr >= 0.0) {
            return Err("seed input must be finite and ≥ 0".into());
        }
        if !(0.0..=1.0).contains(&self.background_mortality_per_yr) {
            return Err("background mortality must lie in [0, 1]".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(id: u32, x: f64, y: f64, species: Species) -> Tree {
        let mut cells = CrownCells::for_species(species);
        let n = cells.n_cells();
        for i in 0..n {
            cells.leaf_area_m2[i] = 2.0;
            cells.k_per_m[i] = 0.5;
        }
        Tree {
            id,
            species,
            x_m: x,
            y_m: y,
            crown_offset_m: [0.1, -0.1],
            height_m: 12.0,
            crown_base_m: 4.0,
            dbh_cm: 15.0,
            crown_radius_m: 2.5,
            cells,
            stem_dry_g: 30_000.0,
            sapwood_dry_g: 8_000.0,
            reserve_g_c: 500.0,
            born_year: 1990,
            lagged_light: PerPass { spring: vec![1.0; n], summer: vec![1.0; n], sky: vec![1.0; n] },
            npp_history_g_c: Vec::new(),
        }
    }

    #[test]
    fn three_tree_stand_is_valid() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(tree(1, 10.0, 10.0, Species::SugarMaple));
        stand.trees.push(tree(2, 20.0, 30.0, Species::AmericanBeech));
        stand.trees.push(tree(3, 40.0, 50.0, Species::EasternHemlock));
        assert_eq!(stand.trees.len(), 3);
        assert_eq!(stand.trees[2].cells.n_cells(), 4);
        assert_eq!(stand.trees[0].cells.n_cells(), 12);
        assert!((stand.trees[0].leaf_area_m2() - 24.0).abs() < 1e-12);
        stand.validate().expect("three-tree stand should validate");
    }

    fn seedling(id: u32, x: f64, y: f64, h: f64) -> Seedling {
        Seedling { id, pos_m: [x, y], height_m: h }
    }

    fn cohort_with(id: u32, born_year: i32, seedlings: Vec<Seedling>) -> Cohort {
        Cohort {
            id,
            species: Species::SugarMaple,
            born_year,
            seedlings,
            light_history: Vec::new(),
        }
    }

    #[test]
    fn cohort_count_and_mean_height_are_derived_from_seedlings() {
        let c = cohort_with(1, 2000, vec![seedling(10, 1.0, 1.0, 0.2), seedling(11, 2.0, 2.0, 0.4)]);
        assert_eq!(c.count(), 2);
        assert!((c.mean_height_m() - 0.3).abs() < 1e-12);
        let empty = cohort_with(2, 2000, Vec::new());
        assert_eq!(empty.count(), 0);
        assert_eq!(empty.mean_height_m(), 0.0);
    }

    #[test]
    fn valid_seedlings_pass_and_counters_start_at_zero() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        assert_eq!((stand.next_seedling_id, stand.next_tree_id), (0, 0));
        stand.cohorts.push(cohort_with(1, 2000, vec![seedling(0, 5.0, 5.0, 0.1)]));
        stand.cohorts.push(cohort_with(2, 1999, vec![seedling(1, 6.0, 5.0, 1.3)]));
        stand.validate().expect("valid seedlings validate");
    }

    #[test]
    fn duplicate_seedling_ids_across_cohorts_are_rejected() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.cohorts.push(cohort_with(1, 2000, vec![seedling(7, 5.0, 5.0, 0.1)]));
        stand.cohorts.push(cohort_with(2, 2000, vec![seedling(7, 6.0, 6.0, 0.1)]));
        assert!(stand.validate().unwrap_err().contains("duplicate seedling id 7"));
    }

    #[test]
    fn seedling_outside_block_is_rejected() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        let side = stand.site.block_side_m;
        stand.cohorts.push(cohort_with(1, 2000, vec![seedling(0, side, 5.0, 0.1)]));
        assert!(stand.validate().unwrap_err().contains("outside block"));
        stand.cohorts[0].seedlings[0].pos_m = [-0.1, 5.0];
        assert!(stand.validate().is_err());
        stand.cohorts[0].seedlings[0].pos_m = [0.0, side - 1e-9];
        assert!(stand.validate().is_ok());
    }

    #[test]
    fn seedling_height_must_be_finite_nonnegative_and_below_breast_height() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        for bad in [HANDOVER_HEIGHT_M, 2.0, -0.01, f64::NAN, f64::INFINITY] {
            stand.cohorts = vec![cohort_with(1, 2000, vec![seedling(0, 5.0, 5.0, bad)])];
            assert!(stand.validate().unwrap_err().contains("height"), "height {bad} should fail");
        }
        stand.cohorts = vec![cohort_with(1, 2000, vec![seedling(0, 5.0, 5.0, HANDOVER_HEIGHT_M - 1e-9)])];
        assert!(stand.validate().is_ok());
    }

    #[test]
    fn cohort_born_after_stand_year_is_rejected() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.cohorts.push(cohort_with(1, 2001, vec![seedling(0, 5.0, 5.0, 0.1)]));
        assert!(stand.validate().unwrap_err().contains("born in 2001"));
        stand.cohorts[0].born_year = 2000;
        assert!(stand.validate().is_ok());
    }

    #[test]
    fn duplicate_ids_and_bad_sapwood_are_rejected() {
        let mut stand = Stand::empty(Site::default_ne(), 2000);
        stand.trees.push(tree(1, 1.0, 1.0, Species::RedOak));
        stand.trees.push(tree(1, 2.0, 2.0, Species::RedOak));
        assert!(stand.validate().unwrap_err().contains("duplicate tree id"));

        let mut bad = tree(5, 1.0, 1.0, Species::RedOak);
        bad.sapwood_dry_g = bad.stem_dry_g + 1.0;
        assert!(bad.validate().is_err());
    }
}
