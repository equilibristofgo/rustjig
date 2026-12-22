//! Optional `rust-analyzer` CLI diagnostics wrapper with clean fallback to
//! `cargo check --message-format=short`.

use std::path::Path;
use std::process::Command;

pub fn diagnostics(workspace: &Path) -> String {
    if let Ok(out) = Command::new("rust-analyzer")
        .args(["diagnostics", "."])
        .current_dir(workspace)
        .output()
    {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            return format!(
                "rust-analyzer diagnostics (ok):\n{}{}",
                stdout,
                if stderr.trim().is_empty() {
                    String::new()
                } else {
                    format!("\n{stderr}")
                }
            );
        }
    }

    match Command::new("cargo")
        .args(["check", "--all-targets", "--message-format=short"])
        .current_dir(workspace)
        .output()
    {
        Ok(out) => {
            let status = if out.status.success() { "PASS" } else { "FAIL" };
            let stderr = String::from_utf8_lossy(&out.stderr);
            format!(
                "lsp diagnostics fallback (cargo check --message-format=short) [{status}]:\n{}",
                stderr.trim()
            )
        }
        Err(e) => format!("failed to run diagnostics: {e}"),
    }
}
