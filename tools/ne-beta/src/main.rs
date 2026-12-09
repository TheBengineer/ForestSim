//! `sim`: command-line skeleton for ne-beta (T01). Only `validate` is live in
//! wave 1; the other subcommands are reserved and report "not implemented".

use ne_beta::params::{Params, Registry};
use std::process::ExitCode;

/// Subcommand name, one-line description, owning task.
const SUBCOMMANDS: [(&str, &str, &str); 7] = [
    ("run", "run a simulation and write outputs", "T26"),
    ("validate", "check a parameter file against a registry", "T04"),
    ("verify", "check run invariants", "T27"),
    ("inspect-run", "summarise a run directory", "T26"),
    ("benchmark", "time the light model on a scene", "T26"),
    ("compare", "compare two runs", "T26"),
    ("export-manifest", "write manifest.json for a parameter file", "T26"),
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
         --registry <csv>  registry CSV (required)\n",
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

fn validate(args: &[String]) -> Result<String, String> {
    let reg_path = opt(args, "--registry").ok_or("validate needs --registry <csv>")?;
    let reg_text = std::fs::read_to_string(reg_path).map_err(|e| format!("{reg_path}: {e}"))?;
    let registry = Registry::parse(&reg_text).map_err(|e| format!("{reg_path}: {e}"))?;
    let params = match opt(args, "--params") {
        Some(p) => {
            let text = std::fs::read_to_string(p).map_err(|e| format!("{p}: {e}"))?;
            Params::parse(&text, &registry).map_err(|e| format!("{p}: {e}"))?
        }
        None => Params::parse("", &registry).map_err(|e| e.to_string())?,
    };
    Ok(format!(
        "ok: {} registry rows, registry version {:016x}, {} resolved parameters, params hash {}",
        registry.len(),
        registry.version(),
        params.iter().count(),
        params.hash_hex()
    ))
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
    match cmd {
        "validate" => match validate(rest) {
            Ok(msg) => {
                println!("{msg}");
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("sim validate: {e}");
                ExitCode::from(1)
            }
        },
        other => {
            if let Some((_, _, task)) = SUBCOMMANDS.iter().find(|(n, _, _)| *n == other) {
                eprintln!("sim {other}: not implemented in wave 1 (owned by {task})");
                ExitCode::from(2)
            } else {
                eprint!("sim: unknown subcommand '{other}'\n\n{}", usage());
                ExitCode::from(2)
            }
        }
    }
}
