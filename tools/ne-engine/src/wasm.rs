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
#[no_mangle]
pub extern "C" fn ne_sim_new() {
    let mut specs = batch::grid(1);
    let spec = &mut specs[0];
    spec.establish = true;
    spec.light = LightMode::Flat;
    spec.vigor = true;
    let trees = crate::generator::generate_seeded(spec.ba_target, &spec.mix, spec.id as u64, spec.origin);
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
    let sim = crate::growth::Sim::new(trees, spec.site_index, opts);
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

/// Summary of the current state: 0 = trees per acre, 1 = basal area per acre, 2 = QMD (in).
#[no_mangle]
pub extern "C" fn ne_sim_summary(which: u32) -> f64 {
    SIM.with(|s| match s.borrow().as_ref() {
        Some(sim) => {
            let m = crate::growth::summary(&sim.trees, sim.year);
            match which {
                0 => m.tpa,
                1 => m.ba,
                _ => m.qmd,
            }
        }
        None => -1.0,
    })
}
