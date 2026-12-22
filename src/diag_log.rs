//! Optional local JSONL diagnostic logger controlled by `RUSTJIG_DIAGNOSTIC_LOG`.
//! Intentionally omits tool arguments, prompts, source code, and tool outputs.

use crate::json::{self, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn log_tool_event(tool: &str, elapsed_ms: u128, ok: bool) {
    let Ok(path) = std::env::var("RUSTJIG_DIAGNOSTIC_LOG") else {
        return;
    };
    if path.trim().is_empty() {
        return;
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let line = json::obj([
        ("ts", Value::Number(ts as f64)),
        ("tool", Value::String(tool.to_string())),
        ("elapsed_ms", Value::Number(elapsed_ms as f64)),
        ("ok", Value::Bool(ok)),
    ])
    .to_json_string();
    if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(f, "{line}");
    }
}
