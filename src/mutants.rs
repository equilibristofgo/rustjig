//! Optional mutation testing wrapper around `cargo-mutants`.

use std::path::Path;
use std::process::Command;

pub fn check_or_run(workspace: &Path, run: bool) -> String {
    let installed = Command::new("cargo")
        .args(["mutants", "--version"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !installed {
        return "cargo-mutants is not installed (optional). Install with: cargo install cargo-mutants".into();
    }
    if !run {
        return "cargo-mutants is installed and ready.".into();
    }

    match Command::new("cargo")
        .args(["mutants", "--in-place", "--timeout", "30"])
        .current_dir(workspace)
        .output()
    {
        Ok(out) => {
            let status = if out.status.success() { "PASS" } else { "FAIL" };
            format!(
                "cargo mutants [{status}]:\n{}\n{}",
                String::from_utf8_lossy(&out.stdout).trim(),
                String::from_utf8_lossy(&out.stderr).trim()
            )
        }
        Err(e) => format!("failed to run cargo mutants: {e}"),
    }
}
