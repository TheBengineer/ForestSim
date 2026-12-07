//! Command-line runner: generates the default one-stand block and grows it, printing per-cycle
//! summaries. Output matches `python3 tools/ne_stand_sim.py` (year, TPA, BA, saw BA, QMD).

use ne_engine::constants::*;
use ne_engine::{generator, growth};

fn main() {
    let years: u32 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(50);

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
