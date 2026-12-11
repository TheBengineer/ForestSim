//! Output and manifest schema (T05).
//!
//! Engine values are SI. This module is the only place that converts to
//! imperial units. Files:
//! - `stand_annual.csv`: one row per year (see [`STAND_COLUMNS`]).
//! - `trees_annual.csv`: one row per tree per year (see [`TREE_COLUMNS`]).
//! - `seedlings_annual.csv`: one row per year, seedling deaths and establishment (see
//!   [`SEEDLINGS_COLUMNS`]).
//! - `manifest.json`: run configuration; its canonical text is hashed with
//!   FNV-1a-64 to give the run identity.
//!
//! Numbers are written with fixed 6-decimal precision so output is byte-stable.

use crate::recruit::RecruitReport;
use crate::species::Species;

/// Stand-level DBH threshold for the "5 in and up" summaries (BA5, QMD5, TPA5, HT5), cm.
pub const DBH_MIN_STAND_CM: f64 = 12.7;

const M2_PER_HA_TO_FT2_PER_AC: f64 = 10.763_910_416_7 / 2.471_053_814_7;
const PER_HA_TO_PER_AC: f64 = 1.0 / 2.471_053_814_7;
const M_TO_FT: f64 = 3.280_839_895;
const M2_TO_FT2: f64 = 10.763_910_416_7;
const CM_TO_IN: f64 = 1.0 / 2.54;
/// 1 g C per m² expressed as lb C per acre.
const G_C_M2_TO_LB_C_AC: f64 = 4_046.856_422_4 / 453.592_37;
/// Manifest schema version written as the first canonical field.
pub const MANIFEST_SCHEMA: u32 = 1;

/// Columns of `stand_annual.csv`, in order. Imperial units are in the names.
pub const STAND_COLUMNS: [&str; 18] = [
    "year",
    "stand_id",
    "seed",
    "ba5_ft2_ac",
    "qmd5_in",
    "tpa5_ac",
    "ht5_ft",
    "saw_ft2_ac",
    "lai",
    "gpp_lbc_ac_yr",
    "npp_lbc_ac_yr",
    "dead_starve_ac",
    "dead_background_ac",
    "dead_size_ac",
    "tpa_all_ac",
    "seedlings_ac",
    "ba_all_ft2_ac",
    "qmd_all_in",
];

/// Meaning of `seedlings_ac` in `stand_annual.csv`, as a manifest field note for the run's own
/// stand DBH threshold (`stand_output_min_dbh_cm`, default [`DBH_MIN_STAND_CM`]). The column
/// name is fixed by the schema. Its value counts every seedling plus every tree below that
/// threshold, per acre. It is not seedlings alone.
pub fn seedlings_ac_note(min_dbh_cm: f64) -> String {
    format!(
        "seedlings_ac in stand_annual.csv = (seedlings + trees under {min_dbh_cm:.2} cm ({:.2} in) DBH) per acre; \
         the threshold is the run's stand_output_min_dbh_cm (see set_values if it was overridden); \
         the name is kept for schema stability and does not mean seedlings only; \
         seedlings alone are in seedlings_annual.csv",
        min_dbh_cm / 2.54
    )
}

/// Meaning of the seedling counts in `seedlings_annual.csv`, as a manifest field note.
pub const SEEDLINGS_ANNUAL_NOTE: &str = "seedlings_annual.csv: seedlings_arrived = seeds that germinated this year; \
     seedlings_died = seedlings that died on this year's light; \
     seedlings_established = seedlings that reached tree height this year and became trees (handover); \
     counts for the whole block, not per acre";

/// Columns of `seedlings_annual.csv`, in order. One row per simulated year.
pub const SEEDLINGS_COLUMNS: [&str; 4] = ["year", "seedlings_arrived", "seedlings_died", "seedlings_established"];

/// Columns of `trees_annual.csv`, in order.
pub const TREE_COLUMNS: [&str; 16] = [
    "year",
    "tree_id",
    "species",
    "x_ft",
    "y_ft",
    "dbh_in",
    "ht_ft",
    "crown_base_ft",
    "crown_radius_ft",
    "leaf_area_ft2",
    "absorbed_spring_mol",
    "absorbed_summer_mol",
    "absorbed_sky_mol",
    "npp_lbc",
    "reserve_lbc",
    "mortality_cause",
];

/// Cause of death recorded for a tree in a year.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MortalityCause {
    /// Survived the year.
    None,
    /// Carbon starvation (`λ_starve`).
    Starvation,
    /// Background hazard (`λ_bg`).
    Background,
    /// Size-dependent hazard (`λ_size`).
    Size,
}

impl MortalityCause {
    /// Code written to `trees_annual.csv`.
    pub fn code(self) -> &'static str {
        match self {
            MortalityCause::None => "none",
            MortalityCause::Starvation => "starvation",
            MortalityCause::Background => "background",
            MortalityCause::Size => "size",
        }
    }
}

/// Stand summary for one year, SI units.
#[derive(Clone, Debug, PartialEq)]
pub struct StandAnnual {
    pub year: i32,
    /// Stand identifier within a batch.
    pub stand_id: u32,
    /// Run seed (root of the RNG streams).
    pub seed: u64,
    /// Basal area of trees with DBH ≥ [`DBH_MIN_STAND_CM`], m² per ha.
    pub ba5_m2_ha: f64,
    /// Quadratic mean diameter of the same trees, cm.
    pub qmd5_cm: f64,
    /// Trees per ha with DBH ≥ [`DBH_MIN_STAND_CM`].
    pub tpa5_per_ha: f64,
    /// Mean height of the same trees, m.
    pub ht5_m: f64,
    /// Basal area of sawtimber trees (per-species threshold, `Species::saw_dbh_min_cm`), m² per ha.
    pub saw_ba_m2_ha: f64,
    /// Leaf area index, m² leaf per m² ground.
    pub lai: f64,
    /// Gross primary production, g C per m² per year.
    pub gpp_g_c_m2_yr: f64,
    /// Net primary production, g C per m² per year.
    pub npp_g_c_m2_yr: f64,
    /// Starvation deaths, trees per ha this year.
    pub dead_starve_per_ha: f64,
    /// Background deaths, trees per ha this year.
    pub dead_background_per_ha: f64,
    /// Size-related deaths, trees per ha this year.
    pub dead_size_per_ha: f64,
    /// E1 target: all stems per ha, seedlings included.
    pub tpa_all_per_ha: f64,
    /// Seedlings per ha (stems below the 5 in tree threshold).
    pub seedlings_per_ha: f64,
    /// Basal area of all stems, m² per ha.
    pub ba_all_m2_ha: f64,
    /// Quadratic mean diameter of all stems, cm.
    pub qmd_all_cm: f64,
}

/// Tree record for one year, SI units.
#[derive(Clone, Debug, PartialEq)]
pub struct TreeAnnual {
    pub year: i32,
    pub tree_id: u32,
    pub species: Species,
    /// Stem base, m.
    pub x_m: f64,
    pub y_m: f64,
    /// DBH, cm.
    pub dbh_cm: f64,
    /// Height, m.
    pub ht_m: f64,
    /// Crown base height, m.
    pub crown_base_m: f64,
    /// Crown radius, m.
    pub crown_radius_m: f64,
    /// Leaf area, m².
    pub leaf_area_m2: f64,
    /// Absorbed light per pass, FSE m² per year.
    pub absorbed_spring_mol: f64,
    pub absorbed_summer_mol: f64,
    pub absorbed_sky_mol: f64,
    /// Net carbon this year, g C.
    pub npp_g_c: f64,
    /// Reserve at year end, g C.
    pub reserve_g_c: f64,
    pub cause: MortalityCause,
}

/// Header line of `stand_annual.csv`.
pub fn stand_header() -> String {
    STAND_COLUMNS.join(",")
}

/// One `stand_annual.csv` row (imperial units).
pub fn stand_row(s: &StandAnnual) -> String {
    let f = |v: f64| format!("{:.6}", v);
    [
        s.year.to_string(),
        s.stand_id.to_string(),
        s.seed.to_string(),
        f(s.ba5_m2_ha * M2_PER_HA_TO_FT2_PER_AC),
        f(s.qmd5_cm * CM_TO_IN),
        f(s.tpa5_per_ha * PER_HA_TO_PER_AC),
        f(s.ht5_m * M_TO_FT),
        f(s.saw_ba_m2_ha * M2_PER_HA_TO_FT2_PER_AC),
        f(s.lai),
        f(s.gpp_g_c_m2_yr * G_C_M2_TO_LB_C_AC),
        f(s.npp_g_c_m2_yr * G_C_M2_TO_LB_C_AC),
        f(s.dead_starve_per_ha * PER_HA_TO_PER_AC),
        f(s.dead_background_per_ha * PER_HA_TO_PER_AC),
        f(s.dead_size_per_ha * PER_HA_TO_PER_AC),
        f(s.tpa_all_per_ha * PER_HA_TO_PER_AC),
        f(s.seedlings_per_ha * PER_HA_TO_PER_AC),
        f(s.ba_all_m2_ha * M2_PER_HA_TO_FT2_PER_AC),
        f(s.qmd_all_cm * CM_TO_IN),
    ]
    .join(",")
}

/// The viewer's summary numbers, imperial, as
/// `[tpa5, ba5, qmd5, saw, mean height, tpa_all, ba_all, qmd_all]`: trees per acre (5 in and up),
/// basal area ft²/ac (5 in and up), QMD in (5 in and up), sawtimber basal area ft²/ac, mean height
/// ft (5 in and up), then the same for every live tree and seedling: trees per acre counting
/// seedlings, basal area of trees of any size, QMD of trees of any size. The same columns and
/// conversions as [`stand_row`].
pub fn summary_imperial(s: &StandAnnual) -> [f64; 8] {
    [
        s.tpa5_per_ha * PER_HA_TO_PER_AC,
        s.ba5_m2_ha * M2_PER_HA_TO_FT2_PER_AC,
        s.qmd5_cm * CM_TO_IN,
        s.saw_ba_m2_ha * M2_PER_HA_TO_FT2_PER_AC,
        s.ht5_m * M_TO_FT,
        s.tpa_all_per_ha * PER_HA_TO_PER_AC,
        s.ba_all_m2_ha * M2_PER_HA_TO_FT2_PER_AC,
        s.qmd_all_cm * CM_TO_IN,
    ]
}

/// Header line of `seedlings_annual.csv`.
pub fn seedlings_header() -> String {
    SEEDLINGS_COLUMNS.join(",")
}

/// One `seedlings_annual.csv` row: the year's recruitment counts (block totals, not per area).
pub fn seedlings_row(year: i32, r: &RecruitReport) -> String {
    [
        year.to_string(),
        r.seeds_arrived.to_string(),
        r.seedlings_died.to_string(),
        r.trees_created.to_string(),
    ]
    .join(",")
}

/// Header line of `trees_annual.csv`.
pub fn tree_header() -> String {
    TREE_COLUMNS.join(",")
}

/// One `trees_annual.csv` row. Lengths and leaf area are imperial; the absorbed
/// light columns are mol PAR per pass, written unconverted (light has no imperial unit).
pub fn tree_row(t: &TreeAnnual) -> String {
    let f = |v: f64| format!("{:.6}", v);
    const G_C_TO_LB_C: f64 = 1.0 / 453.592_37;
    [
        t.year.to_string(),
        t.tree_id.to_string(),
        t.species.code().to_string(),
        f(t.x_m * M_TO_FT),
        f(t.y_m * M_TO_FT),
        f(t.dbh_cm * CM_TO_IN),
        f(t.ht_m * M_TO_FT),
        f(t.crown_base_m * M_TO_FT),
        f(t.crown_radius_m * M_TO_FT),
        f(t.leaf_area_m2 * M2_TO_FT2),
        f(t.absorbed_spring_mol),
        f(t.absorbed_summer_mol),
        f(t.absorbed_sky_mol),
        f(t.npp_g_c * G_C_TO_LB_C),
        f(t.reserve_g_c * G_C_TO_LB_C),
        t.cause.code().to_string(),
    ]
    .join(",")
}

/// FNV-1a 64-bit hash of a byte slice.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = OFFSET;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(PRIME);
    }
    h
}

/// A hash as 16 lowercase hex digits.
pub fn fnv_hex(h: u64) -> String {
    format!("{h:016x}")
}

/// Run manifest. Every field is written in [`Manifest::canonical_text`] order.
///
/// `threads` is written to `manifest.json` but left out of the hash, because
/// output must be byte-identical for any thread count (BUILD_PLAN T26), so the
/// same run must keep one identity across thread counts.
#[derive(Clone, Debug, PartialEq)]
pub struct Manifest {
    /// Hex of the resolved parameter file ([`crate::params::Params::hash_hex`]).
    pub params_hash: String,
    /// Hex of the registry file hash ([`crate::params::Registry::version`]).
    pub registry_version: String,
    /// Git commit of the build, or `unknown`.
    pub git_commit: String,
    /// `debug` or `release`.
    pub build_profile: String,
    /// Site constants, canonical text (e.g. `lat=44;F=1;diffuse=0.3;side=60;torus=1`).
    pub site: String,
    /// Initial stand source, e.g. a file name plus its hash.
    pub initial_stand: String,
    /// Species configuration, e.g. the species code list and crown shapes.
    pub species_config: String,
    /// Simulated years.
    pub years: u32,
    /// Time step, e.g. `annual`.
    pub step: String,
    /// Floor grid resolution, m.
    pub resolution_m: f64,
    /// Tiling, e.g. `3x3`.
    pub tiling: String,
    /// Sun direction config, e.g. `summer=200;spring=2;rotation=none`.
    pub sun_config: String,
    /// Sky direction config, e.g. `n=46;rotation=annual`.
    pub sky_config: String,
    /// Run seed.
    pub seed: u64,
    /// Worker threads (not part of the hash).
    pub threads: u32,
    /// Applied `--set` pairs as `name=value;...` in the order given (not part of the hash;
    /// `params_hash` already covers their values).
    pub set_values: String,
    /// Stand DBH threshold used for `stand_annual.csv` (`stand_output_min_dbh_cm`, cm). Only
    /// used for the `seedlings_ac` field note (not part of the hash).
    pub stand_min_dbh_cm: f64,
}

impl Manifest {
    /// Canonical hashed fields, in fixed order, as `key=value` lines.
    /// Excludes `threads`.
    pub fn canonical_text(&self) -> String {
        let fields: [(&str, String); 15] = [
            ("schema", MANIFEST_SCHEMA.to_string()),
            ("params_hash", self.params_hash.clone()),
            ("registry_version", self.registry_version.clone()),
            ("git_commit", self.git_commit.clone()),
            ("build_profile", self.build_profile.clone()),
            ("site", self.site.clone()),
            ("initial_stand", self.initial_stand.clone()),
            ("species_config", self.species_config.clone()),
            ("years", self.years.to_string()),
            ("step", self.step.clone()),
            ("resolution_m", format!("{}", self.resolution_m)),
            ("tiling", self.tiling.clone()),
            ("sun_config", self.sun_config.clone()),
            ("sky_config", self.sky_config.clone()),
            ("seed", self.seed.to_string()),
        ];
        let mut s = String::new();
        for (k, v) in &fields {
            s.push_str(k);
            s.push('=');
            s.push_str(v);
            s.push('\n');
        }
        s
    }

    /// FNV-1a-64 of [`Manifest::canonical_text`], as 16 lowercase hex digits.
    pub fn hash_hex(&self) -> String {
        fnv_hex(fnv1a64(self.canonical_text().as_bytes()))
    }

    /// `manifest.json` text: the hashed fields plus `threads`, the field notes and `manifest_hash`.
    /// Two-space indent, keys in canonical order, trailing newline.
    pub fn to_json(&self) -> String {
        let mut pairs: Vec<(String, String)> = Vec::new();
        for line in self.canonical_text().lines() {
            let (k, v) = line.split_once('=').expect("canonical line has '='");
            let numeric = matches!(k, "schema" | "years" | "seed" | "resolution_m");
            let quoted = if numeric {
                v.to_string()
            } else {
                json_string(v)
            };
            pairs.push((k.to_string(), quoted));
        }
        pairs.push(("threads".into(), self.threads.to_string()));
        pairs.push(("set_values".into(), json_string(&self.set_values)));
        // Field notes explain output columns. They are not hashed, like `threads`.
        pairs.push(("field_note_seedlings_ac".into(), json_string(&seedlings_ac_note(self.stand_min_dbh_cm))));
        pairs.push(("field_note_seedlings_annual".into(), json_string(SEEDLINGS_ANNUAL_NOTE)));
        pairs.push(("manifest_hash".into(), json_string(&self.hash_hex())));
        let body: Vec<String> = pairs
            .iter()
            .map(|(k, v)| format!("  {}: {}", json_string(k), v))
            .collect();
        format!("{{\n{}\n}}\n", body.join(",\n"))
    }
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn golden_manifest() -> Manifest {
        Manifest {
            params_hash: "0123456789abcdef".into(),
            registry_version: "fedcba9876543210".into(),
            git_commit: "unknown".into(),
            build_profile: "release".into(),
            site: "lat=44;F=1;diffuse=0.3;side=60;torus=1".into(),
            initial_stand: "pasture;n=0".into(),
            species_config: "sugar_maple,eastern_hemlock".into(),
            years: 230,
            step: "annual".into(),
            resolution_m: 1.0,
            tiling: "3x3".into(),
            sun_config: "summer=200;spring=2".into(),
            sky_config: "n=46;rotation=annual".into(),
            seed: 42,
            threads: 32,
            set_values: String::new(),
            stand_min_dbh_cm: DBH_MIN_STAND_CM,
        }
    }

    #[test]
    fn fnv_known_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv_hex(fnv1a64(b"a")), "af63dc4c8601ec8c");
    }

    #[test]
    fn same_manifest_gives_same_hash() {
        assert_eq!(golden_manifest().hash_hex(), golden_manifest().hash_hex());
    }

    #[test]
    fn threads_do_not_change_hash_but_seed_does() {
        let a = golden_manifest();
        let mut b = golden_manifest();
        b.threads = 1;
        assert_eq!(a.hash_hex(), b.hash_hex());
        b.seed = 43;
        assert_ne!(a.hash_hex(), b.hash_hex());
    }

    #[test]
    fn seedlings_file_header_and_row() {
        let r = RecruitReport { seeds_arrived: 12, seedlings_died: 3, trees_created: 1, ..Default::default() };
        assert_eq!(seedlings_header(), "year,seedlings_arrived,seedlings_died,seedlings_established");
        assert_eq!(seedlings_row(2007, &r), "2007,12,3,1");
        assert_eq!(seedlings_header().split(',').count(), SEEDLINGS_COLUMNS.len());
    }

    #[test]
    fn field_notes_are_in_json_but_not_in_the_hash() {
        let m = golden_manifest();
        let json = m.to_json();
        assert!(json.contains("\"field_note_seedlings_ac\""));
        assert!(json.contains("\"field_note_seedlings_annual\""));
        assert!(json.contains("does not mean seedlings only"));
        assert!(json.contains("under 12.70 cm (5.00 in)"));
        assert!(!m.canonical_text().contains("field_note"));
        assert_eq!(m.hash_hex(), GOLDEN_HASH);
    }

    #[test]
    fn seedlings_note_follows_the_run_threshold() {
        let mut m = golden_manifest();
        m.stand_min_dbh_cm = 20.0;
        let json = m.to_json();
        assert!(json.contains("under 20.00 cm (7.87 in) DBH"));
        assert!(!json.contains("under 12.70 cm"));
        assert!(json.contains("stand_output_min_dbh_cm"));
        // The threshold is a field note only: the hash does not move.
        assert_eq!(m.hash_hex(), GOLDEN_HASH);
    }

    #[test]
    fn golden_canonical_text_and_hash() {
        let m = golden_manifest();
        assert_eq!(m.canonical_text(), include_str!("../tests/fixtures/manifest_golden.txt"));
        assert_eq!(m.hash_hex(), GOLDEN_HASH);
    }

    /// FNV-1a-64 of `tests/fixtures/manifest_golden.txt` (checked with an independent Python run).
    const GOLDEN_HASH: &str = "ce768d0d3954b6c1";

    #[test]
    fn unit_conversions() {
        // 1 m²/ha = 4.356 ft²/ac; 1 cm = 0.3937 in; 1 g C/m² = 8.9217 lb C/ac.
        assert!((M2_PER_HA_TO_FT2_PER_AC - 4.356).abs() < 1e-3);
        assert!((CM_TO_IN - 0.393_701).abs() < 1e-5);
        assert!((G_C_M2_TO_LB_C_AC - 8.9217).abs() < 1e-3);
    }

    #[test]
    fn rows_match_column_counts() {
        let s = StandAnnual {
            year: 10,
            stand_id: 1,
            seed: 2,
            ba5_m2_ha: 20.0,
            qmd5_cm: 25.0,
            tpa5_per_ha: 300.0,
            ht5_m: 15.0,
            saw_ba_m2_ha: 8.0,
            lai: 4.5,
            gpp_g_c_m2_yr: 1000.0,
            npp_g_c_m2_yr: 400.0,
            dead_starve_per_ha: 1.0,
            dead_background_per_ha: 2.0,
            dead_size_per_ha: 0.5,
            tpa_all_per_ha: 350.0,
            seedlings_per_ha: 50.0,
            ba_all_m2_ha: 21.0,
            qmd_all_cm: 24.0,
        };
        assert_eq!(stand_row(&s).split(',').count(), STAND_COLUMNS.len());
        let t = TreeAnnual {
            year: 10,
            tree_id: 7,
            species: Species::SugarMaple,
            x_m: 1.0,
            y_m: 2.0,
            dbh_cm: 20.0,
            ht_m: 12.0,
            crown_base_m: 4.0,
            crown_radius_m: 2.0,
            leaf_area_m2: 10.0,
            absorbed_spring_mol: 1.0,
            absorbed_summer_mol: 2.0,
            absorbed_sky_mol: 3.0,
            npp_g_c: 500.0,
            reserve_g_c: 100.0,
            cause: MortalityCause::None,
        };
        let row = tree_row(&t);
        assert_eq!(row.split(',').count(), TREE_COLUMNS.len());
        assert!(row.ends_with(",none"));
        // Absorbed light is mol PAR per pass: named _mol and written without conversion.
        let fields: Vec<&str> = row.split(',').collect();
        assert_eq!(fields[10], "1.000000");
        assert_eq!(fields[11], "2.000000");
        assert_eq!(fields[12], "3.000000");
        assert!(TREE_COLUMNS[10..13].iter().all(|c| c.ends_with("_mol")));
        assert!(tree_header().starts_with("year,tree_id,species"));
    }
}
