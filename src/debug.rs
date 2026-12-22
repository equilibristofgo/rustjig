//! Runtime debugger discovery helper (`rust-lldb`, `lldb`, `rust-gdb`, `gdb`).

use std::process::Command;

pub fn probe_debuggers() -> String {
    let mut found = Vec::new();
    for bin in ["rust-lldb", "lldb", "rust-gdb", "gdb"] {
        if let Ok(out) = Command::new(bin).arg("--version").output() {
            if out.status.success() {
                let first = String::from_utf8_lossy(&out.stdout)
                    .lines()
                    .next()
                    .unwrap_or("available")
                    .to_string();
                found.push(format!("- {bin}: {first}"));
            }
        }
    }
    if found.is_empty() {
        "No runtime debugger detected (checked rust-lldb, lldb, rust-gdb, gdb).".into()
    } else {
        format!("Detected runtime debuggers:\n{}", found.join("\n"))
    }
}
