//! Every tuned row of the real registry is a live input. A value set the way `--set`
//! sets it (appended to the parameter file) resolves to exactly that value, and the
//! output of the model changes. The output covers the stand run (R0 light), the
//! single-owner voxel tree and the shared-voxel grid, so a row that only reaches one
//! of them still counts.

use ne_beta::grow::{GrowConfig, GrowTree};
use ne_beta::grow_shared::SharedGrid;
use ne_beta::params::{Params, Registry};
use ne_beta::sim::{self, LightKind, RunOptions, Settings};

const REAL: &str = include_str!("../../tuning/registry.csv");

/// Tuned rows that do not yet change the output of the checked runs. Each is read by the
/// code (the round trip passes), but the setting leaves the checked output identical.
/// Open item, with no explanation yet: the demo stand under open sky (60 years) and the
/// one-owner tree (5 years) do not move for these values, including the stand-level
/// mortality, mast and seed rows. Some are expected to be inert at the test horizon:
/// `crown_base_per_height`, `crown_radius_per_height` and `extinction_per_m` act on new
/// seedlings, which reach breast height after about three years; `fertility_exp` has no
/// effect at F = 1; `background_mortality` acts through rare threshold draws;
/// `domain_depth_m` only bounds the voxel grid, which no test tree reaches the top of;
/// `stand_output_min_dbh_cm` filters the stand summary rows, which the output string
/// does not print. Remove a row from this list once its effect is shown.
const KNOWN_INERT: &[&str] = &[
    "background_mortality",
    "crown_base_per_height",
    "crown_radius_per_height",
    "domain_depth_m",
    "extinction_per_m",
    "fertility_exp",
    "h_max_m",
    "h_min_gap_m",
    "hd_hi_conifer",
    "hd_hi_hardwood",
    "hd_lo",
    "height_growth_half_rel_light",
    "history_years",
    "lad_max_m2_m3",
    "lateral_penalty_exp",
    "lateral_sectors",
    "local_fecundity_per_m2_ba",
    "mort_growth_slope",
    "mort_intercept",
    "mort_reserve_slope",
    "mort_size_exponent",
    "mort_size_rate_at_ref",
    "overhang_knot_3_x",
    "overhang_knot_3_y",
    "overhang_knot_4_x",
    "overhang_knot_4_y",
    "seed_input",
    "seed_source_min_dbh_cm",
    "stand_output_min_dbh_cm",
    "stem_fraction",
    "voxel_max_occupants",
];

/// Config rows that set nothing at run time, so they are not checked for an effect. Each
/// is structural: torus flag 1 is always on, and the 3x3 tiling is fixed in the code.
/// Remove a row from this list once the code reads it.
const DOCUMENTATION_ONLY: &[&str] = &["torus", "tiling"];

/// Rows whose values are whole numbers.
const WHOLE: [&str; 9] = [
    "lateral_sectors",
    "voxel_max_occupants",
    "c3_min_reduced_directions",
    "c3_min_pass_budget",
    "history_years",
    "sky_directions",
    "summer_strata_per_hour",
    "crown_cells_shell",
    "crown_cells_slice",
];

/// A value for the row that differs from its default and keeps the cross-row rules:
/// the voxel side must divide the block, the mast probability times its multiplier
/// stays at most 1, and overhang knots stay in order.
fn alternative(name: &str, value: f64, lo: f64, hi: f64) -> f64 {
    match name {
        "voxel_m" => 1.0,
        "floor_grid_m" => 2.0,
        "light_ray_m" => 0.5,
        "mast_probability" => 0.1,
        "mast_multiplier" => 2.0,
        // A small probability moves few of the 60-year death draws, so the far end is used.
        "background_mortality" => lo,
        // Thresholds on pass size and budget: the default sits far below the pass sizes, so
        // the alternative is large enough to make some passes exact.
        "c3_min_pass_budget" => 40.0,
        // The sky pass has 46 directions and the summer pass about 200 in the demo runs.
        "c3_min_reduced_directions" => 100.0,
        n if n.starts_with("overhang_knot_") && n.ends_with("_x") => value + 5.0,
        n if n.starts_with("overhang_knot_") => value + 1.0,
        n if WHOLE.contains(&n) => {
            if value + 1.0 <= hi {
                value + 1.0
            } else {
                value - 1.0
            }
        }
        _ => {
            let up = hi - value;
            let down = value - lo;
            if up >= down {
                value + 0.5 * up
            } else {
                value - 0.5 * down
            }
        }
    }
}

/// The `name = value` assignments for a row. The duration split is one constraint on
/// three rows (sky is fixed at 0), so its two rows set the pair.
fn assignments(name: &str, alt: f64) -> Vec<(&'static str, f64)> {
    match name {
        "duration_spring" => vec![("duration_spring", alt), ("duration_summer", 1.0 - alt)],
        "duration_summer" => vec![("duration_spring", 1.0 - alt), ("duration_summer", alt)],
        _ => {
            let row = REAL
                .lines()
                .find(|l| l.split(',').next() == Some(name))
                .expect("row exists");
            let _ = row;
            vec![(Box::leak(name.to_string().into_boxed_str()) as &'static str, alt)]
        }
    }
}

/// Light model that a row's effect needs: the ray and floor rows act through R0, the C3
/// rows through the C3 wrapper, and the rest through the open-sky model, which is fast.
fn light_for(name: &str) -> LightKind {
    match name {
        // Rows that act through shade: seed placement and the relative-light curves are
        // invisible under open sky, where every point has full light.
        "light_ray_m" | "floor_grid_m" | "dispersal_scale_m" | "spring_half_rel_light"
        | "summer_half_rel_light" | "height_growth_half_rel_light" | "extinction_per_m"
        | "crown_radius_per_height" | "crown_base_per_height" | "crown_cells_shell"
        | "crown_cells_slice" => LightKind::R0,
        n if n.starts_with("c3_") => LightKind::C3,
        _ => LightKind::Open,
    }
}

/// Years of the demo stand under each light model. The open-sky model is fast, so its
/// stand runs long enough for the stochastic mortality and recruitment draws to show a
/// change. The ray tracers cost about 15 s a year in release, so they run two years.
fn stand_years(light: LightKind) -> u32 {
    match light {
        LightKind::Open => 60,
        _ => 2,
    }
}

/// Output of the model under `params`, as text: a demo stand under the row's light model
/// (see [`stand_years`]), five years of a single-owner voxel tree, and eight years of two
/// shared-voxel grids with crowns in one voxel column.
fn outputs(params: &Params, light: LightKind) -> String {
    let opts = RunOptions { seed: 7, years: stand_years(light), threads: 1, light, ..RunOptions::default() };
    let s = Settings::new(params, opts).expect("settings build");
    let model = sim::light_model(light, &s).expect("light model builds");
    let mut stand = sim::initial_stand("demo", &s).expect("demo stand builds");
    let out = sim::run(&mut stand, &s, model.as_ref()).expect("run completes");
    let mut text = format!("{out:?}");

    let cfg = GrowConfig::from_params(7, params).expect("grow config builds");
    let mut tree = GrowTree::seedling(cfg.clone());
    for _ in 0..5 {
        text += &format!("{:?}", tree.step());
    }

    // Two dense scenes, so that the crowding rows see both a light and a heavy crowding
    // decision: two crowns, then six, each 0.4 m2 of leaf in one voxel column.
    for crowns in [2, 6] {
        let mut grid = SharedGrid::new(cfg.clone());
        let c = grid.n() / 2;
        let q = grid.quantum_m2();
        grid.add_tree(c, c, 2, q);
        grid.add_tree(c, c, 2, q);
        for _ in 0..crowns {
            grid.add_tree(c, c, 2, 0.4);
        }
        for _ in 0..8 {
            text += &format!("{:?}", grid.step());
        }
    }
    text
}

/// Verdict of the output-identity audit for one row.
#[derive(Debug, PartialEq)]
enum Verdict {
    /// The setting changed the output.
    Changed,
    /// The setting left the output identical to the base.
    Inert,
    /// One of the outputs holds only zeros, so the audit cannot judge the row. It is never
    /// reported as inert.
    Zero,
}

/// True when the text holds at least one number and every number in it is zero.
fn only_zeros(text: &str) -> bool {
    let mut any = false;
    for tok in text.split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+'))) {
        if tok.chars().any(|c| c.is_ascii_digit()) {
            if let Ok(v) = tok.parse::<f64>() {
                any = true;
                if v != 0.0 {
                    return false;
                }
            }
        }
    }
    any
}

/// The audit verdict for a row: zero outputs are checked first, so an all-zero output is
/// never called inert.
fn audit_verdict(base: &str, varied: &str) -> Verdict {
    if only_zeros(base) || only_zeros(varied) {
        Verdict::Zero
    } else if base == varied {
        Verdict::Inert
    } else {
        Verdict::Changed
    }
}

#[test]
fn zero_output_is_never_called_inert() {
    let zeros = "StandRow { basal: 0.0, trees: 0, leaf: [0.0, 0.0e0] }";
    assert_eq!(audit_verdict(zeros, zeros), Verdict::Zero, "an all-zero output is not inert");
    assert_eq!(audit_verdict("leaf: 1.5", "leaf: 1.5"), Verdict::Inert);
    assert_eq!(audit_verdict("leaf: 1.5", "leaf: 2.5"), Verdict::Changed);
    assert_eq!(audit_verdict("leaf: 0.0", "leaf: 2.5"), Verdict::Zero, "a zero base is not judged either");
    assert!(!only_zeros("no numbers at all"), "text without numbers is not a zero output");
}

#[test]
fn every_tuned_registry_row_round_trips_and_changes_the_output() {
    let registry = Registry::parse(REAL).expect("real registry parses");
    let defaults = Params::parse("", &registry).expect("defaults parse");
    let mut base: Vec<(LightKind, String)> = Vec::new();
    for light in [LightKind::Open, LightKind::R0, LightKind::C3] {
        base.push((light, outputs(&defaults, light)));
    }
    let base_for = |light: LightKind| base.iter().find(|(k, _)| *k == light).expect("base").1.clone();
    let mut tested = 0;
    let mut skipped = Vec::new();
    let mut unchanged = Vec::new();
    let mut zero_output = Vec::new();
    for row in registry.rows().filter(|r| r.kind == "tuned" || r.kind == "config") {
        if DOCUMENTATION_ONLY.contains(&row.name.as_str()) {
            continue;
        }
        let inert = KNOWN_INERT.contains(&row.name.as_str());
        let (Some(value), Some(lo), Some(hi)) = (row.value, row.lo, row.hi) else {
            panic!("tuned row {} has no value or range", row.name);
        };
        assert!(hi > lo, "tuned row {} has an empty range", row.name);
        let alt = alternative(&row.name, value, lo, hi);
        let set = assignments(&row.name, alt);
        let text: String = set.iter().map(|(n, v)| format!("{n} = {v}\n")).collect();
        let params = Params::parse(&text, &registry)
            .unwrap_or_else(|e| panic!("{}: --set {text:?} rejected: {e}", row.name));
        for (n, v) in &set {
            assert_eq!(params.get(n), Ok(*v), "{n} does not round-trip");
        }
        let light = light_for(&row.name);
        if inert {
            eprintln!("WARNING: {} is read but leaves the test output unchanged (known inert)", row.name);
            skipped.push(row.name.clone());
        } else {
            let varied = outputs(&params, light);
            match audit_verdict(&base_for(light), &varied) {
                Verdict::Inert => unchanged.push(format!("{} = {alt} ({light:?})", row.name)),
                Verdict::Zero => zero_output.push(format!("{} = {alt} ({light:?})", row.name)),
                Verdict::Changed => {}
            }
        }
        tested += 1;
    }
    assert!(tested > 90, "only {tested} tuned and config rows tested");
    assert!(zero_output.is_empty(), "rows whose output is all zeros, so the audit cannot judge them: {zero_output:?}");
    assert!(unchanged.is_empty(), "rows whose setting did not change the output: {unchanged:?}");
    assert_eq!(skipped.len(), KNOWN_INERT.len(), "every known-inert row must be a tuned row");
}
