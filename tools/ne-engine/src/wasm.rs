//! WebAssembly entry points for the browser build. Plain C ABI, no bindings crate: the page calls
//! `ne_run_stand` and reads the results back. One stand is grown per call, with the viewer's flags
//! (establishment, flat light, vigor). Output stays in this module's state until read.

use std::cell::RefCell;

use crate::batch;
use crate::light::LightMode;

thread_local! {
    static LAST: RefCell<Option<batch::StandResult>> = RefCell::new(None);
}

/// Grow stand `stand` (0..4 in the batch grid) for `years`. Returns the basal area per acre at the
/// end of the run, or -1 if the stand index is out of range.
#[no_mangle]
pub extern "C" fn ne_run_stand(stand: u32, years: u32) -> f64 {
    let mut specs = batch::grid(4);
    let Some(spec) = specs.get_mut(stand as usize) else { return -1.0 };
    spec.establish = true;
    spec.light = LightMode::Flat;
    spec.vigor = true;
    let result = batch::run_one(spec, years, false);
    let ba = result.rows.last().map_or(-1.0, |s| s.ba);
    LAST.with(|l| *l.borrow_mut() = Some(result));
    ba
}

/// Trees per acre at the end of the last run (-1 if no run yet).
#[no_mangle]
pub extern "C" fn ne_last_tpa() -> f64 {
    LAST.with(|l| l.borrow().as_ref().and_then(|r| r.rows.last()).map_or(-1.0, |s| s.tpa))
}

// ---- live single-stand run: the page steps one stand and reads its summary as it goes ----

thread_local! {
    static SIM: RefCell<Option<crate::growth::Sim>> = RefCell::new(None);
}

/// Start a fresh run of stand 0 (the single-stand default) with the viewer's flags.
/// `pasture` = 1 starts a field: no trees, only what establishes. Otherwise the stand is an
/// existing forest of `start_age` years: its trees are born in year 0 and the clock starts at
/// `start_age`, so every year label, and the age-based shade and disease terms, are the stand's age.
#[no_mangle]
pub extern "C" fn ne_sim_new(pasture: u32, start_age: u32) {
    let mut specs = batch::grid(1);
    let spec = &mut specs[0];
    spec.establish = true;
    spec.light = LightMode::Summer;
    spec.wrap = true;  // the stand is a torus for light: its edges shade the opposite edge
    spec.vigor = true;
    let trees = if pasture != 0 {
        Vec::new()
    } else {
        crate::generator::generate_seeded(spec.ba_target, &spec.mix, spec.id as u64, spec.origin)
    };
    let opts = crate::growth::Options {
        mortality: false,
        densdep: false,
        vigor: spec.vigor,
        establish: spec.establish,
        origin: spec.origin,
        light: spec.light,
        wrap: spec.wrap,
        seed: spec.id as u64,
    };
    let mut sim = crate::growth::Sim::new(trees, spec.site_index, opts);
    sim.year = if pasture != 0 { 0 } else { start_age };
    SIM.with(|s| *s.borrow_mut() = Some(sim));
}

/// Advance the run one step toward `total` years. Returns 1 if it advanced, 0 if it is done.
#[no_mangle]
pub extern "C" fn ne_sim_step(total: u32) -> u32 {
    SIM.with(|s| match s.borrow_mut().as_mut() {
        Some(sim) => sim.step(total) as u32,
        None => 0,
    })
}

/// Years simulated so far.
#[no_mangle]
pub extern "C" fn ne_sim_year() -> u32 {
    SIM.with(|s| s.borrow().as_ref().map_or(0, |sim| sim.year))
}

/// Summary of the current state: 0 = trees per acre, 1 = basal area per acre, 2 = QMD (in),
/// 3 = sawtimber basal area per acre, 4 = mean height (ft).
#[no_mangle]
pub extern "C" fn ne_sim_summary(which: u32) -> f64 {
    SIM.with(|s| match s.borrow().as_ref() {
        Some(sim) => {
            let m = crate::growth::summary(&sim.trees, sim.year);
            match which {
                0 => m.tpa,
                1 => m.ba,
                2 => m.qmd,
                3 => m.saw_ba,
                _ => m.mean_ht,
            }
        }
        None => -1.0,
    })
}

thread_local! {
    static TEXT: RefCell<String> = RefCell::new(String::new());
}

/// Text for the page, as UTF-8 (read with `ne_text_ptr` after this call returns its length):
/// 0 = species.csv (codes, names, forms), 1 = the single-stand setup ("ba_target,site_index").
#[no_mangle]
pub extern "C" fn ne_text(which: u32) -> u32 {
    let text = match which {
        0 => crate::constants::species_csv(),
        _ => {
            let spec = &batch::grid(1)[0];
            format!("ba_target,site_index\n{},{}\n", spec.ba_target, spec.site_index)
        }
    };
    let n = text.len() as u32;
    TEXT.with(|t| *t.borrow_mut() = text);
    n
}

#[no_mangle]
pub extern "C" fn ne_text_ptr() -> *const u8 {
    TEXT.with(|t| t.borrow().as_ptr())
}

// ---- per-year frame: the current year's trees as packed binary records ----
//
// One record is 20 bytes, little-endian, so a 250-year run stays small in the browser:
//   0  u32  tree id
//   4  u16  species index (low 6 bits) | status << 6 (0 live, 1 declining, 2 standing dead)
//   6  u8   crown ratio, percent (255 = none)
//   7  u16  x, ft x 10 (signed)
//   9  u16  y, ft x 10 (signed)
//  11  u16  dbh, in x 500
//  13  u16  height, ft x 10
//  15  u16  crown width, ft x 10 (65535 = none)
//  17  u8   rel_light x 255 (always 255 = none: the engine does not give a per-tree light)
//  18  u16  born (first year the tree stood)
// Records are concatenated with no header. `ne_sim_frame_ptr` reads the bytes written by the
// last `ne_sim_frame` call.

thread_local! {
    static FRAME: RefCell<Vec<u8>> = RefCell::new(Vec::new());
}

fn put_tree(out: &mut Vec<u8>, t: &crate::Tree, status: u16) {
    let sp = (t.species as u16 & 63) | (status << 6);
    let cr = t.cr.map_or(255u8, |v| v.round().clamp(0.0, 100.0) as u8);
    let x = ((t.x * 10.0).round() as i32).clamp(-32768, 32767) as i16 as u16;
    let y = ((t.y * 10.0).round() as i32).clamp(-32768, 32767) as i16 as u16;
    let dbh = ((t.dbh * 500.0).round().clamp(0.0, 65535.0)) as u16;
    let ht = ((t.height * 10.0).round().clamp(0.0, 65535.0)) as u16;
    let cw = t.fcw.map_or(65535u16, |v| (v * 10.0).round().clamp(0.0, 65534.0) as u16);
    let born = t.born.min(65535) as u16;
    out.extend_from_slice(&(t.id as u32).to_le_bytes());
    out.extend_from_slice(&sp.to_le_bytes());
    out.push(cr);
    out.extend_from_slice(&x.to_le_bytes());
    out.extend_from_slice(&y.to_le_bytes());
    out.extend_from_slice(&dbh.to_le_bytes());
    out.extend_from_slice(&ht.to_le_bytes());
    out.extend_from_slice(&cw.to_le_bytes());
    out.push(255u8);  // rel_light: not carried by the engine's tree state (no value)
    out.extend_from_slice(&born.to_le_bytes());
}

/// Build the frame for the current year. Returns its length in bytes (records of 20 bytes).
#[no_mangle]
pub extern "C" fn ne_sim_frame() -> u32 {
    let mut out: Vec<u8> = Vec::new();
    SIM.with(|s| {
        if let Some(sim) = s.borrow().as_ref() {
            out.reserve((sim.trees.len() + sim.snags.len()) * 20);
            for t in &sim.trees {
                let status = if t.vigor < crate::constants::VIGOR_DECLINE { 1 } else { 0 };
                put_tree(&mut out, t, status);
            }
            for sn in &sim.snags {
                put_tree(&mut out, &sn.tree, 2);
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
