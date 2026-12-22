//! Lightweight transactional file snapshot, surgical search/replace patching,
//! and rollback helpers (zero external dependencies).

use crate::cargo_runner;
use std::fs;
use std::path::Path;
use std::process::Command;

pub fn git_status(workspace: &Path) -> Result<String, String> {
    let out = Command::new("git")
        .args(["status", "--short"])
        .current_dir(workspace)
        .output()
        .map_err(|e| format!("failed to run git status: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn git_rollback_file(workspace: &Path, rel_file: &str) -> Result<String, String> {
    let out = Command::new("git")
        .args(["checkout", "--", rel_file])
        .current_dir(workspace)
        .output()
        .map_err(|e| format!("failed to run git checkout: {e}"))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into_owned());
    }
    Ok(format!("Rolled back {rel_file} via git checkout"))
}

/// Applies an exact search/replace patch inside `rel_file`, runs `cargo check` and
/// `cargo test`, and automatically restores the original file contents if either fails.
pub fn apply_patch_with_tdd_guard(
    workspace: &Path,
    rel_file: &str,
    search: &str,
    replace: &str,
) -> Result<String, String> {
    if search.is_empty() {
        return Err("search pattern cannot be empty".into());
    }
    let path = workspace.join(rel_file);
    let original =
        fs::read_to_string(&path).map_err(|e| format!("failed to read {rel_file}: {e}"))?;
    if !original.contains(search) {
        return Err(format!("search snippet not found in {rel_file}"));
    }
    let patched = original.replacen(search, replace, 1);
    fs::write(&path, &patched).map_err(|e| format!("failed to write {rel_file}: {e}"))?;

    let chk = cargo_runner::cargo_check(workspace);
    if !chk.ok {
        let _ = fs::write(&path, &original);
        return Err(format!(
            "cargo check failed; rolled back {rel_file}:\n{}",
            chk.stderr.trim()
        ));
    }

    let tst = cargo_runner::cargo_test(workspace);
    if !tst.ok {
        let _ = fs::write(&path, &original);
        return Err(format!(
            "cargo test failed; rolled back {rel_file}:\n{}\n{}",
            tst.stdout.trim(),
            tst.stderr.trim()
        ));
    }

    Ok(format!(
        "Patch applied to {rel_file} (cargo check & cargo test PASS)"
    ))
}
