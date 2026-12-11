//! `sim`: command-line interface for ne-beta. `validate` checks a parameter file
//! (T04). The run commands drive the annual loop (T26, `sim.rs`). `run --check`
//! checks every invariant each year. `verify` checks the manifest hash, the file layout,
//! and the physical checks on the written files (T27, `verify.rs`).

use ne_beta::params::{Params, Registry};
use ne_beta::sim::{self, LightKind, RunOptions, Settings};
use ne_beta::state::Stand;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

/// Subcommand name, one-line description, owning task.
const SUBCOMMANDS: [(&str, &str, &str); 8] = [
    ("run", "run a simulation and write outputs; --check runs the invariants", "T26"),
    ("validate", "check a parameter file against a registry", "T04"),
    ("verify", "check a run directory: manifest hash, file layout and physical checks", "T27"),
    ("inspect-run", "summarise a run directory", "T26"),
    ("benchmark", "time the annual loop on a demo stand", "T26"),
    ("compare", "compare two run directories byte for byte", "T26"),
    ("export-manifest", "write manifest.json for a configuration, without running", "T26"),
    ("help", "show this message", "T01"),
];

fn usage() -> String {
    let mut s = String::from(
        "sim: beta NE stand simulator\n\n\
         usage: sim <subcommand> [options]\n\n\
         subcommands:\n",
    );
    for (name, desc, task) in SUBCOMMANDS {
        s.push_str(&format!("  {name:<16} {desc} ({task})\n"));
    }
    s.push_str(
        "\noptions for validate:\n  --params <file>    parameter file (name = value lines)\n  \
         --registry <csv>  registry CSV (required)\n\
         \noptions for run, benchmark and export-manifest:\n  \
         --registry <csv>  registry CSV (required)\n  \
         --params <file>   parameter file (optional)\n  \
         --set <name=value> override one parameter (repeatable; checked against its range; refused if the light never reads it)\n  \
         --light <name>    open | r0 | c1 | c2 | c3 (default r0)\n  \
         --years <n>       simulated years (default 230)\n  \
         --seed <n>        run seed (default 1)\n  \
         --threads <n>     worker threads (default: available cores)\n  \
         --stand <name>    demo | pasture (default demo)\n  \
         --start-year <y>  first simulated year (default 2000)\n  \
         --seed-input <x>  seed rain, seedlings per m² per year (default 0.05)\n  \
         --out <dir>       output directory (run); manifest file (export-manifest)\n  \
         --check           run: check every invariant each year, write checks.csv, exit 1 on failure\n\
         \noptions for verify and inspect-run:\n  --run <dir>       run directory\n\
         \ncompare takes two run directories: sim compare <dir-a> <dir-b>\n",
    );
    s
}

/// Value following `flag` in `args`, if present.
fn opt<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .map(|s| s.as_str())
}

fn need<'a>(args: &'a [String], flag: &str) -> Result<&'a str, String> {
    opt(args, flag).ok_or_else(|| format!("missing {flag}"))
}

fn parse_num<T: std::str::FromStr>(args: &[String], flag: &str, default: T) -> Result<T, String> {
    match opt(args, flag) {
        None => Ok(default),
        Some(v) => v.parse().map_err(|_| format!("{flag} must be a number, got '{v}'")),
    }
}

/// Registry and parameter set from `--registry` and the optional `--params`.
/// Applied `--set` pairs, in the order given, with the values as written (trimmed).
type SetPairs = Vec<(String, String)>;

fn load_params(args: &[String]) -> Result<(Registry, Params, SetPairs), String> {
    let reg_path = need(args, "--registry")?;
    let reg_text = std::fs::read_to_string(reg_path).map_err(|e| format!("{reg_path}: {e}"))?;
    let registry = Registry::parse(&reg_text).map_err(|e| format!("{reg_path}: {e}"))?;
    let mut text = match opt(args, "--params") {
        Some(p) => std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?,
        None => String::new(),
    };
    // `--set name=value` (repeatable) overrides the parameter file and the registry value.
    // A set name replaces any line for it in the file; the registry range still applies.
    let mut sets: Vec<(String, String)> = Vec::new();
    for (i, a) in args.iter().enumerate() {
        if a == "--set" {
            let pair = args.get(i + 1).ok_or("--set needs name=value")?;
            let (name, value) = pair.split_once('=').ok_or_else(|| format!("--set {pair}: expected name=value"))?;
            sets.push((name.trim().to_string(), value.trim().to_string()));
        }
    }
    if !sets.is_empty() {
        let names: Vec<&str> = sets.iter().map(|(n, _)| n.as_str()).collect();
        let kept: Vec<&str> = text
            .lines()
            .filter(|line| {
                let key = line.split('#').next().unwrap_or("").split('=').next().unwrap_or("").trim();
                !names.contains(&key)
            })
            .collect();
        text = kept.join("\n");
        for (name, value) in &sets {
            text.push_str(&format!("\n{name} = {value}"));
        }
    }
    let params = Params::parse(&text, &registry).map_err(|e| match opt(args, "--params") {
        Some(p) => format!("{p}: {e}"),
        None => e.to_string(),
    })?;
    Ok((registry, params, sets))
}

/// Run options from the command line, and the starting-stand name.
fn run_options(args: &[String]) -> Result<(RunOptions, String), String> {
    let default_threads = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    let defaults = RunOptions::default();
    let light = LightKind::parse(opt(args, "--light").unwrap_or("r0"))?;
    let options = RunOptions {
        seed: parse_num(args, "--seed", defaults.seed)?,
        years: parse_num(args, "--years", defaults.years)?,
        threads: parse_num(args, "--threads", default_threads)?,
        light,
        start_year: parse_num(args, "--start-year", defaults.start_year)?,
        seed_input_per_m2_yr: parse_num(args, "--seed-input", defaults.seed_input_per_m2_yr)?,
    };
    let stand = opt(args, "--stand").unwrap_or("demo").to_string();
    Ok((options, stand))
}

/// Git commit the binary was built from (short hash, set by `build.rs`), or `unknown`.
/// It is fixed at build time, so a run launched from another checkout still names this build.
fn git_commit() -> String {
    env!("NE_BETA_GIT_COMMIT").to_string()
}

/// Progress line for `run`, written to stderr every 25 simulated years. `done` is the number
/// of years simulated so far, `year` the calendar year just finished.
fn progress_line(done: u64, year: i32, elapsed_s: f64) -> Option<String> {
    (done % PROGRESS_EVERY_YEARS == 0).then(|| {
        format!("progress: {done} years simulated, year {year}, {elapsed_s:.1} s elapsed")
    })
}

/// Years between progress lines on stderr.
const PROGRESS_EVERY_YEARS: u64 = 25;

fn validate(args: &[String]) -> Result<String, String> {
    let (registry, params, _) = load_params(args)?;
    Ok(format!(
        "ok: {} registry rows, registry version {:016x}, {} resolved parameters, params hash {}",
        registry.len(),
        registry.version(),
        params.iter().count(),
        params.hash_hex()
    ))
}

/// The starting stand, its manifest description and the applied `--set` pairs.
struct Built {
    stand: Stand,
    desc: String,
    set_values: SetPairs,
}

/// Registry, parameters, settings and the starting stand, from the command line.
/// Refuses a `--set` name that the selected light model never reads.
fn prepare(args: &[String]) -> Result<(Registry, Params, Settings, Built), String> {
    let (registry, params, sets) = load_params(args)?;
    let (mut options, stand_kind) = run_options(args)?;
    // The seed rain comes from the registry (seed_input) unless --seed-input is given.
    if opt(args, "--seed-input").is_none() {
        options.seed_input_per_m2_yr = params.value_or("seed_input", options.seed_input_per_m2_yr)?;
    }
    let settings = Settings::new(&params, options)?;
    let stand = sim::initial_stand(&stand_kind, &settings)?;
    sim::check_set_reads(&params, &sets, settings.options.light)?;
    let desc = sim::stand_description(&stand_kind, &stand);
    Ok((registry, params, settings, Built { stand, desc, set_values: sets }))
}

fn cmd_run(args: &[String]) -> Result<String, String> {
    let out_dir = PathBuf::from(need(args, "--out")?);
    let check = args.iter().any(|a| a == "--check");
    let (registry, params, settings, built) = prepare(args)?;
    let model = sim::light_model(settings.options.light, &settings)?;
    let mut stand = built.stand;
    let started = std::time::Instant::now();
    let voxel_path = opt(args, "--voxels-out");
    if voxel_path.is_some() && settings.options.light != LightKind::C1 {
        return Err("--voxels-out needs --light c1 (the voxel model)".into());
    }
    // Voxels are exported after every simulated year, so the file holds the whole run.
    let mut vox_csv = String::from("year,ix,iy,iz,x_m,y_m,z_m,voxel_m,k_per_m,owners,dominant_tree\n");
    let mut vox_rows = 0usize;
    let v = settings.voxel_m;
    let mut done = 0u64;
    let out = sim::run_observed(&mut stand, &settings, model.as_ref(), |st, year| {
        done += 1;
        if let Some(line) = progress_line(done, year, started.elapsed().as_secs_f64()) {
            eprintln!("{line}");
        }
        if voxel_path.is_none() {
            return;
        }
        for r in &ne_beta::light::c1_voxel::voxel_rows(st, v) {
            vox_csv.push_str(&format!(
                "{},{},{},{},{:.3},{:.3},{:.3},{},{:.6},{},{}\n",
                year, r.ix, r.iy, r.iz,
                (r.ix as f64 + 0.5) * v, (r.iy as f64 + 0.5) * v, (r.iz as f64 + 0.5) * v,
                v, r.k_per_m, r.owners, r.dominant_tree
            ));
            vox_rows += 1;
        }
    })?;
    let secs = started.elapsed().as_secs_f64();
    if let Some(vpath) = voxel_path {
        if let Some(parent) = std::path::Path::new(vpath).parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("{vpath}: {e}"))?;
        }
        std::fs::write(vpath, vox_csv).map_err(|e| format!("{vpath}: {e}"))?;
        eprintln!("wrote {vox_rows} voxel rows over {} years to {vpath}", settings.options.years);
    }
    let manifest = sim::manifest(&params, registry.version(), &settings, &built.desc, &git_commit(), &built.set_values);
    sim::write_run(&out_dir, &out, &manifest).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let summary = format!(
        "ran {} years in {secs:.2} s ({} stand rows, {} tree rows); wrote {}; manifest hash {}",
        settings.options.years,
        out.stand_rows.len(),
        out.tree_rows.len(),
        out_dir.display(),
        manifest.hash_hex()
    );
    if !check {
        return Ok(summary);
    }
    sim::write_checks(&out_dir, &out.checks).map_err(|e| format!("{}: {e}", out_dir.display()))?;
    let failed: Vec<String> = out.checks.iter().filter(|c| !c.result.passed).map(|c| c.result.line()).collect();
    if failed.is_empty() {
        Ok(format!("{summary}; {} checks passed (checks.csv)", out.checks.len()))
    } else {
        Err(format!("{} of {} checks failed (see checks.csv):\n{}", failed.len(), out.checks.len(), failed.join("\n")))
    }
}

fn cmd_benchmark(args: &[String]) -> Result<String, String> {
    let (_, _, settings, built) = prepare(args)?;
    let model = sim::light_model(settings.options.light, &settings)?;
    let mut stand = built.stand;
    let trees = stand.trees.len();
    let started = std::time::Instant::now();
    sim::run(&mut stand, &settings, model.as_ref())?;
    let per_year = started.elapsed().as_secs_f64() * 1e3 / settings.options.years.max(1) as f64;
    Ok(format!(
        "light {}: {} years, {} threads, {} trees at start, {:.2} ms per year",
        settings.options.light.name(),
        settings.options.years,
        settings.options.threads,
        trees,
        per_year
    ))
}

fn cmd_export_manifest(args: &[String]) -> Result<String, String> {
    let out_path = PathBuf::from(need(args, "--out")?);
    let (registry, params, settings, built) = prepare(args)?;
    let manifest = sim::manifest(&params, registry.version(), &settings, &built.desc, &git_commit(), &built.set_values);
    if let Some(parent) = out_path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(&out_path, manifest.to_json()).map_err(|e| format!("{}: {e}", out_path.display()))?;
    Ok(format!("wrote {} (manifest hash {})", out_path.display(), manifest.hash_hex()))
}

fn cmd_verify(args: &[String]) -> Result<String, String> {
    sim::verify_run(Path::new(need(args, "--run")?))
}

fn cmd_inspect(args: &[String]) -> Result<String, String> {
    sim::inspect_run(Path::new(need(args, "--run")?))
}

fn cmd_compare(args: &[String]) -> Result<String, String> {
    let dirs: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    if dirs.len() != 2 {
        return Err("compare takes two run directories".into());
    }
    sim::compare_runs(Path::new(dirs[0]), Path::new(dirs[1]))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first().map(|s| s.as_str()) else {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    };
    if cmd == "--help" || cmd == "-h" || cmd == "help" {
        print!("{}", usage());
        return ExitCode::SUCCESS;
    }
    let rest = &args[1..];
    let result = match cmd {
        "validate" => validate(rest),
        "run" => cmd_run(rest),
        "verify" => cmd_verify(rest),
        "inspect-run" => cmd_inspect(rest),
        "benchmark" => cmd_benchmark(rest),
        "compare" => cmd_compare(rest),
        "export-manifest" => cmd_export_manifest(rest),
        other => {
            eprint!("sim: unknown subcommand '{other}'\n\n{}", usage());
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(msg) => {
            println!("{msg}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("sim {cmd}: {e}");
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_commit_is_the_build_commit_not_the_cwd() {
        let c = git_commit();
        assert!(!c.is_empty());
        assert!(
            c == "unknown" || c.chars().all(|ch| ch.is_ascii_hexdigit()),
            "git commit must be a short hash or unknown, got {c}"
        );
    }

    #[test]
    fn progress_line_every_25_years_only() {
        assert!(progress_line(1, 2001, 0.1).is_none());
        assert!(progress_line(24, 2024, 0.1).is_none());
        let line = progress_line(25, 2025, 3.456).expect("line at 25 years");
        assert_eq!(line, "progress: 25 years simulated, year 2025, 3.5 s elapsed");
        assert!(progress_line(50, 2050, 7.0).is_some());
        assert!(progress_line(51, 2051, 7.0).is_none());
    }
}
