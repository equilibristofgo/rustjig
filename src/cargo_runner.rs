//! Deterministic wrappers around `cargo check`, `cargo clippy`, `cargo fmt --check`,
//! and `cargo test`.

use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct CommandResult {
    pub command: String,
    pub ok: bool,
    pub exit_code: i32,
    pub stdout: String,
    pub stderr: String,
}

fn run_cargo(workspace: &Path, args: &[&str]) -> CommandResult {
    let display = format!("cargo {}", args.join(" "));
    if !workspace.join("Cargo.toml").exists() {
        return CommandResult {
            command: display,
            ok: false,
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("No Cargo.toml found in {}", workspace.display()),
        };
    }
    match Command::new("cargo")
        .args(args)
        .current_dir(workspace)
        .output()
    {
        Ok(out) => CommandResult {
            command: display,
            ok: out.status.success(),
            exit_code: out.status.code().unwrap_or(-1),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        },
        Err(e) => CommandResult {
            command: display,
            ok: false,
            exit_code: -1,
            stdout: String::new(),
            stderr: format!("failed to spawn cargo: {e}"),
        },
    }
}

pub fn cargo_check(workspace: &Path) -> CommandResult {
    run_cargo(workspace, &["check", "--all-targets"])
}

pub fn cargo_clippy(workspace: &Path) -> CommandResult {
    run_cargo(workspace, &["clippy", "--all-targets", "--", "-D", "warnings"])
}

pub fn cargo_fmt_check(workspace: &Path) -> CommandResult {
    run_cargo(workspace, &["fmt", "--check"])
}

pub fn cargo_test(workspace: &Path) -> CommandResult {
    run_cargo(workspace, &["test"])
}
