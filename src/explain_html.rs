//! Self-contained interactive HTML explain generator (`harness.html`).

use std::fs;
use std::path::Path;

pub fn write_harness_html(workspace: &Path, tools: &[(&str, &str)]) -> Result<String, String> {
    let mut rows = String::new();
    for (name, desc) in tools {
        rows.push_str(&format!(
            "<tr><td><code>{name}</code></td><td>{desc}</td></tr>\n"
        ));
    }

    let html = format!(
        r#"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>rustjig Harness</title>
<style>
  body {{ font-family: system-ui, sans-serif; max-width: 900px; margin: 2rem auto; padding: 0 1rem; background: #0f172a; color: #e2e8f0; }}
  h1 {{ color: #38bdf8; }}
  table {{ width: 100%; border-collapse: collapse; margin-top: 1rem; }}
  th, td {{ text-align: left; padding: 0.6rem 0.8rem; border-bottom: 1px solid #334155; }}
  code {{ color: #f59e0b; }}
</style>
</head>
<body>
  <h1>rustjig v0.1.0 — Deterministic Agent Harness</h1>
  <p>Zero-dependency Rust MCP server &amp; CLI with {} tools.</p>
  <table>
    <thead><tr><th>Tool</th><th>Description</th></tr></thead>
    <tbody>
{rows}
    </tbody>
  </table>
</body>
</html>
"#,
        tools.len()
    );

    let out_path = workspace.join("harness.html");
    fs::write(&out_path, html).map_err(|e| format!("write harness.html failed: {e}"))?;
    Ok(out_path.display().to_string())
}
