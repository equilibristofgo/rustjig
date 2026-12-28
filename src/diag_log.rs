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
        ("timestamp", Value::Number(ts as f64)),
        ("event", Value::String("tool_call".to_string())),
        ("tool", Value::String(tool.to_string())),
        ("elapsed_ms", Value::Number(elapsed_ms as f64)),
        ("ok", Value::Bool(ok)),
    ])
    .to_json_string();
    let mut opts = OpenOptions::new();
    opts.create(true).append(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.mode(0o600);
    }
    match opts.open(path) {
        Ok(mut f) => {
            if let Err(e) = writeln!(f, "{line}") {
                eprintln!("[RUSTJIG_DIAGNOSTIC_LOG] Unable to write log: {e}");
            }
        }
        Err(e) => eprintln!("[RUSTJIG_DIAGNOSTIC_LOG] Unable to open log: {e}"),
    }
}
