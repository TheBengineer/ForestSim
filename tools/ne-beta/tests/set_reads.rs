//! `--set` read tracking through the `sim` binary. `export-manifest` runs the whole setup
//! (parameters, settings, starting stand, light choice) and writes the manifest without
//! simulating, so these checks are quick.

use std::path::PathBuf;
use std::process::{Command, Output};

const REGISTRY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../tuning/registry.csv");

/// Run `sim export-manifest` with the given light and `--set` pairs. Returns the process
/// output and the manifest path.
fn export(tag: &str, light: &str, sets: &[&str]) -> (Output, PathBuf) {
    let out = std::env::temp_dir().join(format!("ne_beta_set_reads_{tag}_{}.json", std::process::id()));
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_sim"));
    cmd.arg("export-manifest").args(["--registry", REGISTRY, "--light", light, "--out"]).arg(&out);
    for s in sets {
        cmd.args(["--set", s]);
    }
    (cmd.output().expect("sim runs"), out)
}

#[test]
fn unread_set_key_is_an_error_that_names_the_key_and_light() {
    let (out, path) = export("c2", "c2", &["voxel_m=1.0"]);
    assert!(!out.status.success(), "voxel_m under c2 must be refused");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("voxel_m") && err.contains("c2"), "{err}");
    assert!(!path.exists(), "no manifest is written for a refused run");
}

#[test]
fn key_read_by_its_own_light_is_accepted_and_recorded() {
    let (out, path) = export("c1", "c1", &["voxel_m=1.0"]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&path).expect("manifest written");
    assert!(text.contains("\"set_values\": \"voxel_m=1.0\""), "{text}");
    let _ = std::fs::remove_file(&path);
}

#[test]
fn manifest_without_set_values_records_an_empty_field() {
    let (out, path) = export("none", "c2", &[]);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let text = std::fs::read_to_string(&path).expect("manifest written");
    assert!(text.contains("\"set_values\": \"\""), "{text}");
    let _ = std::fs::remove_file(&path);
}
