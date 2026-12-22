//! 0-token human workbench prompt generator (`.rustjig_human_prompt.md`).

use crate::analyzer;
use std::fs;
use std::path::Path;

pub fn write_human_prompt(workspace: &Path) -> Result<String, String> {
    let abs = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
    let syms = analyzer::extract_symbols(&abs);
    let findings = analyzer::scan_findings(&abs);

    let mut md = format!(
        "# rustjig Human Workbench — `{}`\n\n",
        abs.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("workspace")
    );
    md.push_str("## Verification Commands\n\n```bash\ncargo fmt --check\ncargo check --all-targets\ncargo clippy --all-targets -- -D warnings\ncargo test\n```\n\n");

    md.push_str(&format!("## Symbols ({})\n\n", syms.len()));
    for s in syms.iter().take(40) {
        let vis = if s.is_pub { "pub " } else { "" };
        md.push_str(&format!(
            "- [{}:{}](file://{}/{}#L{}) — `{}{} {}`\n",
            s.file,
            s.line,
            abs.display(),
            s.file,
            s.line,
            vis,
            s.kind,
            s.name
        ));
    }

    md.push_str(&format!("\n## Static Findings ({})\n\n", findings.len()));
    if findings.is_empty() {
        md.push_str("No static findings.\n");
    } else {
        for f in &findings {
            md.push_str(&format!(
                "- [{}] [{}:{}](file://{}/{}#L{}) `{}` — {}\n",
                f.severity,
                f.file,
                f.line,
                abs.display(),
                f.file,
                f.line,
                f.rule,
                f.message
            ));
        }
    }

    let out_path = abs.join(".rustjig_human_prompt.md");
    fs::write(&out_path, md).map_err(|e| format!("write .rustjig_human_prompt.md failed: {e}"))?;
    Ok(out_path.display().to_string())
}
