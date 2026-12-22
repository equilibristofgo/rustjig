use rustjig::{analyzer, decision, docs, explain_html, human, json, mcp, rules, search};
use std::fs;
use std::path::PathBuf;

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustjig_test_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn json_roundtrip() {
    let input = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{"ok":true,"arr":[1,2,3]}}"#;
    let parsed = json::parse(input).unwrap();
    assert_eq!(parsed.get("method").and_then(|v| v.as_str()), Some("tools/list"));
    assert_eq!(
        parsed
            .get("params")
            .and_then(|p| p.get("ok"))
            .and_then(|v| v.as_bool()),
        Some(true)
    );
    let encoded = parsed.to_json_string();
    let reparsed = json::parse(&encoded).unwrap();
    assert_eq!(parsed, reparsed);
}

#[test]
fn analyzer_detects_symbols_and_findings() {
    let dir = temp_dir("scan");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("lib.rs"),
        r#"
pub struct Task {
    pub id: u64,
}

pub fn risky(x: Option<u64>) -> u64 {
    x.unwrap()
}

#[cfg(test)]
mod tests {
    #[test]
    fn ok_test() {
        assert_eq!(Some(1).unwrap(), 1);
    }
}
"#,
    )
    .unwrap();

    let syms = analyzer::extract_symbols(&dir);
    assert!(syms.iter().any(|s| s.kind == "struct" && s.name == "Task" && s.is_pub));
    assert!(syms.iter().any(|s| s.kind == "fn" && s.name == "risky" && s.is_pub));
    assert!(syms.iter().any(|s| s.kind == "fn" && s.name == "ok_test" && s.is_test));

    let findings = analyzer::scan_findings(&dir);
    assert_eq!(findings.len(), 1);
    assert_eq!(findings[0].rule, "noUnwrapInProd");

    let count = rules::save_baseline(&dir, &findings).unwrap();
    assert_eq!(count, 1);
    let baseline = rules::load_baseline(&dir);
    let (new_f, baselined) = rules::filter_against_baseline(&findings, &baseline);
    assert!(new_f.is_empty());
    assert_eq!(baselined, 1);

    let hits = search::search(&dir, "risky", 5);
    assert!(!hits.is_empty());
    assert_eq!(hits[0].file, "src/lib.rs");

    let docs_files = docs::render_antora_docs(&dir).unwrap();
    assert!(docs_files.iter().any(|p| p.ends_with("index.adoc")));

    let human_file = human::write_human_prompt(&dir).unwrap();
    assert!(human_file.ends_with(".rustjig_human_prompt.md"));

    let html_file = explain_html::write_harness_html(&dir, mcp::TOOLS).unwrap();
    assert!(html_file.ends_with("harness.html"));

    assert!(decision::route_intent("run clippy lints").contains("rust_clippy"));
    assert!(decision::route_intent("generar docs antora").contains("rust_doc_render"));

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn tx_apply_patch_rolls_back_on_failure() {
    let dir = temp_dir("tx_guard");
    let src = dir.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        dir.join("Cargo.toml"),
        "[package]\nname = \"tx_demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let original = "pub fn answer() -> u32 { 42 }\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn checks_answer() { assert_eq!(super::answer(), 42); }\n}\n";
    fs::write(src.join("lib.rs"), original).unwrap();

    // Failing test patch must auto-rollback
    let err = rustjig::tx::apply_patch_with_tdd_guard(&dir, "src/lib.rs", "42", "99");
    assert!(err.is_err());
    assert_eq!(fs::read_to_string(src.join("lib.rs")).unwrap(), original);

    let _ = fs::remove_dir_all(&dir);
}
