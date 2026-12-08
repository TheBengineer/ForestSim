//! Command-line runner.
//!
//!   ne-engine [years]                              one default stand, per-cycle summary
//!   ne-engine batch N [years] [threads] [stands.csv] [trees.csv]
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("batch") => batch_cmd(&args[1..]),
        Some(s) => single(s.parse().unwrap_or(50)),
        None => single(50),
    }
}
