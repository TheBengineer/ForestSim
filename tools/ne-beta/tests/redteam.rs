//! Red-team scenarios (T29, PLAN_V4 §8). Each test builds a stand that is hard on
//! the model, runs it through the public annual loop and checks an expected
//! behaviour. Common checks: no NaN or infinity in any tree or seedling value, every
//! per-year invariant from `verify` passes (energy identity per pass, carbon
//! closure, reserves, stand checks, no recruits without seed), and mortality and
//! growth move in a plausible direction.
//!
//! Known faults are `#[ignore]`d with the reason. Run them with
//! `cargo test --test redteam -- --ignored`; they are expected to fail until the
//! fault is fixed or the expectation is revised (see the questions returned with
//! the task).
//!
//! Two light doubles are used where the scenario is about the dynamics rather than
//! the ray tracer: [`Canopy`] (uniform transmission, so floor light is exact) and
//! [`Blind`] (a tree that absorbs nothing). Both close energy by construction. The
//! real R0 engine is used wherever the physics is the point.

use std::f64::consts::PI;

use ne_beta::alloc::{self, HdSpec};
use ne_beta::carbon;
use ne_beta::geom;
use ne_beta::light::directions::year_directions;
use ne_beta::light::r0::R0;
use ne_beta::light::{cell_offsets, Direction, LightConfig, LightModel, LightResult, OpenSky, Pass, PerPass};
use ne_beta::params::{Params, Registry};
use ne_beta::recruit::{self, RecruitParams};
use ne_beta::sim::{self, LightKind, RunOptions, RunOutput, Settings};
use ne_beta::species::Species;
use ne_beta::state::{Cohort, CrownCells, Seedling, Stand, Tree};

const REGISTRY: &str = include_str!("fixtures/registry_example.csv");
const START_YEAR: i32 = 2000;
/// Wood density used by the demo allometry, g dry m⁻³.
const WOOD_DENSITY_G_M3: f64 = 400_000.0;
/// Leaf-area density of the test crowns, m² m⁻³.
const LAD_M2_M3: f64 = 0.25;

// ---------------------------------------------------------------------------
// Builders
// ---------------------------------------------------------------------------

/// Settings from the example registry with defaults. Coarse rays for speed: the
/// ray spacing must divide the 1 m floor cell (R0 asserts this).
fn settings(light: LightKind, years: u32) -> Settings {
    let reg = Registry::parse(REGISTRY).expect("fixture registry parses");
    let params = Params::parse("", &reg).expect("empty parameter file parses");
    let opts = RunOptions {
        seed: 11,
        years,
        threads: 1,
        light,
        start_year: START_YEAR,
        seed_input_per_m2_yr: 0.0,
    };
    let mut s = Settings::new(&params, opts).expect("settings build");
    s.light_ray_m = 1.0;
    s.voxel_m = 2.0;
    s
}

/// Recompute each crown cell's extinction from its leaf-area density.
fn set_extinction(tree: &mut Tree, clumping: f64) {
    let (ns, nl) = (tree.cells.n_shell as usize, tree.cells.n_slice as usize);
    let vols = geom::crown_geometry(tree)
        .map(|c| c.cell_volumes(ns, nl))
        .unwrap_or_else(|| vec![0.0; ns * nl]);
    for c in 0..tree.cells.leaf_area_m2.len() {
        let (la, v) = (tree.cells.leaf_area_m2[c], vols[c]);
        tree.cells.k_per_m[c] = if la > 0.0 && v > 0.0 { alloc::extinction_per_m(clumping, la / v) } else { 0.0 };
    }
}

/// A tree built the way the demo stand builds one: allometry at a half-shaded H:D,
/// crown and foliage from the crown geometry, extinction from k = ½·Ω·LAD.
fn make_tree(s: &Settings, id: u32, species: Species, x: f64, y: f64, dbh_cm: f64) -> Tree {
    let hd = alloc::hd_ratio(&HdSpec::for_species(species), 0.3);
    let height = alloc::height_from_dbh_m(dbh_cm, hd);
    let crown_base = if species.is_conifer() { 0.3 } else { 0.4 } * height;
    let radius = alloc::crown_radius_m(&s.cw, dbh_cm, height, crown_base, s.hopkins);
    let (n_shell, n_slice) = species.crown_shape();
    let stem = WOOD_DENSITY_G_M3 * PI / 4.0 * (dbh_cm / 100.0).powi(2) * height * 0.5;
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
        sapwood_dry_g: stem * 0.3,
        reserve_g_c: 0.5 * reserve_cap,
        born_year: START_YEAR,
        lagged_light: PerPass { spring: vec![0.0; n], summer: vec![0.0; n], sky: vec![0.0; n] },
        npp_history_g_c: Vec::new(),
    };
    let vols = geom::crown_geometry(&tree)
        .map(|c| c.cell_volumes(n_shell as usize, n_slice as usize))
        .unwrap_or_else(|| vec![0.0; n]);
    for (a, v) in tree.cells.leaf_area_m2.iter_mut().zip(&vols) {
        *a = LAD_M2_M3 * v;
    }
    set_extinction(&mut tree, s.clumping);
    tree
}

/// A stand holding `trees`, with the background rate the loop would use.
fn stand_with(s: &Settings, trees: Vec<Tree>) -> Stand {
    let mut st = Stand::empty(s.site.clone(), START_YEAR);
    st.background_mortality_per_yr = s.background_prob;
    st.next_tree_id = trees.iter().map(|t| t.id + 1).max().unwrap_or(0);
    st.trees = trees;
    st
}

/// Add a seedling cohort at the given positions, all at `height_m`.
fn add_cohort(stand: &mut Stand, species: Species, positions: &[[f64; 2]], height_m: f64) {
    let id = stand.cohorts.iter().map(|c| c.id + 1).max().unwrap_or(0);
    let mut seedlings = Vec::with_capacity(positions.len());
    for &pos_m in positions {
        seedlings.push(Seedling { id: stand.next_seedling_id, pos_m, height_m });
        stand.next_seedling_id += 1;
    }
    stand.cohorts.push(Cohort { id, species, born_year: stand.year, seedlings, light_history: Vec::new() });
}

/// A square grid of `n_side²` points, `spacing` m apart, centred on `(cx, cy)`.
fn grid(cx: f64, cy: f64, n_side: usize, spacing: f64) -> Vec<[f64; 2]> {
    let half = (n_side as f64 - 1.0) / 2.0;
    let mut out = Vec::with_capacity(n_side * n_side);
    for iy in 0..n_side {
        for ix in 0..n_side {
            out.push([cx + (ix as f64 - half) * spacing, cy + (iy as f64 - half) * spacing]);
        }
    }
    out
}

/// Rescale every crown cell's leaf area so the stand carries `target_m2` in total.
fn match_leaf_area(stand: &mut Stand, target_m2: f64, s: &Settings) {
    let la: f64 = stand.trees.iter().map(|t| t.leaf_area_m2()).sum();
    if la <= 0.0 {
        return;
    }
    let f = target_m2 / la;
    for t in stand.trees.iter_mut() {
        for a in t.cells.leaf_area_m2.iter_mut() {
            *a *= f;
        }
        set_extinction(t, s.clumping);
    }
}

// ---------------------------------------------------------------------------
// Light doubles
// ---------------------------------------------------------------------------

/// Test double: a canopy that passes the fraction `transmit` of the incident light
/// to the floor in every pass and absorbs the rest, shared among the trees by leaf
/// area. With no foliage the floor is open. Energy closes by construction, so the
/// identity checks still mean something.
struct Canopy {
    transmit: f64,
}

impl LightModel for Canopy {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        let mut res = OpenSky.compute(stand, dirs, cfg);
        let total_la: f64 = stand.trees.iter().map(|t| t.leaf_area_m2()).sum();
        let t = if total_la > 0.0 { self.transmit } else { 1.0 };
        let inc = res.incident.clone();
        let area = res.floor.area_m2();
        let mut k = 0;
        for tree in &stand.trees {
            for c in 0..tree.cells.n_cells() {
                let share = if total_la > 0.0 { tree.cells.leaf_area_m2[c] / total_la } else { 0.0 };
                res.absorbed.spring[k] = (1.0 - t) * inc.spring * area * share;
                res.absorbed.summer[k] = (1.0 - t) * inc.summer * area * share;
                res.absorbed.sky[k] = (1.0 - t) * inc.sky * area * share;
                // Inward flux is at least what the cell absorbs; here all light that
                // the tree intercepts enters its cells.
                res.entering.spring[k] = inc.spring * area * share;
                res.entering.summer[k] = inc.summer * area * share;
                res.entering.sky[k] = inc.sky * area * share;
                k += 1;
            }
        }
        let n2 = res.floor.n * res.floor.n;
        res.floor.values = PerPass {
            spring: vec![t * inc.spring; n2],
            summer: vec![t * inc.summer; n2],
            sky: vec![t * inc.sky; n2],
        };
        res.transmitted = PerPass {
            spring: t * inc.spring * area,
            summer: t * inc.summer * area,
            sky: t * inc.sky * area,
        };
        res
    }
}

/// Test double: trees absorb nothing, so the floor gets all the light. Used to starve
/// a tree.
struct Blind;

impl LightModel for Blind {
    fn compute(&self, stand: &Stand, dirs: &[Direction], cfg: &LightConfig) -> LightResult {
        let mut res = OpenSky.compute(stand, dirs, cfg);
        let inc = res.incident.clone();
        let area = res.floor.area_m2();
        let n2 = res.floor.n * res.floor.n;
        res.floor.values = PerPass { spring: vec![inc.spring; n2], summer: vec![inc.summer; n2], sky: vec![inc.sky; n2] };
        res.transmitted = PerPass { spring: inc.spring * area, summer: inc.summer * area, sky: inc.sky * area };
        res
    }
}

// ---------------------------------------------------------------------------
// Loop helpers
// ---------------------------------------------------------------------------

/// Simulate one year starting at `stand.year`, then advance `stand.year` by one.
/// `sim::run` leaves `stand.year` at the year it simulated, so the advance is done
/// here. Panics if the loop errors.
fn one_year(stand: &mut Stand, s: &Settings, model: &dyn LightModel) -> RunOutput {
    let mut one = s.clone();
    one.options.years = 1;
    let out = sim::run(stand, &one, model).expect("one year runs");
    stand.year += 1;
    out
}

/// Run `years` years one at a time. `each` receives the year just simulated.
fn run_years(stand: &mut Stand, s: &Settings, model: &dyn LightModel, years: u32, mut each: impl FnMut(&Stand, i32)) {
    for _ in 0..years {
        let simulated = stand.year;
        one_year(stand, s, model);
        each(stand, simulated);
    }
}

fn assert_checks_pass(out: &RunOutput, ctx: &str) {
    let failed: Vec<String> = out
        .checks
        .iter()
        .filter(|c| !c.result.passed)
        .map(|c| format!("year {}: {}", c.year, c.result.line()))
        .collect();
    assert!(failed.is_empty(), "{ctx}: invariant failures {failed:?}");
}

/// No NaN or infinity in any tree or seedling value.
fn assert_finite(stand: &Stand, ctx: &str) {
    for t in &stand.trees {
        let vals = [
            t.x_m,
            t.y_m,
            t.height_m,
            t.crown_base_m,
            t.dbh_cm,
            t.crown_radius_m,
            t.stem_dry_g,
            t.sapwood_dry_g,
            t.reserve_g_c,
        ];
        assert!(vals.iter().all(|v| v.is_finite()), "{ctx}: tree {} non-finite {vals:?}", t.id);
        assert!(
            t.cells.leaf_area_m2.iter().chain(t.cells.k_per_m.iter()).all(|v| v.is_finite()),
            "{ctx}: tree {} non-finite crown cell",
            t.id
        );
    }
    for c in &stand.cohorts {
        for sd in &c.seedlings {
            assert!(
                sd.height_m.is_finite() && sd.pos_m[0].is_finite() && sd.pos_m[1].is_finite(),
                "{ctx}: cohort {} non-finite seedling",
                c.id
            );
        }
    }
}

fn seedling_count(stand: &Stand) -> u32 {
    stand.cohorts.iter().map(|c| c.count()).sum()
}

/// Mean height growth over one year of the seedlings alive in both `before` and
/// `after`, m per year. Seedlings that died or reached breast height are excluded.
fn survivor_growth(before: &Stand, after: &Stand) -> f64 {
    let heights_after: std::collections::HashMap<u32, f64> = after
        .cohorts
        .iter()
        .flat_map(|c| c.seedlings.iter().map(|sd| (sd.id, sd.height_m)))
        .collect();
    let mut sum = 0.0;
    let mut n = 0u32;
    for sd in before.cohorts.iter().flat_map(|c| c.seedlings.iter()) {
        if let Some(h1) = heights_after.get(&sd.id) {
            sum += h1 - sd.height_m;
            n += 1;
        }
    }
    assert!(n > 0, "no seedling survived to be measured");
    sum / n as f64
}

/// One R0 light result for the stand at its current year.
fn r0_result(stand: &Stand, s: &Settings) -> LightResult {
    let dirs = year_directions(&s.dir, s.options.seed, stand.year);
    let cfg = LightConfig {
        floor_cell_m: sim::LIGHT_CELL_M,
        ray_m: s.light_ray_m,
        voxel_m: Some(s.voxel_m),
        torus: stand.site.torus,
    };
    R0.compute(stand, &dirs, &cfg)
}

/// Absorbed light per tree (summed over cells and passes) from R0, at the year's
/// directions and the loop's ray settings.
fn r0_absorbed_by_tree(stand: &Stand, s: &Settings) -> Vec<f64> {
    let res = r0_result(stand, s);
    let offs = cell_offsets(&stand.trees);
    (0..stand.trees.len())
        .map(|i| {
            (offs[i]..offs[i + 1])
                .map(|k| res.absorbed.spring[k] + res.absorbed.summer[k] + res.absorbed.sky[k])
                .sum()
        })
        .collect()
}

/// Mean floor light in a pass under R0, mol PAR per m² of ground.
fn r0_floor_mean(stand: &Stand, s: &Settings, pass: Pass) -> f64 {
    let res = r0_result(stand, s);
    let v = res.floor.values.get(pass);
    v.iter().sum::<f64>() / v.len() as f64
}

// ---------------------------------------------------------------------------
// Single trees and crowns
// ---------------------------------------------------------------------------

/// Single very tall tree (90 cm DBH maple) in an empty plot. Height and crown base
/// stay finite and ordered, height grows by under 1 m a year, and energy closes
/// under R0. The starting height comes from the allometry placeholder, so the test
/// checks growth rate, not the absolute height.
#[test]
fn single_very_tall_tree_stays_finite_and_closes_energy() {
    let s = settings(LightKind::R0, 1);
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 90.0);
    let h0 = tree.height_m;
    let mut stand = stand_with(&s, vec![tree]);
    run_years(&mut stand, &s, &R0, 3, |st, year| {
        assert_finite(st, &format!("tall tree year {year}"));
        for t in &st.trees {
            assert!(t.crown_base_m >= 0.0 && t.crown_base_m <= t.height_m, "crown base outside [0, height]");
            let grown = t.height_m - h0;
            assert!(grown < 3.0, "height grew {grown:.2} m in three years, over 1 m a year");
        }
    });
}

/// One large sugar maple in an empty plot (unbounded light, the immortal tree): the
/// tree grows in diameter and never shrinks over 5 years, and every value stays
/// finite. Five years keeps the R0 cost down, since foliage grows quickly here. The
/// leaf-area ceiling is a separate, ignored test.
#[test]
fn single_large_sugar_maple_in_open_plot_grows_without_shrinking() {
    let s = settings(LightKind::R0, 1);
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 40.0);
    let mut stand = stand_with(&s, vec![tree]);
    let mut last_dbh = 40.0;
    run_years(&mut stand, &s, &R0, 5, |st, year| {
        assert_finite(st, &format!("open maple year {year}"));
        let t = st.trees.first().expect("maple survives in open light");
        assert!(t.dbh_cm + 1e-9 >= last_dbh, "DBH shrank in {year}: {last_dbh} -> {}", t.dbh_cm);
        last_dbh = t.dbh_cm;
    });
}

/// Known fault (PLAN_V4 §8 forbids perpetual leaf-area expansion). An open-grown
/// 40 cm maple's leaf area doubles in its first year and keeps rising: 178 m² at
/// the start, 5192 m² (crown LAI about 38) after 12 years. The stand gates use a crown
/// LAI of 4 to 7. Ignored until the foliage ceiling is decided; see questions.
#[test]
#[ignore = "known fault: open-grown crown leaf area expands with no ceiling (LAI 2.6 to 38 in 12 years)"]
fn open_grown_maple_leaf_area_is_bounded() {
    let s = settings(LightKind::R0, 1);
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 40.0);
    let mut stand = stand_with(&s, vec![tree]);
    run_years(&mut stand, &s, &R0, 12, |st, year| {
        let t = st.trees.first().expect("maple survives in open light");
        let lai = t.leaf_area_m2() / (PI * t.crown_radius_m * t.crown_radius_m).max(1e-9);
        assert!(lai < 10.0, "crown LAI {lai:.2} in {year} is unbounded");
    });
}

/// Zero-carbon test (PLAN_V4 §8): with assimilation set to zero there must be no
/// hidden growth. A surviving tree must not get wider, and its reserve must not rise.
#[test]
fn zero_assimilation_gives_no_growth() {
    let mut s = settings(LightKind::R0, 1);
    s.carbon.amax_ref_g_c_m2_yr = 0.0;
    s.carbon_deciduous.amax_ref_g_c_m2_yr = 0.0;
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 30.0);
    let dbh0 = tree.dbh_cm;
    let mut stand = stand_with(&s, vec![tree]);
    let mut last_reserve = stand.trees[0].reserve_g_c;
    run_years(&mut stand, &s, &R0, 3, |st, year| {
        assert_finite(st, &format!("zero-carbon year {year}"));
        if let Some(t) = st.trees.first() {
            assert!(t.dbh_cm <= dbh0 + 1e-9, "DBH grew without assimilation in {year}: {dbh0} -> {}", t.dbh_cm);
            assert!(t.reserve_g_c <= last_reserve + 1e-9, "reserve rose without assimilation in {year}");
            last_reserve = t.reserve_g_c;
        }
    });
}

/// Starvation tree: a tree that absorbs no light must starve. Its reserve stays
/// finite and ≥ 0 each year and it must be dead within 20 years.
#[test]
fn starvation_tree_under_no_light_dies_within_twenty_years() {
    let s = settings(LightKind::R0, 1);
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 20.0);
    let target = tree.id;
    let mut stand = stand_with(&s, vec![tree]);
    let mut died = false;
    for _ in 0..20 {
        one_year(&mut stand, &s, &Blind);
        assert_finite(&stand, "starvation");
        match stand.trees.iter().find(|t| t.id == target) {
            None => {
                died = true;
                break;
            }
            Some(t) => assert!(t.reserve_g_c >= 0.0, "reserve negative"),
        }
    }
    assert!(died, "a tree with no light must starve within 20 years");
}

/// Two identical overlapping crowns: energy closes under R0, the two trees split the
/// light they absorb without creating energy (their sum is at most twice one crown
/// alone and at least one crown alone), and the split is even by symmetry.
#[test]
fn two_identical_overlapping_crowns_partition_light_without_creating_energy() {
    let s = settings(LightKind::R0, 1);
    let a = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 30.0);
    let b = make_tree(&s, 1, Species::SugarMaple, 32.0, 32.0, 30.0);
    let one = a.clone();
    let both_stand = stand_with(&s, vec![a, b]);
    let alone_stand = stand_with(&s, vec![one]);
    let both = r0_absorbed_by_tree(&both_stand, &s);
    let alone = r0_absorbed_by_tree(&alone_stand, &s);
    assert!(both.iter().all(|v| v.is_finite() && *v >= 0.0), "absorbed light must be finite and ≥ 0: {both:?}");
    let sum: f64 = both.iter().sum();
    assert!(sum <= 2.0 * alone[0] + 1e-9, "two crowns absorb more than twice one crown: {sum} vs {}", alone[0]);
    assert!(sum >= alone[0] - 1e-9, "two crowns absorb less than one crown alone");
    let share = (both[0] - both[1]).abs() / sum.max(1e-30);
    assert!(share < 0.01, "identical crowns split unevenly: {both:?}");
}

/// A stem nearly touching a neighbour (0.2 m apart): both trees stay finite, energy
/// closes each year, and both survive three years at this size.
#[test]
fn stem_nearly_touching_neighbour_closes_energy() {
    let s = settings(LightKind::R0, 1);
    let a = make_tree(&s, 0, Species::SugarMaple, 30.0, 32.0, 25.0);
    let b = make_tree(&s, 1, Species::AmericanBeech, 30.2, 32.0, 25.0);
    let mut stand = stand_with(&s, vec![a, b]);
    for _ in 0..3 {
        let out = one_year(&mut stand, &s, &R0);
        assert_checks_pass(&out, "touching stems");
        assert_finite(&stand, "touching stems");
    }
    assert_eq!(stand.trees.len(), 2, "both trees live for three years at this size");
}

/// Radiation conservation under increasing foliage density: as the leaf-area density
/// rises, the floor gets less light each time, and energy closes at every density.
#[test]
fn radiation_conservation_under_increasing_foliage_density() {
    let s = settings(LightKind::R0, 1);
    let base = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 30.0);
    let mut last_floor = f64::INFINITY;
    for factor in [1.0, 2.0, 4.0] {
        let mut t = base.clone();
        for a in t.cells.leaf_area_m2.iter_mut() {
            *a *= factor;
        }
        set_extinction(&mut t, s.clumping);
        let stand = stand_with(&s, vec![t]);
        let res = r0_result(&stand, &s);
        for pass in Pass::ALL {
            let r = *res.energy_residual().get(pass);
            let tol = 1e-9 * (res.incident.get(pass).abs() * res.floor.area_m2()).max(1.0);
            assert!(r.is_finite() && r.abs() <= tol, "energy residual {r} at density x{factor}");
        }
        let floor_total: f64 = res.floor.values.summer.iter().sum();
        assert!(floor_total <= last_floor + 1e-9, "floor light rose at density x{factor}");
        last_floor = floor_total;
    }
}

// ---------------------------------------------------------------------------
// Understorey, seedlings and gaps
// ---------------------------------------------------------------------------

/// Seedlings under an opaque canopy (no light reaches the floor): survival is zero,
/// so the cohort is gone after one year. Seed sources are off so no new seedlings
/// arrive.
#[test]
fn seedling_under_opaque_canopy_dies() {
    let mut s = settings(LightKind::Open, 1);
    s.recruit.local_fecundity_per_m2_ba = 0.0;
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 35.0);
    let mut stand = stand_with(&s, vec![tree]);
    add_cohort(&mut stand, Species::SugarMaple, &grid(32.0, 32.0, 10, 0.5), 0.3);
    let out = one_year(&mut stand, &s, &Canopy { transmit: 0.0 });
    assert_checks_pass(&out, "opaque canopy");
    assert_finite(&stand, "opaque canopy");
    assert_eq!(seedling_count(&stand), 0, "seedlings survived an opaque canopy");
}

/// Seedling in deep shade for many years (2% of full light, 25 years, no seed
/// sources): the count never rises, nothing reaches breast height, and no value goes
/// non-finite.
#[test]
fn seedling_in_deep_shade_for_many_years_never_recruits_or_grows_up() {
    let mut s = settings(LightKind::Open, 1);
    s.recruit.local_fecundity_per_m2_ba = 0.0;
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 35.0);
    let mut stand = stand_with(&s, vec![tree]);
    add_cohort(&mut stand, Species::SugarMaple, &grid(32.0, 32.0, 20, 0.4), 0.3);
    let model = Canopy { transmit: 0.02 };
    let breast_height = RecruitParams::default().handover_height_m;
    let mut last = seedling_count(&stand);
    for y in 0..25 {
        let out = one_year(&mut stand, &s, &model);
        assert_checks_pass(&out, &format!("deep shade year {y}"));
        assert_finite(&stand, "deep shade");
        let now = seedling_count(&stand);
        assert!(now <= last, "seedlings increased in deep shade: {last} -> {now} in year {y}");
        last = now;
        for c in &stand.cohorts {
            for sd in &c.seedlings {
                assert!(sd.height_m < breast_height, "seedling reached breast height in deep shade");
            }
        }
    }
}

/// Gap opening (PLAN_V4 §8, seedling released from shade): the same cohort grows
/// faster per year once the overstorey is removed than under the canopy at 20% light.
/// Seed sources are off, so the cohort is the only thing that changes.
#[test]
fn gap_opening_releases_understorey_seedling_growth() {
    let mut s = settings(LightKind::Open, 1);
    s.recruit.local_fecundity_per_m2_ba = 0.0;
    let tree = make_tree(&s, 0, Species::SugarMaple, 32.0, 32.0, 35.0);
    let mut stand = stand_with(&s, vec![tree]);
    add_cohort(&mut stand, Species::SugarMaple, &grid(32.0, 32.0, 20, 0.4), 0.3);
    // Growth is measured per seedling id over one year, so seedlings that reach
    // breast height and leave the cohort do not bias the mean.
    let shade_growth = {
        let before = stand.clone();
        one_year(&mut stand, &s, &Canopy { transmit: 0.2 });
        assert_finite(&stand, "shade");
        survivor_growth(&before, &stand)
    };
    assert!(seedling_count(&stand) > 0, "the cohort must survive a year at 20% light for the test to mean anything");
    assert!(shade_growth.is_finite() && shade_growth >= 0.0, "shade growth {shade_growth}");

    // Gap: remove the overstorey tree. The open floor then reaches the seedlings.
    stand.trees.clear();
    let gap_growth = {
        let before = stand.clone();
        one_year(&mut stand, &s, &Canopy { transmit: 1.0 });
        assert_finite(&stand, "gap");
        survivor_growth(&before, &stand)
    };
    assert!(gap_growth > shade_growth, "gap growth {gap_growth} is not above shade growth {shade_growth}");
}

/// Dense shaded understorey with seed rain: 12 maples under a canopy that passes 5%
/// of the light, and seed rain landing beneath. Every check holds for 5 years and no
/// value goes non-finite.
#[test]
fn dense_shaded_understorey_with_seed_rain_stays_consistent() {
    let mut s = settings(LightKind::Open, 1);
    s.options.seed_input_per_m2_yr = 0.2;
    let trees: Vec<Tree> = (0..12)
        .map(|i| {
            let x = 8.0 + (i % 4) as f64 * 14.0;
            let y = 8.0 + (i / 4) as f64 * 22.0;
            make_tree(&s, i as u32, Species::SugarMaple, x, y, 30.0)
        })
        .collect();
    let mut stand = stand_with(&s, trees);
    stand.seed_input_per_m2_yr = 0.2;
    for _ in 0..5 {
        let out = one_year(&mut stand, &s, &Canopy { transmit: 0.05 });
        assert_checks_pass(&out, "dense understorey");
        assert_finite(&stand, "dense understorey");
    }
}

/// Clear-cut then regeneration (the perfect replacement forest, short form): with the
/// overstorey removed and seed rain on, seedlings appear and every check holds.
#[test]
fn clear_cut_then_regeneration_produces_seedlings_from_seed_only() {
    let mut s = settings(LightKind::Open, 1);
    s.options.seed_input_per_m2_yr = 0.05;
    let mut stand = stand_with(&s, Vec::new());
    stand.seed_input_per_m2_yr = 0.05;
    let mut any = false;
    for _ in 0..5 {
        let out = one_year(&mut stand, &s, &Canopy { transmit: 1.0 });
        assert_checks_pass(&out, "clear cut");
        assert_finite(&stand, "clear cut");
        any |= seedling_count(&stand) > 0 || !stand.trees.is_empty();
    }
    assert!(any, "seed rain on a clear-cut block produced no seedlings in five years");
}

/// Mast year then poor seed years: over 60 years, arrivals in mast years exceed those
/// in poor years, and the no-recruitment-without-seed check holds throughout.
#[test]
fn mast_year_then_poor_seed_years_follow_the_seed_supply() {
    let mut s = settings(LightKind::Open, 1);
    s.options.seed_input_per_m2_yr = 0.5;
    let p = RecruitParams::default();
    let mut stand = stand_with(&s, Vec::new());
    stand.seed_input_per_m2_yr = 0.5;
    let (mut mast_sum, mut mast_n, mut poor_sum, mut poor_n) = (0.0f64, 0u32, 0.0f64, 0u32);
    for _ in 0..60 {
        let year = stand.year;
        let before = stand.next_seedling_id;
        let out = one_year(&mut stand, &s, &Canopy { transmit: 1.0 });
        assert_checks_pass(&out, "mast");
        let arrived = (stand.next_seedling_id - before) as f64;
        if recruit::mast_factor(s.options.seed, year, &p) == p.mast_multiplier {
            mast_sum += arrived;
            mast_n += 1;
        } else {
            poor_sum += arrived;
            poor_n += 1;
        }
    }
    assert!(mast_n > 0 && poor_n > 0, "the run must contain both mast and poor years");
    let mast_mean = mast_sum / mast_n as f64;
    let poor_mean = poor_sum / poor_n as f64;
    assert!(mast_mean > poor_mean, "mast-year arrivals {mast_mean} not above poor-year arrivals {poor_mean}");
}

/// 200 years without recruitment: no seed input and no seed trees (local fecundity
/// off). The stand only loses trees, the count never rises, no cohort appears, and
/// every value stays finite.
#[test]
fn two_hundred_years_without_recruitment_only_loses_trees() {
    let mut s = settings(LightKind::Open, 1);
    s.recruit.local_fecundity_per_m2_ba = 0.0;
    let trees: Vec<Tree> = (0..5)
        .map(|i| make_tree(&s, i as u32, Species::SugarMaple, 10.0 + 10.0 * i as f64, 32.0, 25.0 + i as f64))
        .collect();
    let mut stand = stand_with(&s, trees);
    stand.seed_input_per_m2_yr = 0.0;
    let mut last = stand.trees.len();
    for y in 0..200 {
        let out = one_year(&mut stand, &s, &Canopy { transmit: 0.5 });
        assert_checks_pass(&out, &format!("no recruitment year {y}"));
        assert_finite(&stand, "no recruitment");
        assert!(stand.cohorts.is_empty(), "a cohort appeared with no seed in year {y}");
        assert!(stand.trees.len() <= last, "tree count rose with no recruitment in year {y}");
        last = stand.trees.len();
    }
}

// ---------------------------------------------------------------------------
// Species and stands
// ---------------------------------------------------------------------------

/// A stand of eastern hemlock only (opaque conifer crowns): energy closes under R0
/// for 3 years and no value goes non-finite.
#[test]
fn hemlock_only_stand_closes_energy() {
    let s = settings(LightKind::R0, 1);
    let trees: Vec<Tree> = (0..8)
        .map(|i| {
            make_tree(
                &s,
                i as u32,
                Species::EasternHemlock,
                8.0 + 14.0 * (i % 4) as f64,
                16.0 + 26.0 * (i / 4) as f64,
                20.0,
            )
        })
        .collect();
    let mut stand = stand_with(&s, trees);
    run_years(&mut stand, &s, &R0, 3, |st, year| assert_finite(st, &format!("hemlock year {year}")));
}

/// Two stands for the hemlock comparisons: six 25 cm trees of `sp` in the same
/// layout, with the leaf area scaled to `target_m2` when given.
fn hemlock_or_maple_stand(s: &Settings, sp: Species, target_m2: Option<f64>) -> Stand {
    let trees: Vec<Tree> = (0..6)
        .map(|i| make_tree(s, i as u32, sp, 12.0 + 16.0 * (i % 3) as f64, 20.0 + 24.0 * (i / 3) as f64, 25.0))
        .collect();
    let mut stand = stand_with(s, trees);
    if let Some(target) = target_m2 {
        match_leaf_area(&mut stand, target, s);
    }
    stand
}

/// Hemlock floor darker than deciduous under matched foliage, in the spring
/// leaf-off pass (PLAN_V4 §8). Maple crowns are transparent in spring (SPEC §2.1),
/// so the maple floor is the incident light and the opaque hemlock must be darker.
#[test]
fn hemlock_floor_is_darker_than_deciduous_in_spring() {
    let s = settings(LightKind::R0, 1);
    let maple = hemlock_or_maple_stand(&s, Species::SugarMaple, None);
    let target: f64 = maple.trees.iter().map(|t| t.leaf_area_m2()).sum();
    let hem = hemlock_or_maple_stand(&s, Species::EasternHemlock, Some(target));
    let hem_la: f64 = hem.trees.iter().map(|t| t.leaf_area_m2()).sum();
    assert!((hem_la - target).abs() <= 1e-9 * target, "leaf areas not matched: {hem_la} vs {target}");
    let (h_sp, m_sp) = (r0_floor_mean(&hem, &s, Pass::Spring), r0_floor_mean(&maple, &s, Pass::Spring));
    assert!(h_sp < m_sp, "spring: hemlock floor {h_sp} is not darker than maple floor {m_sp}");
}

/// Known fault candidate (PLAN_V4 §8 expects a hemlock floor darker than deciduous
/// under matched foliage, summer). With total leaf area matched, the hemlock stand
/// transmits slightly more light in summer: summed floor light 2748.4 against 2739.5
/// mol PAR per m² of ground for the maple stand (0.3% brighter). The cause is not
/// diagnosed here. See questions.
#[test]
#[ignore = "known fault candidate: matched-foliage hemlock floor is 0.3% brighter than maple in summer; see questions"]
fn hemlock_floor_is_darker_than_deciduous_in_summer() {
    let s = settings(LightKind::R0, 1);
    let maple = hemlock_or_maple_stand(&s, Species::SugarMaple, None);
    let target: f64 = maple.trees.iter().map(|t| t.leaf_area_m2()).sum();
    let hem = hemlock_or_maple_stand(&s, Species::EasternHemlock, Some(target));
    let (h_su, m_su) = (r0_floor_mean(&hem, &s, Pass::Summer), r0_floor_mean(&maple, &s, Pass::Summer));
    assert!(h_su < m_su, "summer: hemlock floor {h_su} is not darker than maple floor {m_su}");
}

/// Dense deciduous stand in leaf-off (spring pass): deciduous crowns are transparent
/// in spring (SPEC §2.1), so spring floor light equals the incident light, and the
/// spring identity still closes.
#[test]
fn dense_deciduous_stand_is_transparent_in_spring() {
    let s = settings(LightKind::R0, 1);
    let trees: Vec<Tree> = (0..10)
        .map(|i| {
            make_tree(
                &s,
                i as u32,
                Species::SugarMaple,
                6.0 + 12.0 * (i % 5) as f64,
                20.0 + 20.0 * (i / 5) as f64,
                30.0,
            )
        })
        .collect();
    let stand = stand_with(&s, trees);
    let res = r0_result(&stand, &s);
    let spring_inc = *res.incident.get(Pass::Spring);
    let spring_mean = res.floor.values.spring.iter().sum::<f64>() / res.floor.values.spring.len() as f64;
    assert!(
        (spring_mean - spring_inc).abs() <= 1e-6 * spring_inc.max(1e-12),
        "spring floor {spring_mean} differs from incident {spring_inc} under leaf-off deciduous crowns"
    );
    let r = *res.energy_residual().get(Pass::Spring);
    assert!(r.abs() <= 1e-9 * (spring_inc * res.floor.area_m2()).max(1.0), "spring identity residual {r}");
}

/// Several species with very different shade tolerance (hemlock, sugar maple, white
/// pine, white ash) in one stand: energy closes under R0 for 3 years and each tree
/// keeps the species it was planted with.
#[test]
fn mixed_shade_tolerance_stand_closes_energy_and_keeps_species() {
    let s = settings(LightKind::R0, 1);
    let mix = [Species::EasternHemlock, Species::SugarMaple, Species::WhitePine, Species::WhiteAsh];
    let trees: Vec<Tree> = (0..8)
        .map(|i| {
            make_tree(
                &s,
                i as u32,
                mix[i % 4],
                10.0 + 14.0 * (i % 4) as f64,
                14.0 + 30.0 * (i / 4) as f64,
                22.0,
            )
        })
        .collect();
    let planted: Vec<(u32, Species)> = trees.iter().map(|t| (t.id, t.species)).collect();
    let mut stand = stand_with(&s, trees);
    run_years(&mut stand, &s, &R0, 3, |st, year| assert_finite(st, &format!("mixed year {year}")));
    for t in &stand.trees {
        let (_, sp) = planted.iter().find(|(id, _)| *id == t.id).expect("tree id kept");
        assert_eq!(*sp, t.species, "species of tree {} changed", t.id);
    }
}

/// Dense plantation (12 maples, R0): the absorbed light of every tree is finite and
/// non-negative, and the stand total does not exceed the light incident on the block.
#[test]
fn dense_plantation_absorbed_light_stays_within_incident() {
    let s = settings(LightKind::R0, 1);
    let trees: Vec<Tree> = (0..12)
        .map(|i| {
            make_tree(
                &s,
                i as u32,
                Species::SugarMaple,
                8.0 + 14.0 * (i % 4) as f64,
                8.0 + 22.0 * (i / 4) as f64,
                28.0,
            )
        })
        .collect();
    let stand = stand_with(&s, trees);
    let res = r0_result(&stand, &s);
    let absorbed = r0_absorbed_by_tree(&stand, &s);
    assert!(absorbed.iter().all(|v| v.is_finite() && *v >= 0.0), "absorbed light {absorbed:?}");
    let sum: f64 = absorbed.iter().sum();
    let incident_block = (res.incident.spring + res.incident.summer + res.incident.sky) * res.floor.area_m2();
    assert!(sum <= incident_block + 1e-6, "absorbed {sum} exceeds incident {incident_block}");
}

// ---------------------------------------------------------------------------
// Loop-level checks
// ---------------------------------------------------------------------------

/// Determinism across thread counts (the CPU half of the CPU/GPU check): one thread
/// and four threads give identical stand and tree rows.
#[test]
fn thread_count_gives_identical_rows() {
    let mut s1 = settings(LightKind::Open, 1);
    s1.options.threads = 1;
    let mut s4 = s1.clone();
    s4.options.threads = 4;
    let build = |s: &Settings| -> Stand {
        let t: Vec<Tree> = (0..8)
            .map(|i| make_tree(s, i as u32, Species::SugarMaple, 8.0 + 16.0 * (i % 4) as f64, 16.0 + 30.0 * (i / 4) as f64, 25.0))
            .collect();
        stand_with(s, t)
    };
    let mut a = build(&s1);
    let mut b = build(&s4);
    let model = Canopy { transmit: 0.4 };
    let ra = sim::run(&mut a, &s1, &model).expect("single thread");
    let rb = sim::run(&mut b, &s4, &model).expect("four threads");
    assert_eq!(ra.stand_rows, rb.stand_rows, "stand rows differ by thread count");
    assert_eq!(ra.tree_rows, rb.tree_rows, "tree rows differ by thread count");
}

// ---------------------------------------------------------------------------
// Known faults and out-of-scope items (ignored with a reason)
// ---------------------------------------------------------------------------

/// Self-thinning at high density: basal area should level off under a light cap. Not
/// run: density-dependent light needs R0 over 40 or more trees for 100 years, too
/// slow for a unit test in this build. See questions.
#[test]
#[ignore = "too slow for a unit test: R0 at high density for 100 years; see questions"]
fn high_density_then_self_thinning_levels_off() {
    let s = settings(LightKind::R0, 1);
    let trees: Vec<Tree> = (0..40)
        .map(|i| make_tree(&s, i as u32, Species::SugarMaple, 2.0 + 6.0 * (i % 8) as f64, 2.0 + 7.5 * (i / 8) as f64, 12.0))
        .collect();
    let mut stand = stand_with(&s, trees);
    let mut ba = Vec::new();
    run_years(&mut stand, &s, &R0, 100, |st, _| {
        let b: f64 = st.trees.iter().map(|t| PI * (t.dbh_cm / 200.0).powi(2)).sum();
        ba.push(b);
    });
    let tail = &ba[ba.len() - 20..];
    let hi = tail.iter().cloned().fold(f64::MIN, f64::max);
    let lo = tail.iter().cloned().fold(f64::MAX, f64::min);
    assert!(hi - lo < 0.1 * tail[0].max(1e-9), "basal area still moving at the end: {tail:?}");
}

/// Identical inputs on CPU and GPU (PLAN_V4 §8). ne-beta has no GPU engine, so there
/// is nothing to compare. See questions.
#[test]
#[ignore = "no GPU engine in ne-beta; see questions"]
fn identical_inputs_on_cpu_and_gpu() {
    panic!("no GPU engine in ne-beta");
}
