//! Deterministic wrappers around `cargo check`, `cargo clippy`, `cargo fmt --check`,
//! and `cargo test`.

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const DEFAULT_CARGO_TIMEOUT_SECS: u64 = 180;

fn cargo_timeout() -> Duration {
    let secs = std::env::var("RUSTJIG_CARGO_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(DEFAULT_CARGO_TIMEOUT_SECS);
    Duration::from_secs(secs)
}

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
    let timeout = cargo_timeout();
    let mut child = match Command::new("cargo")
        .args(args)
        .current_dir(workspace)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return CommandResult {
                command: display,
                ok: false,
                exit_code: -1,
                stdout: String::new(),
                stderr: format!("failed to spawn cargo: {e}"),
            };
        }
    };

    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let mut stdout = String::new();
                let mut stderr = String::new();
                if let Some(mut out) = child.stdout.take() {
                    let _ = out.read_to_string(&mut stdout);
                }
                if let Some(mut err) = child.stderr.take() {
                    let _ = err.read_to_string(&mut stderr);
                }
                return CommandResult {
                    command: display,
                    ok: status.success(),
                    exit_code: status.code().unwrap_or(-1),
                    stdout,
                    stderr,
                };
            }
            Ok(None) => {
                if start.elapsed() >= timeout {
                    let _ = child.kill();
                    let _ = child.wait();
                    return CommandResult {
                        command: display,
                        ok: false,
                        exit_code: -1,
                        stdout: String::new(),
                        stderr: format!("cargo command timed out after {}s", timeout.as_secs()),
                    };
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => {
                let _ = child.kill();
                return CommandResult {
                    command: display,
                    ok: false,
                    exit_code: -1,
                    stdout: String::new(),
                    stderr: format!("failed waiting for cargo: {e}"),
                };
            }
        }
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
