//! Antora living documentation generator for Rust workspaces.

use crate::analyzer;
use std::fs;
use std::path::Path;

pub fn render_antora_docs(workspace: &Path) -> Result<Vec<String>, String> {
    let docs_root = workspace.join("docs");
    let pages_dir = docs_root.join("modules").join("ROOT").join("pages");
    let root_dir = docs_root.join("modules").join("ROOT");
    fs::create_dir_all(&pages_dir).map_err(|e| format!("create docs pages dir failed: {e}"))?;

    let mut written = Vec::new();
    let ws_name = workspace
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("rust-project");

    let antora_yml = docs_root.join("antora.yml");
    if !antora_yml.exists() {
        let content = format!(
            "name: {ws_name}\ntitle: {ws_name}\nversion: '1.0'\nnav:\n  - modules/ROOT/nav.adoc\n"
        );
        fs::write(&antora_yml, content).map_err(|e| format!("write antora.yml failed: {e}"))?;
        written.push(antora_yml.display().to_string());
    }

    let syms = analyzer::extract_symbols(workspace);
    let findings = analyzer::scan_findings(workspace);

    let mut arch = format!(
        "= {ws_name} — Living Architecture\n\nGenerated deterministically by `rustjig`.\n\n== Symbols ({})\n\n|===\n| File | Line | Kind | Name | Visibility\n",
        syms.len()
    );
    for s in &syms {
        let vis = if s.is_pub { "pub" } else { "private" };
        arch.push_str(&format!(
            "| `{}` | {} | `{}` | `{}` | {}\n",
            s.file, s.line, s.kind, s.name, vis
        ));
    }
    arch.push_str("|===\n\n== Static Audit Summary\n\n");
    if findings.is_empty() {
        arch.push_str("No static findings detected.\n");
    } else {
        for f in &findings {
            arch.push_str(&format!(
                "* `{}` ({}:{}) — {}\n",
                f.rule, f.file, f.line, f.message
            ));
        }
    }

    let index_path = pages_dir.join("index.adoc");
    fs::write(&index_path, arch).map_err(|e| format!("write index.adoc failed: {e}"))?;
    written.push(index_path.display().to_string());

    let nav_path = root_dir.join("nav.adoc");
    if !nav_path.exists() {
        fs::write(&nav_path, "* xref:index.adoc[Overview]\n")
            .map_err(|e| format!("write nav.adoc failed: {e}"))?;
        written.push(nav_path.display().to_string());
    }

    Ok(written)
}

fn slug_for(rel: &str) -> String {
    rel.trim_end_matches(".rs")
        .replace(['/', '\\', '.'], "_")
}

/// Returns the next `.rs` file that does not yet have a matching Antora page under
/// `docs/modules/ROOT/pages/<slug>.adoc`, along with its extracted symbols.
pub fn next_slice(workspace: &Path) -> Option<(String, String, Vec<String>)> {
    let pages_dir = workspace.join("docs").join("modules").join("ROOT").join("pages");
    let files = analyzer::collect_rs_files(workspace);
    let syms = analyzer::extract_symbols(workspace);

    for file in files {
        let rel = analyzer::rel_path(workspace, &file);
        let slug = slug_for(&rel);
        let page_path = pages_dir.join(format!("{slug}.adoc"));
        if !page_path.exists() {
            let file_syms: Vec<String> = syms
                .iter()
                .filter(|s| s.file == rel)
                .map(|s| format!("{} {} (line {})", s.kind, s.name, s.line))
                .collect();
            return Some((rel, slug, file_syms));
        }
    }
    None
}

/// Commits an Antora documentation slice for `rel_file` and appends it to `nav.adoc`.
pub fn commit_slice(workspace: &Path, rel_file: &str, body_adoc: &str) -> Result<String, String> {
    let docs_root = workspace.join("docs");
    let root_dir = docs_root.join("modules").join("ROOT");
    let pages_dir = root_dir.join("pages");
    fs::create_dir_all(&pages_dir).map_err(|e| format!("create pages dir failed: {e}"))?;

    let slug = slug_for(rel_file);
    let page_name = format!("{slug}.adoc");
    let page_path = pages_dir.join(&page_name);
    let content = format!("= `{rel_file}`\n\n{body_adoc}\n");
    fs::write(&page_path, content).map_err(|e| format!("write {page_name} failed: {e}"))?;

    let nav_path = root_dir.join("nav.adoc");
    let nav_entry = format!("* xref:{page_name}[`{rel_file}`]\n");
    let existing = fs::read_to_string(&nav_path).unwrap_or_default();
    if !existing.contains(&page_name) {
        let updated = format!("{existing}{nav_entry}");
        fs::write(&nav_path, updated).map_err(|e| format!("update nav.adoc failed: {e}"))?;
    }

    Ok(page_path.display().to_string())
}
