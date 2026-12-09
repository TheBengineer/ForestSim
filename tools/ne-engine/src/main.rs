//! Command-line runner.
//!
//!   ne-engine [years]                              one default stand, per-cycle summary
//!   ne-engine batch N [years] [threads] [stands.csv] [trees.csv] [flags] [paramfile]
//!   ne-engine probe [years] [paramfile]      seedling growth, year by year (three scenarios)
//!   ne-engine params                         list the tunable parameters (key, default, range, kind)
//!       paramfile: `name = value` lines (see src/params.rs); unset keys keep their defaults.
//!       N stands on a grid, grown in parallel.
//!       stands.csv: one row per stand per cycle (summary).
//!       trees.csv:  one row per tree per cycle (positions, DBH, height, crown), for animation.
//!       Without a trees.csv path, tree logging is off.
//!       6th argument: comma list of flags:
//!         `mortality`  flat FVS-NE-form mortality (placeholder MWT)
//!         `densdep`    density-dependent mortality (placeholder SDI limit); replaces `mortality`
//!         `vigor`      shade-driven vigor, decline, disease and snags (placeholder); replaces `densdep`
//!         `establish`  seedlings from seed rain, germinated by forest-floor light (placeholder)
//!         `pasture`    start with no trees (BA target 0); pair with `establish`
//!         `light` (flat), `sun` (shadows), `sphere` (ray-traced ellipsoid crowns), `wrap` (torus)
//!       Mortality, density, establishment and light are placeholders; see constants.

use ne_engine::constants::*;
use ne_engine::light::LightMode;
use ne_engine::{batch, generator, growth};
use std::time::Instant;

fn single(years: u32) {
    let mut trees = generator::generate(65.0, &MIX_DEFAULT);
    let rows = growth::run(&mut trees, SITE_INDEX_BASE, years);
    println!("site index {SITE_INDEX_BASE} ft (placeholder); light OFF; mortality OFF");
    println!(
        "{:>5} {:>7} {:>7} {:>7} {:>6} {:>8}",
        "year", "TPA", "BA", "saw BA", "QMD", "mean HT"
    );
    for r in &rows {
        println!(
            "{:>5} {:>7.1} {:>7.2} {:>7.2} {:>6.2} {:>8.1}",
            r.year, r.tpa, r.ba, r.saw_ba, r.qmd, r.mean_ht
        );
    }
}

fn batch_cmd(args: &[String]) {
    let n: usize = args.first().and_then(|s| s.parse().ok()).unwrap_or(100);
    let years: u32 = args.get(1).and_then(|s| s.parse().ok()).unwrap_or(50);
    let threads: usize = args
        .get(2)
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1));
    let stands_path = args.get(3).filter(|s| !s.is_empty());
    let trees_path = args.get(4).filter(|s| !s.is_empty());
    let flags: Vec<&str> = args.get(5).map(|s| s.split(',').collect()).unwrap_or_default();
    let mortality = flags.contains(&"mortality");
    let densdep = flags.contains(&"densdep");
    let vigor = flags.contains(&"vigor");
    let establish = flags.contains(&"establish");
    let pasture = flags.contains(&"pasture");
    let light = if flags.contains(&"sphere") {
        LightMode::Sphere
    } else if flags.contains(&"sun") {
        LightMode::Sun
    } else if flags.contains(&"light") {
        LightMode::Flat
    } else {
        LightMode::Off
    };
    let wrap = flags.contains(&"wrap");
    // optional 7th argument: a parameter file (name = value lines) for this run
    if let Some(path) = args.get(6).filter(|s| !s.is_empty()) {
        let text = std::fs::read_to_string(path).expect("read parameter file");
        let p = ne_engine::params::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        ne_engine::params::install(p).expect("parameters");
    }

    let mut specs = batch::grid(n);
    for sp in specs.iter_mut() {
        sp.mortality = mortality;
        sp.densdep = densdep;
        sp.vigor = vigor;
        sp.establish = establish;
        sp.light = light;
        sp.wrap = wrap;
        if pasture {
            sp.ba_target = 0.0;
        }
        // tuning runs use site index 60 (the model and probe basis), not the grid's 50-55
        if flags.contains(&"si60") {
            sp.site_index = 60.0;
        }
    }
    let t0 = Instant::now();
    let results = batch::run_batch(&specs, years, threads, trees_path.is_some());
    let secs = t0.elapsed().as_secs_f64();

    let stands_csv = batch::to_csv(&results);
    match stands_path {
        Some(path) => std::fs::write(path, &stands_csv).expect("write stands csv"),
        None => print!("{stands_csv}"),
    }
    // species.csv goes next to stands.csv: the viewer reads species names and forms from it.
    if let Some(path) = stands_path {
        let dir = std::path::Path::new(path).parent().unwrap_or(std::path::Path::new("."));
        std::fs::write(dir.join("species.csv"), ne_engine::constants::species_csv()).expect("write species csv");
    }
    if let Some(path) = trees_path {
        std::fs::write(path, batch::trees_to_csv(&results)).expect("write trees csv");
    }
    let tree_rows: usize = results.iter().map(|r| r.trees.len()).sum();
    eprintln!(
        "{} stands x {} years on {} threads, mortality {}, densdep {}, establish {}, pasture {}, in {:.3} s ({:.1} stand-years/s); tree rows logged: {}",
        n,
        years,
        threads,
        format!(
            "{}, light {:?}, wrap {}",
            if mortality { "ON (placeholder MWT)" } else { "off" },
            light,
            if wrap { "on" } else { "off" }
        ),
        if densdep { "ON" } else { "off" },
        if establish { "ON" } else { "off" },
        if pasture { "yes" } else { "no" },
        secs,
        (n as f64 * years as f64) / secs,
        tree_rows
    );
}

/// Year-by-year seedling growth, for grading the early curve. Three scenarios, one sugar maple
/// seedling each: `open` (no trees around it), `stand_open` (in a stand of 130 trees at 12 in
/// DBH, so the basal-area modifier applies, full light) and `stand_shade` (same stand, light 0.155).
/// Output: CSV scenario,year,height_ft,dbh_in. Years default to 12. Optional 2nd argument: parameter file.
fn probe_cmd(args: &[String]) {
    use ne_engine::{growth, Tree};
    let years: u32 = args.first().and_then(|s| s.parse().ok()).unwrap_or(12);
    // optional 2nd argument: a parameter file, as for batch
    if let Some(path) = args.get(1).filter(|s| !s.is_empty()) {
        let text = std::fs::read_to_string(path).expect("read parameter file");
        let p = ne_engine::params::parse(&text).unwrap_or_else(|e| panic!("{path}: {e}"));
        ne_engine::params::install(p).expect("parameters");
    }
    let seedling = || Tree {
        id: 0, species: 0, dbh: ne_engine::params::active().seedling_dbh_in, height: ne_engine::params::active().seedling_ht_ft, cr: None, fcw: None,
        x: 0.0, y: 0.0, vigor: 1.0, born: 0,
    };
    let big = |k: usize| Tree {
        id: k + 1, species: 0, dbh: 12.0, height: 60.0, cr: None, fcw: None,
        x: 0.0, y: 0.0, vigor: 1.0, born: 0,
    };
    println!("scenario,year,height_ft,dbh_in");
    for (name, n_big, light) in [("open", 0usize, 1.0f64), ("stand_open", 130, 1.0), ("stand_shade", 130, 0.155)] {
        let mut trees = vec![seedling()];
        trees.extend((0..n_big).map(big));
        for y in 0..=years {
            println!("{},{},{:.4},{:.4}", name, y, trees[0].height, trees[0].dbh);
            if y < years {
                let mut m = vec![1.0f64; trees.len()];
                m[0] = ne_engine::light::growth_multiplier(0, light);
                growth::cycle_growth(&mut trees, SITE_INDEX_BASE, 1, Some(&m));
            }
        }
    }
}

/// The tunable parameters: key, lower and upper bound for a design, kind (Sourced or Placeholder).
fn params_cmd() {
    println!("key,default,lo,hi,kind");
    let d = ne_engine::params::Params::default();
    for (k, lo, hi, kind) in ne_engine::params::TUNABLE {
        println!("{},{},{},{},{:?}", k, d.get(k).unwrap_or(f64::NAN), lo, hi, kind);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("batch") => batch_cmd(&args[1..]),
        Some("probe") => probe_cmd(&args[1..]),
        Some("params") => params_cmd(),
        Some(s) => single(s.parse().unwrap_or(50)),
        None => single(50),
    }
}
