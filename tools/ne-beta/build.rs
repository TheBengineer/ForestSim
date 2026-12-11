//! Build script: records the short git commit of the source tree in `NE_BETA_GIT_COMMIT`,
//! so the manifest names the build's commit rather than the caller's working directory.
//! Falls back to `unknown` when git or the repository is not available.

use std::process::Command;

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn main() {
    // HEAD moves when the branch changes; the ref it names moves on each commit.
    // `git rev-parse --git-path` resolves both for plain clones and for worktrees.
    if let Some(p) = git(&["rev-parse", "--git-path", "HEAD"]) {
        println!("cargo:rerun-if-changed={p}");
    }
    if let Some(r) = git(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(p) = git(&["rev-parse", "--git-path", &r]) {
            println!("cargo:rerun-if-changed={p}");
        }
    }
    let commit = git(&["rev-parse", "--short", "HEAD"]).unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env=NE_BETA_GIT_COMMIT={commit}");
}
