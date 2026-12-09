//! WebAssembly entry points for the browser viewer. Plain C ABI, no bindings crate, the same
//! export names and return conventions as the old engine (tools/ne-engine/src/wasm.rs), so the
//! page's worker (tools/viewer/app.html) runs unchanged.
//!
//! One live stand is held per thread (wasm runs one thread). `ne_sim_new` starts it, each
//! `ne_sim_step` runs one year with the production light model (C2, `LightKind::FIT_DEFAULT`),
//! and the page reads the summaries and the packed frame of the year.

use std::cell::RefCell;

use crate::light::{LightConfig, LightModel};
use crate::output::{self, StandAnnual};
use crate::params::{Params, Registry};
use crate::sim::{self, LightKind, RunOptions, Settings, LIGHT_CELL_M};
use crate::species::Species;
use crate::state::{Stand, Tree};

/// The bundled registry (tools/tuning/registry.csv), the same file the CLI reads by default.
const REGISTRY: &str = include_str!("../../tuning/registry.csv");

/// Light model for the page: the production engine (see `LightKind::FIT_DEFAULT`).
const LIGHT: LightKind = LightKind::FIT_DEFAULT;

/// Species table the page reads (`ne_text(0)`). The old engine's 21 rows, in the old engine's
/// order: a frame's species index is the row number here. Beta writes only the eight species
/// in [`species_index`]; the other rows are kept so the numbers match the old engine's output.
/// code, name, evergreen (1 = evergreen), shade exponent.
const SPECIES_ROWS: [(&str, &str, u8, &str); 21] = [
    ("SM", "sugar maple", 0, "0.75"),
    ("YB", "yellow birch", 0, "1"),
    ("AB", "American beech", 0, "0.5"),
    ("RM", "red maple", 0, "1"),
    ("WA", "white ash", 0, "1"),
    ("EH", "eastern hemlock", 1, "0.5"),
    ("WP", "eastern white pine", 1, "1"),
    ("RS", "red spruce", 1, "0.75"),
    ("RO", "red oak", 0, "1"),
    ("BC", "black cherry", 0, "1"),
    ("YP", "yellow-poplar", 0, "1"),
    ("WO", "white oak", 0, "1"),
    ("BO", "black oak", 0, "1"),
    ("PB", "paper birch", 0, "1"),
    ("BT", "bigtooth aspen", 0, "1"),
    ("HI", "hickory", 0, "1"),
    ("BW", "basswood", 0, "0.75"),
    ("BF", "balsam fir", 1, "0.75"),
    ("TA", "tamarack", 0, "1"),
    ("WS", "white spruce", 1, "0.75"),
    ("RN", "red pine", 1, "1"),
];

/// Feet per metre and inches per centimetre, as in output.rs.
const FT_PER_M: f64 = 3.280_839_895;
const IN_PER_CM: f64 = 1.0 / 2.54;

/// Everything the page's stand needs, kept between calls.
struct Live {
    stand: Stand,
    settings: Settings,
    model: Box<dyn LightModel>,
    lcfg: LightConfig,
    /// Summary of the stand after the last year run (or of the start, before any year).
    last: StandAnnual,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = RefCell::new(None);
    static TEXT: RefCell<String> = RefCell::new(String::new());
    static FRAME: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

/// Build a live stand. `pasture` = a field with no trees. Otherwise the 16-tree demo stand,
/// its trees born at `start_age`, and the clock starts there.
fn build(pasture: bool, start_age: u32) -> Result<Live, String> {
    let registry = Registry::parse(REGISTRY)?;
    let params = Params::parse("", &registry).map_err(|e| e.to_string())?;
    let start_year = if pasture { 0 } else { start_age as i32 };
    let options = RunOptions {
        // The page steps one year per call, so the run length is not used here.
        years: u32::MAX,
        threads: 1,
        light: LIGHT,
        start_year,
        ..RunOptions::default()
    };
    let settings = Settings::new(&params, options)?;
    let stand = sim::initial_stand(if pasture { "pasture" } else { "demo" }, &settings)?;
    let model = sim::light_model(LIGHT, &settings)?;
    let lcfg = LightConfig {
        floor_cell_m: LIGHT_CELL_M,
        ray_m: settings.light_ray_m,
        voxel_m: Some(settings.voxel_m),
        torus: stand.site.torus,
    };
    let last = sim::stand_summary(&stand, settings.options.seed);
    Ok(Live { stand, settings, model, lcfg, last })
}

/// Start a fresh run. `pasture` = 1 starts a field: no trees, only what establishes. Otherwise
/// the stand is a 16-tree demo forest whose clock starts at `start_age` (not a generated forest
/// of that age). Panics if the bundled registry or settings are invalid, which is a build error.
#[no_mangle]
pub extern "C" fn ne_sim_new(pasture: u32, start_age: u32) {
    let live = build(pasture != 0, start_age).unwrap_or_else(|e| panic!("ne_sim_new: {e}"));
    LIVE.with(|l| *l.borrow_mut() = Some(live));
}

/// Advance the run by one year, if the stand is before `total` (the run's last year). Returns 1
/// if a year was run (the page then reads its frame and summaries), 0 if there is no stand or
/// it has reached `total`. A failed year panics: the page reports the engine error.
#[no_mangle]
pub extern "C" fn ne_sim_step(total: u32) -> u32 {
    LIVE.with(|l| {
        let mut guard = l.borrow_mut();
        let Some(live) = guard.as_mut() else { return 0 };
        let year = live.stand.year;
        if year >= total as i32 {
            return 0;
        }
        let out = sim::step_year(&mut live.stand, &live.settings, live.model.as_ref(), &live.lcfg, year + 1)
            .unwrap_or_else(|e| panic!("ne_sim_step: {e}"));
        live.last = out.stand;
        1
    })
}

/// Years simulated so far (the year label of the stand).
#[no_mangle]
pub extern "C" fn ne_sim_year() -> u32 {
    LIVE.with(|l| l.borrow().as_ref().map_or(0, |live| live.stand.year.max(0) as u32))
}

/// Summary of the current state: 0 = trees per acre (5 in and up), 1 = basal area per acre
/// (ft²/ac), 2 = QMD (in), 3 = sawtimber basal area per acre (ft²/ac), 4 = mean height (ft).
/// Other values read as 4. Returns -1 if there is no stand.
#[no_mangle]
pub extern "C" fn ne_sim_summary(which: u32) -> f64 {
    LIVE.with(|l| match l.borrow().as_ref() {
        Some(live) => output::summary_imperial(&live.last)[(which as usize).min(4)],
        None => -1.0,
    })
}

/// Text for the page, as UTF-8 (read with `ne_text_ptr` after this call returns its length):
/// 0 = species table (code, name, evergreen, shade exponent), 1 = the stand setup
/// ("ba_target,site_index"). Beta has no target basal area or site index, so setup reads 0,0.
#[no_mangle]
pub extern "C" fn ne_text(which: u32) -> u32 {
    let text = match which {
        0 => species_csv(),
        _ => "ba_target,site_index\n0,0\n".to_string(),
    };
    let n = text.len() as u32;
    TEXT.with(|t| *t.borrow_mut() = text);
    n
}

#[no_mangle]
pub extern "C" fn ne_text_ptr() -> *const u8 {
    TEXT.with(|t| t.borrow().as_ptr())
}

fn species_csv() -> String {
    let mut out = String::from("code,name,evergreen,shade_exponent\n");
    for (code, name, evergreen, shade) in SPECIES_ROWS {
        out.push_str(&format!("{code},{name},{evergreen},{shade}\n"));
    }
    out
}

/// Row of the species table (`SPECIES_ROWS`) for a beta species: the old engine's index.
fn species_index(s: Species) -> u16 {
    match s {
        Species::SugarMaple => 0,
        Species::YellowBirch => 1,
        Species::AmericanBeech => 2,
        Species::RedMaple => 3,
        Species::WhiteAsh => 4,
        Species::EasternHemlock => 5,
        Species::WhitePine => 6,
        Species::RedOak => 8,
    }
}

// ---- per-year frame: the current year's trees as packed binary records ----
//
// One record is 20 bytes, little-endian, the same layout as the old engine so the page's decoder
// is unchanged:
//   0  u32  tree id
//   4  u16  species index (low 6 bits) | status << 6 (0 live; beta has no declining or dead trees)
//   6  u8   crown ratio, percent (255 = none)
//   7  u16  x, ft x 10 (signed)
//   9  u16  y, ft x 10 (signed)
//  11  u16  dbh, in x 500
//  13  u16  height, ft x 10
//  15  u16  crown width, ft x 10 (65535 = none)
//  17  u8   rel_light x 255 (always 255 = none: the engine does not give a per-tree light)
//  18  u16  born (first year the tree stood)
// Records are concatenated with no header. Beta has no snags: none are written.

fn put_tree(out: &mut Vec<u8>, t: &Tree) {
    let sp = species_index(t.species) & 63;
    let cr = if t.height_m > 0.0 {
        ((t.height_m - t.crown_base_m) / t.height_m * 100.0).round().clamp(0.0, 100.0) as u8
    } else {
        255u8
    };
    let x = ((t.x_m * FT_PER_M * 10.0).round() as i32).clamp(-32768, 32767) as i16 as u16;
    let y = ((t.y_m * FT_PER_M * 10.0).round() as i32).clamp(-32768, 32767) as i16 as u16;
    let dbh = (t.dbh_cm * IN_PER_CM * 500.0).round().clamp(0.0, 65535.0) as u16;
    let ht = (t.height_m * FT_PER_M * 10.0).round().clamp(0.0, 65535.0) as u16;
    let cw = (2.0 * t.crown_radius_m * FT_PER_M * 10.0).round().clamp(0.0, 65534.0) as u16;
    let born = t.born_year.clamp(0, 65535) as u16;
    out.extend_from_slice(&t.id.to_le_bytes());
    out.extend_from_slice(&sp.to_le_bytes());
    out.push(cr);
    out.extend_from_slice(&x.to_le_bytes());
    out.extend_from_slice(&y.to_le_bytes());
    out.extend_from_slice(&dbh.to_le_bytes());
    out.extend_from_slice(&ht.to_le_bytes());
    out.extend_from_slice(&cw.to_le_bytes());
    out.push(255u8);  // rel_light: no value
    out.extend_from_slice(&born.to_le_bytes());
}

/// Build the frame for the current year. Returns its length in bytes (records of 20 bytes).
#[no_mangle]
pub extern "C" fn ne_sim_frame() -> u32 {
    let mut out: Vec<u8> = Vec::new();
    LIVE.with(|l| {
        if let Some(live) = l.borrow().as_ref() {
            out.reserve(live.stand.trees.len() * 20);
            for t in &live.stand.trees {
                put_tree(&mut out, t);
            }
        }
    });
    let n = out.len() as u32;
    FRAME.with(|b| *b.borrow_mut() = out);
    n
}

/// Pointer to the frame bytes written by the last `ne_sim_frame`.
#[no_mangle]
pub extern "C" fn ne_sim_frame_ptr() -> *const u8 {
    FRAME.with(|b| b.borrow().as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Read the frame bytes written by the last `ne_sim_frame` call.
    fn frame_bytes(n: u32) -> Vec<u8> {
        let ptr = ne_sim_frame_ptr();
        // SAFETY: ptr points at FRAME, which holds exactly n bytes after the last ne_sim_frame.
        unsafe { std::slice::from_raw_parts(ptr, n as usize) }.to_vec()
    }

    #[test]
    fn three_years_give_finite_summaries_and_a_frame() {
        ne_sim_new(0, 100);
        assert_eq!(ne_sim_year(), 100);
        // Three steps toward total = 103, then the run has reached its last year.
        for k in 1..=3 {
            assert_eq!(ne_sim_step(103), 1);
            assert_eq!(ne_sim_year(), 100 + k);
        }
        assert_eq!(ne_sim_step(103), 0);
        assert_eq!(ne_sim_year(), 103);

        let tpa = ne_sim_summary(0);
        let ba = ne_sim_summary(1);
        let qmd = ne_sim_summary(2);
        let saw = ne_sim_summary(3);
        let ht = ne_sim_summary(4);
        for v in [tpa, ba, qmd, ht] {
            assert!(v.is_finite() && v > 0.0, "summary {v} is not finite and positive");
        }
        assert!(saw.is_finite() && saw >= 0.0, "sawtimber basal area {saw} is not finite and ≥ 0");

        let n = ne_sim_frame();
        assert!(n > 0, "frame is empty");
        assert_eq!(n % 20, 0, "frame is not a whole number of 20-byte records");
        let bytes = frame_bytes(n);
        // Every record carries a live status (0) and a species index in the table.
        for rec in bytes.chunks(20) {
            let sp_st = u16::from_le_bytes([rec[4], rec[5]]);
            assert_eq!(sp_st >> 6, 0);
            assert!((sp_st & 63) < SPECIES_ROWS.len() as u16);
        }
    }

    #[test]
    fn species_table_has_a_row_for_every_beta_species() {
        for s in Species::ALL {
            let i = species_index(s) as usize;
            assert!(i < SPECIES_ROWS.len());
        }
        let csv = species_csv();
        assert_eq!(csv.lines().count(), SPECIES_ROWS.len() + 1);
    }
}
