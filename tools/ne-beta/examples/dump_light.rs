//! dump_light: run one light engine on a scene file and write per-crown-cell and
//! per-floor-cell fractions as CSV, or time one year of light (T18 support).
//!
//! Usage (from tools/ne-beta):
//!   cargo run --release --example dump_light -- --scene SCENE.txt --engine r0|c1|c2
//!       --dirs prod|ref [--year Y] [--seed S] [--threads N] [--out DIR] [--block B]
//!
//! Scene file: blank lines and `#` comments are skipped. An optional header
//! `block_m <side>` sets the block side (default 60 m). Every other line is one crown:
//!   x_m y_m z0_m top_m radius_m kind n_shell n_slice k_per_m
//! `kind` 0 = deciduous ellipsoid (SugarMaple), 1 = hemlock cone (EasternHemlock).
//! Crown geometry follows `geom::crown_geometry`: ellipsoid between z0 and top with
//! horizontal radius `radius_m`; cone with base at z0 and apex at top.
//!
//! Direction sets:
//!   prod  the production year: spring_pass, summer_pass and sky_pass for (seed, year).
//!         With --prod-cut, the reference cut-offs are applied (sun below 2°, sky z below
//!         0.05). Jittered strata near the horizon make torus tracing very slow in some
//!         years (see approx/report.md), so the accuracy runs use the cut.
//!   single one summer direction of weight 1 at --alt / --az (degrees), for checks against
//!         the numpy tracer and the stacked-crown test (approx/run_t18.py).
//!   ref   the reference set, the same convention as tools/tuning/reference/trace.py:
//!         spring_pass, then sun every --ref-stride days (default 3) May 1 to Sep 30 at
//!         --ref-step-min steps (default 10 minutes; weight sin(altitude) × dt in hours,
//!         pass Summer; altitudes below 2° excluded), then --ref-sky Fibonacci sky
//!         directions (default 512; weight z(1 + 2z)/3, pass Sky; z below 0.05 excluded).
//!
//! Outputs in --out DIR:
//!   crowns.csv  tree,cell,spring,summer,sky   absorbed / (incident × block area), per pass
//!   floor.csv   ix,iy,spring,summer,sky       floor value / incident, per pass (transmittance)
//! Fractions are dimensionless and per pass. The diffuse mix is applied in Python.
//!
//! Threads take blocks of directions from a shared queue and the block results are summed
//! in block order, so the output does not depend on thread scheduling. --block B sets the
//! block size (default: about 1/8 of an even share per thread). The timing line reports the
//! wall-clock time of the light computation only.
//!
//! Deterministic: the only randomness is the production jitter, keyed by (seed, year).

use std::collections::{BTreeMap, HashMap};
use std::env;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Instant;

use ne_beta::light::c1_voxel::C1Voxel;
use ne_beta::light::c2_fragment::C2Fragment;
use ne_beta::light::directions::{spring_pass, year_directions, DirConfig};
use ne_beta::light::r0::R0;
use ne_beta::light::{Direction, LightConfig, LightModel, LightResult, Pass, PerPass};
use ne_beta::species::Species;
use ne_beta::state::{CrownCells, Site, Stand, Tree};

/// Reference sun cut-off: directions below this altitude are not traced, deg.
const REF_MIN_SUN_ALT_DEG: f64 = 2.0;
/// Reference sky cut-off: sky directions with z = sin(altitude) below this are not traced.
const REF_MIN_SKY_Z: f64 = 0.05;
/// Latitude of the NE sites, degrees north (SPEC §1).
const LATITUDE_DEG: f64 = 44.0;
/// Diffuse share used for the direction weights (SPEC §12 item 8, placeholder).
const DIFFUSE_SHARE: f64 = 0.3;
/// Floor cell size, m (the production grid, SPEC §9).
const FLOOR_CELL_M: f64 = 1.0;
/// Ray spacing, m (registry default `light_ray_m`).
const RAY_M: f64 = 0.25;
/// Voxel size, m, for C1 (registry default `voxel_m`).
const VOXEL_M: f64 = 0.5;

struct Row {
    x: f64,
    y: f64,
    z0: f64,
    top: f64,
    r: f64,
    kind: u8,
    n_shell: u8,
    n_slice: u8,
    k: f64,
}

fn parse_f64(s: &str, what: &str, line: usize) -> Result<f64, String> {
    s.parse::<f64>().map_err(|e| format!("line {line}: bad {what} '{s}': {e}"))
}

fn parse_u8(s: &str, what: &str, line: usize) -> Result<u8, String> {
    s.parse::<u8>().map_err(|e| format!("line {line}: bad {what} '{s}': {e}"))
}

fn read_scene(path: &str) -> Result<(f64, Vec<Row>), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let mut side = 60.0;
    let mut rows = Vec::new();
    for (i, raw) in text.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let f: Vec<&str> = line.split_whitespace().collect();
        if f[0] == "block_m" {
            if f.len() != 2 {
                return Err(format!("line {line_no}: block_m takes one value"));
            }
            side = parse_f64(f[1], "block_m", line_no)?;
            continue;
        }
        if f.len() != 9 {
            return Err(format!("line {line_no}: expected 9 fields, got {}", f.len()));
        }
        rows.push(Row {
            x: parse_f64(f[0], "x", line_no)?,
            y: parse_f64(f[1], "y", line_no)?,
            z0: parse_f64(f[2], "z0", line_no)?,
            top: parse_f64(f[3], "top", line_no)?,
            r: parse_f64(f[4], "radius", line_no)?,
            kind: parse_u8(f[5], "kind", line_no)?,
            n_shell: parse_u8(f[6], "n_shell", line_no)?,
            n_slice: parse_u8(f[7], "n_slice", line_no)?,
            k: parse_f64(f[8], "k", line_no)?,
        });
    }
    if rows.is_empty() {
        return Err(format!("{path}: no crowns"));
    }
    Ok((side, rows))
}

/// Build the stand: one tree per crown row, in file order.
fn build_stand(side: f64, rows: &[Row], year: i32) -> Stand {
    let site = Site {
        latitude_deg: LATITUDE_DEG,
        fertility: 1.0,
        diffuse_share: DIFFUSE_SHARE,
        block_side_m: side,
        torus: true,
    };
    let mut stand = Stand::empty(site, year);
    for (i, r) in rows.iter().enumerate() {
        let species = if r.kind == 1 { Species::EasternHemlock } else { Species::SugarMaple };
        let n = r.n_shell as usize * r.n_slice as usize;
        let cells = CrownCells {
            n_shell: r.n_shell,
            n_slice: r.n_slice,
            leaf_area_m2: vec![1.0; n],
            k_per_m: vec![r.k; n],
        };
        stand.trees.push(Tree {
            id: i as u32,
            species,
            x_m: r.x,
            y_m: r.y,
            crown_offset_m: [0.0, 0.0],
            height_m: r.top,
            crown_base_m: r.z0,
            dbh_cm: 10.0,
            crown_radius_m: r.r,
            cells,
            stem_dry_g: 1.0,
            sapwood_dry_g: 0.5,
            reserve_g_c: 0.0,
            born_year: 1990,
            lagged_light: PerPass {
                spring: vec![0.0; n],
                summer: vec![0.0; n],
                sky: vec![0.0; n],
            },
            npp_history_g_c: Vec::new(),
        });
    }
    stand.next_tree_id = rows.len() as u32;
    stand
}

/// Reference directions: spring pass, dense sun (May 1 to Sep 30, every `stride`-th
/// day, `step_min`-minute steps), and `n_sky` Fibonacci sky directions. Mirrors trace.py
/// with stride 3, step 10 and 512 sky directions (the defaults), with two exclusions:
/// sun below REF_MIN_SUN_ALT_DEG and sky with z below REF_MIN_SKY_Z. Near-horizon
/// directions carry almost no weight but need thousands of torus images each (cost ~ 1/z²).
/// Fractions are normalised by the incident light actually traced, so the excluded
/// weight is dropped rather than redistributed.
fn reference_dirs(stride: usize, step_min: f64, n_sky: usize) -> Vec<Direction> {
    let cfg = DirConfig::new(LATITUDE_DEG, 1.0, DIFFUSE_SHARE);
    let mut out = spring_pass(&cfg);
    let lat = LATITUDE_DEG.to_radians();
    let dt_h: f64 = step_min / 60.0;
    let steps = (24.0 / dt_h).round() as usize;
    for doy in (121..=273).step_by(stride) {
        let dec = 23.44f64.to_radians() * (2.0 * PI * (284.0 + doy as f64) / 365.0).sin();
        for k in 0..steps {
            let t = k as f64 * dt_h;
            let h = (15.0 * (t - 12.0)).to_radians();
            let e = -dec.cos() * h.sin();
            let n = lat.cos() * dec.sin() - lat.sin() * dec.cos() * h.cos();
            let u = lat.sin() * dec.sin() + lat.cos() * dec.cos() * h.cos();
            if u < REF_MIN_SUN_ALT_DEG.to_radians().sin() {
                continue;
            }
            let norm = (e * e + n * n + u * u).sqrt();
            out.push(Direction {
                dir: [e / norm, n / norm, u / norm],
                weight: u * dt_h,
                pass: Pass::Summer,
            });
        }
    }
    let golden = PI * (1.0 + 5f64.sqrt());
    for i in 0..n_sky {
        let z = (i as f64 + 0.5) / n_sky as f64;
        if z < REF_MIN_SKY_Z {
            continue;
        }
        let rr = (1.0 - z * z).sqrt();
        let phi = golden * (i as f64 + 0.5);
        out.push(Direction {
            dir: [rr * phi.cos(), rr * phi.sin(), z],
            weight: z * (1.0 + 2.0 * z) / 3.0,
            pass: Pass::Sky,
        });
    }
    out
}

fn add_vec(a: &mut [f64], b: &[f64]) {
    for (x, y) in a.iter_mut().zip(b) {
        *x += y;
    }
}

/// Sum two results computed over disjoint direction sets. Every field is linear in
/// the direction weights, so the sum is the result for the union.
fn add_results(mut a: LightResult, b: LightResult) -> LightResult {
    add_vec(&mut a.absorbed.spring, &b.absorbed.spring);
    add_vec(&mut a.absorbed.summer, &b.absorbed.summer);
    add_vec(&mut a.absorbed.sky, &b.absorbed.sky);
    add_vec(&mut a.entering.spring, &b.entering.spring);
    add_vec(&mut a.entering.summer, &b.entering.summer);
    add_vec(&mut a.entering.sky, &b.entering.sky);
    add_vec(&mut a.floor.values.spring, &b.floor.values.spring);
    add_vec(&mut a.floor.values.summer, &b.floor.values.summer);
    add_vec(&mut a.floor.values.sky, &b.floor.values.sky);
    a.incident.spring += b.incident.spring;
    a.incident.summer += b.incident.summer;
    a.incident.sky += b.incident.sky;
    a.transmitted.spring += b.transmitted.spring;
    a.transmitted.summer += b.transmitted.summer;
    a.transmitted.sky += b.transmitted.sky;
    a
}

/// Run a model over the directions on `threads` workers.
///
/// The directions are cut into blocks of about 1/8 of an even share per thread, and
/// workers take blocks from a shared counter, so expensive directions (low sun, near-
/// horizon sky) spread across threads. Each block result is added into the total in
/// block order, whichever thread finished it first, so the output does not depend on
/// scheduling. Every field is linear in the direction weights.
fn compute_chunked<M: LightModel + Sync>(
    model: &M,
    stand: &Stand,
    dirs: &[Direction],
    cfg: &LightConfig,
    threads: usize,
    block_override: Option<usize>,
) -> LightResult {
    let threads = threads.max(1);
    let block = block_override.unwrap_or((dirs.len() / (threads * 8)).max(1)).max(1);
    let blocks: Vec<&[Direction]> = dirs.chunks(block).collect();
    let next = AtomicUsize::new(0);
    let state = Mutex::new(Ordered {
        next_to_add: 0,
        acc: None,
        pending: BTreeMap::new(),
    });
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| loop {
                let b = next.fetch_add(1, Ordering::Relaxed);
                if b >= blocks.len() {
                    break;
                }
                let res = model.compute(stand, blocks[b], cfg);
                let mut guard = state.lock().expect("light state lock");
                let st = &mut *guard;
                st.pending.insert(b, res);
                while let Some(r) = st.pending.remove(&st.next_to_add) {
                    st.acc = Some(match st.acc.take() {
                        None => r,
                        Some(a) => add_results(a, r),
                    });
                    st.next_to_add += 1;
                }
            });
        }
    });
    let st = state.into_inner().expect("light state lock");
    st.acc.expect("at least one direction")
}

/// Running ordered sum of block results.
struct Ordered {
    next_to_add: usize,
    acc: Option<LightResult>,
    pending: BTreeMap<usize, LightResult>,
}

fn frac(value: f64, denom: f64) -> f64 {
    if denom > 0.0 {
        value / denom
    } else {
        0.0
    }
}

fn write_outputs(dir: &PathBuf, stand: &Stand, res: &LightResult) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    let area = res.floor.area_m2();
    let denom = PerPass {
        spring: res.incident.spring * area,
        summer: res.incident.summer * area,
        sky: res.incident.sky * area,
    };
    let mut crowns = String::from("tree,cell,spring,summer,sky\n");
    for t in 0..stand.trees.len() {
        let start = res.offsets[t];
        let n = res.offsets[t + 1] - start;
        for c in 0..n {
            let i = start + c;
            writeln!(
                crowns,
                "{t},{c},{:.17e},{:.17e},{:.17e}",
                frac(res.absorbed.spring[i], denom.spring),
                frac(res.absorbed.summer[i], denom.summer),
                frac(res.absorbed.sky[i], denom.sky)
            )
            .unwrap();
        }
    }
    fs::write(dir.join("crowns.csv"), crowns).map_err(|e| e.to_string())?;

    let n = res.floor.n;
    let mut floor = String::from("ix,iy,spring,summer,sky\n");
    for iy in 0..n {
        for ix in 0..n {
            let i = iy * n + ix;
            writeln!(
                floor,
                "{ix},{iy},{:.17e},{:.17e},{:.17e}",
                frac(res.floor.values.spring[i], res.incident.spring),
                frac(res.floor.values.summer[i], res.incident.summer),
                frac(res.floor.values.sky[i], res.incident.sky)
            )
            .unwrap();
        }
    }
    fs::write(dir.join("floor.csv"), floor).map_err(|e| e.to_string())?;
    Ok(())
}

fn run_engine<M: LightModel + Sync>(
    model: &M,
    stand: &Stand,
    dirs: &[Direction],
    cfg: &LightConfig,
    threads: usize,
    block_override: Option<usize>,
) -> (LightResult, f64) {
    let t0 = Instant::now();
    let res = compute_chunked(model, stand, dirs, cfg, threads, block_override);
    (res, t0.elapsed().as_secs_f64())
}

fn main() -> Result<(), String> {
    let argv: Vec<String> = env::args().skip(1).collect();
    let mut opts: HashMap<String, String> = HashMap::new();
    let mut i = 0;
    while i < argv.len() {
        let key = argv[i].trim_start_matches("--").to_string();
        if i + 1 < argv.len() && !argv[i + 1].starts_with("--") {
            opts.insert(key, argv[i + 1].clone());
            i += 2;
        } else {
            opts.insert(key, String::new());
            i += 1;
        }
    }
    let scene_path = opts.get("scene").ok_or("--scene is required")?;
    let engine = opts.get("engine").map(String::as_str).unwrap_or("r0");
    let dirs_kind = opts.get("dirs").map(String::as_str).unwrap_or("prod");
    let year: i32 = opts.get("year").map(|s| s.parse().unwrap_or(2030)).unwrap_or(2030);
    let seed: u64 = opts.get("seed").map(|s| s.parse().unwrap_or(1)).unwrap_or(1);
    let threads: usize = opts.get("threads").map(|s| s.parse().unwrap_or(1)).unwrap_or(1);
    let out = opts.get("out").map(PathBuf::from);
    let ref_stride: usize = opts.get("ref-stride").map(|s| s.parse().unwrap_or(3)).unwrap_or(3);
    let ref_step_min: f64 = opts.get("ref-step-min").map(|s| s.parse().unwrap_or(10.0)).unwrap_or(10.0);
    let ref_sky: usize = opts.get("ref-sky").map(|s| s.parse().unwrap_or(512)).unwrap_or(512);

    let (side, rows) = read_scene(scene_path)?;
    let stand = build_stand(side, &rows, year);
    stand.validate().map_err(|e| format!("stand invalid: {e}"))?;

    let dirs = match dirs_kind {
        "prod" => {
            let mut d = year_directions(&DirConfig::new(LATITUDE_DEG, 1.0, DIFFUSE_SHARE), seed, year);
            if opts.contains_key("prod-cut") {
                // Same cut-offs as the reference set (see reference_dirs).
                let min_sin = REF_MIN_SUN_ALT_DEG.to_radians().sin();
                d.retain(|x| match x.pass {
                    Pass::Summer => x.dir[2] >= min_sin,
                    Pass::Sky => x.dir[2] >= REF_MIN_SKY_Z,
                    Pass::Spring => true,
                });
            }
            d
        }
        "ref" => reference_dirs(ref_stride, ref_step_min, ref_sky),
        "single" => {
            // One summer direction of weight 1, for checks against the numpy tracer.
            let alt: f64 = opts.get("alt").and_then(|s| s.parse().ok()).unwrap_or(60.0);
            let az: f64 = opts.get("az").and_then(|s| s.parse().ok()).unwrap_or(0.0);
            let (a, z) = (alt.to_radians(), az.to_radians());
            vec![Direction {
                dir: [a.cos() * z.sin(), a.cos() * z.cos(), a.sin()],
                weight: 1.0,
                pass: Pass::Summer,
            }]
        }
        other => return Err(format!("--dirs must be prod, ref or single, got {other}")),
    };
    let cfg = LightConfig {
        floor_cell_m: FLOOR_CELL_M,
        ray_m: RAY_M,
        voxel_m: Some(VOXEL_M),
        torus: true,
    };

    let block_override: Option<usize> = opts.get("block").and_then(|s| s.parse().ok());
    let (res, secs) = match engine {
        "r0" => run_engine(&R0, &stand, &dirs, &cfg, threads, block_override),
        "c1" => run_engine(&C1Voxel::new(VOXEL_M), &stand, &dirs, &cfg, threads, block_override),
        "c2" => run_engine(&C2Fragment, &stand, &dirs, &cfg, threads, block_override),
        other => return Err(format!("--engine must be r0, c1 or c2, got {other}")),
    };

    // Energy closure per pass (absolute mol, relative to incident × area).
    let r = res.energy_residual();
    let area = res.floor.area_m2();
    let rel = |v: f64, inc: f64| if inc > 0.0 { v / (inc * area) } else { 0.0 };
    let closure_sp = rel(r.spring, res.incident.spring);
    let closure_su = rel(r.summer, res.incident.summer);
    let closure_sk = rel(r.sky, res.incident.sky);

    println!(
        "TIMING engine={engine} scene={} dirs={dirs_kind} n_dirs={} n_crowns={} threads={threads} seconds={secs:.4}",
        PathBuf::from(scene_path).file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        dirs.len(),
        stand.trees.len()
    );
    println!(
        "CLOSURE engine={engine} spring={closure_sp:.3e} summer={closure_su:.3e} sky={closure_sk:.3e}"
    );
    if let Some(dir) = out {
        write_outputs(&dir, &stand, &res)?;
        println!("WROTE {}", dir.display());
    }
    Ok(())
}
