//! Parity with the Python reference (`docs/notes/python-simulator-retired.md`) for the default one-stand run.
//! Golden values are full-precision output from the Python reference (50 years, SI 60, light
//! and mortality off). Tolerance is 1e-4 ft2/ac, which covers floating-point differences in
//! pow/exp between the two languages.

use ne_engine::constants::*;
use ne_engine::{generator, growth};

/// The Python reference has no red oak: this is the original 8-species mix with oak at 0.
const PY_MIX: [f64; N_SPECIES] = [0.35, 0.15, 0.15, 0.10, 0.05, 0.10, 0.05, 0.05, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];

const GOLDEN_BA: [(u32, f64); 6] = [
    (0, 64.74953462639999),
    (10, 78.14426168353744),
    (20, 91.99898486037344),
    (30, 106.50518108572574),
    (40, 121.62071371865586),
    (50, 137.38077074646824),
];

#[test]
fn generator_matches_python_counts_and_ba() {
    // The Python block was 10 acres (1583 stems, BA 64.75 at year 0). At 1 acre the whole-tree
    // rounding is coarser: the largest classes have well under one stem per acre, so the BA
    // lands below the 65 target. This test pins the 1-acre values.
    let trees = generator::generate(65.0, &PY_MIX);
    assert_eq!(trees.len(), (1583.0 * ACRES / 10.0).round() as usize, "block stem count");
    let s = growth::summary(&trees, 0);
    assert!((s.tpa - trees.len() as f64 / ACRES).abs() < 1e-9, "TPA {}", s.tpa);
    assert!((s.ba - 59.144845976000035).abs() < 1e-4, "year-0 BA {}", s.ba);
}

#[test]
#[ignore = "engine growth is sun-only now (no BAL term); the Python reference still uses BAL, so the golden values no longer apply"]
fn fifty_year_basal_area_matches_python() {
    let mut trees = generator::generate(65.0, &PY_MIX);
    let rows = growth::run(&mut trees, SITE_INDEX_BASE, 50);
    for (year, want) in GOLDEN_BA {
        let got = rows.iter().find(|r| r.year == year).expect("year present").ba;
        assert!(
            (got - want).abs() < 1e-4,
            "year {year}: rust {got} vs python {want}"
        );
    }
}

#[test]
fn no_diameter_decreases_in_first_cycle() {
    let mut trees = generator::generate(65.0, &PY_MIX);
    let before: Vec<f64> = trees.iter().map(|t| t.dbh).collect();
    growth::cycle_growth(&mut trees, SITE_INDEX_BASE, 10, None);
    for (t, d0) in trees.iter().zip(before) {
        assert!(t.dbh >= d0, "DBH shrank: {} -> {}", d0, t.dbh);
    }
}
