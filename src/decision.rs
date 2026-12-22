//! Intent router for `rustjig` goals with optional real HTTP POST to `CLEF_ENDPOINT`
//! (uses `curl` to keep zero external Rust crate dependencies) and clean deterministic fallback.

use crate::json::{self, Value};
use std::process::Command;

pub fn route_intent(goal: &str) -> String {
    if let Ok(endpoint) = std::env::var("CLEF_ENDPOINT") {
        let trimmed = endpoint.trim();
        if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            let payload = json::obj([("goal", Value::String(goal.to_string()))]).to_json_string();
            if let Ok(out) = Command::new("curl")
                .args([
                    "-sS",
                    "-m",
                    "5",
                    "-H",
                    "Content-Type: application/json",
                    "-d",
                    &payload,
                    trimmed,
                ])
                .output()
            {
                if out.status.success() {
                    let body = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !body.is_empty() {
                        return format!("CLEF_ENDPOINT ({trimmed}) response:\n{body}");
                    }
                }
            }
        }
    }

    let g = goal.to_lowercase();
    let (tool, reason) = if g.contains("test") || g.contains("prueba") {
        ("rust_test", "Run unit/integration tests via cargo test.")
    } else if g.contains("clippy") || g.contains("lint") {
        ("rust_clippy", "Run strict clippy lints (-D warnings).")
    } else if g.contains("fmt") || g.contains("format") {
        ("rust_fmt_check", "Verify formatting with cargo fmt --check.")
    } else if g.contains("audit") || g.contains("secret") || g.contains("unsafe") {
        ("rust_audit", "Run static security and safety rules.")
    } else if g.contains("doc") || g.contains("antora") {
        ("rust_doc_render", "Generate living Antora docs.")
    } else if g.contains("human") || g.contains("workbench") {
        ("rust_human_prompt", "Generate 0-token human workbench prompt.")
    } else if g.contains("search") || g.contains("buscar") || g.contains("find") {
        ("rust_search_code", "Search Rust source with token/trigram scoring.")
    } else if g.contains("mutant") || g.contains("mutación") {
        ("rust_mutants", "Check or run cargo-mutants mutation testing.")
    } else if g.contains("debug") || g.contains("lldb") || g.contains("gdb") {
        ("rust_debug_check", "Probe installed runtime debuggers.")
    } else if g.contains("pr") || g.contains("gate") || g.contains("check") {
        ("rust_prepare_pr", "Run full PR gate (fmt + check + clippy + test + audit).")
    } else if g.contains("symbol") || g.contains("símbolo") {
        ("rust_symbols", "Extract symbol index across the workspace.")
    } else {
        ("rust_prepare_pr", "Default safe verification gate.")
    };

    let clef = std::env::var("CLEF_ENDPOINT").unwrap_or_else(|_| "deterministic".into());
    format!("Recommended tool: `{tool}`\nReason: {reason}\nRouter mode: {clef}")
}
