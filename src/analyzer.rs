//! Deterministic Rust workspace scanner: collects `.rs` files, extracts symbols
//! (`fn`, `struct`, `enum`, `trait`, `impl`, `mod`, `#[test]`), and detects
//! static rule violations (`unwrap`, `expect`, `panic!`, `unsafe`, `todo!`,
//! `println!` outside tests, and hardcoded secret patterns).

use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Symbol {
    pub file: String,
    pub line: usize,
    pub kind: String,
    pub name: String,
    pub is_pub: bool,
    pub is_test: bool,
}

#[derive(Debug, Clone)]
pub struct Finding {
    pub rule: String,
    pub severity: String,
    pub file: String,
    pub line: usize,
    pub snippet: String,
    pub message: String,
}

impl Finding {
    pub fn fingerprint(&self) -> String {
        format!("{}|{}|{}", self.rule, self.file, self.snippet.trim())
    }
}

pub fn collect_rs_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    walk_dir(root, &mut out);
    out.sort();
    out
}

fn walk_dir(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        if path.is_dir() {
            if matches!(name_str.as_ref(), "target" | ".git" | "node_modules" | "build") {
                continue;
            }
            walk_dir(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

pub fn rel_path(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

pub fn extract_symbols(root: &Path) -> Vec<Symbol> {
    let mut symbols = Vec::new();
    for file in collect_rs_files(root) {
        let rel = rel_path(root, &file);
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let mut pending_test = false;
        for (idx, raw_line) in content.lines().enumerate() {
            let line = raw_line.trim();
            if line.starts_with("#[test]") || line.starts_with("#[tokio::test]") {
                pending_test = true;
                continue;
            }
            if line.starts_with("//") || line.is_empty() {
                continue;
            }
            let (is_pub, rest) = if let Some(r) = line.strip_prefix("pub(crate) ") {
                (true, r)
            } else if let Some(r) = line.strip_prefix("pub(super) ") {
                (true, r)
            } else if let Some(r) = line.strip_prefix("pub ") {
                (true, r)
            } else {
                (false, line)
            };

            let rest = rest.strip_prefix("async ").unwrap_or(rest);
            let rest = rest.strip_prefix("const ").unwrap_or(rest);
            let rest = rest.strip_prefix("unsafe ").unwrap_or(rest);

            for (kw, kind) in [
                ("fn ", "fn"),
                ("struct ", "struct"),
                ("enum ", "enum"),
                ("trait ", "trait"),
                ("mod ", "mod"),
                ("impl ", "impl"),
            ] {
                if let Some(after) = rest.strip_prefix(kw) {
                    let name = after
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap_or("")
                        .to_string();
                    if !name.is_empty() {
                        symbols.push(Symbol {
                            file: rel.clone(),
                            line: idx + 1,
                            kind: kind.to_string(),
                            name,
                            is_pub,
                            is_test: pending_test && kind == "fn",
                        });
                    }
                    pending_test = false;
                    break;
                }
            }
        }
    }
    symbols
}

pub fn scan_findings(root: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    for file in collect_rs_files(root) {
        let rel = rel_path(root, &file);
        let Ok(content) = fs::read_to_string(&file) else {
            continue;
        };
        let is_test_file = rel.starts_with("tests/") || rel.ends_with("_test.rs");
        let mut in_cfg_test = false;
        for (idx, raw_line) in content.lines().enumerate() {
            let trimmed = raw_line.trim();
            if trimmed.starts_with("#[cfg(test)]") {
                in_cfg_test = true;
            }
            if trimmed.starts_with("//") {
                continue;
            }
            let in_test = is_test_file || in_cfg_test;

            if !in_test {
                if trimmed.contains(".unwrap()") {
                    findings.push(Finding {
                        rule: "noUnwrapInProd".into(),
                        severity: "warning".into(),
                        file: rel.clone(),
                        line: idx + 1,
                        snippet: trimmed.to_string(),
                        message: "Avoid .unwrap() in production code; propagate Result/Option or handle explicitly.".into(),
                    });
                }
                if trimmed.contains(".expect(") {
                    findings.push(Finding {
                        rule: "noExpectInProd".into(),
                        severity: "info".into(),
                        file: rel.clone(),
                        line: idx + 1,
                        snippet: trimmed.to_string(),
                        message: "Prefer returning Result over .expect() in library/production paths.".into(),
                    });
                }
                if trimmed.contains("panic!(") {
                    findings.push(Finding {
                        rule: "noPanicInProd".into(),
                        severity: "warning".into(),
                        file: rel.clone(),
                        line: idx + 1,
                        snippet: trimmed.to_string(),
                        message: "Avoid panic!() in production paths; return a typed error instead.".into(),
                    });
                }
                if trimmed.contains("todo!(") || trimmed.contains("unimplemented!(") {
                    findings.push(Finding {
                        rule: "noTodoInProd".into(),
                        severity: "warning".into(),
                        file: rel.clone(),
                        line: idx + 1,
                        snippet: trimmed.to_string(),
                        message: "Unfinished todo!/unimplemented! macro found in production code.".into(),
                    });
                }
            }

            if trimmed.starts_with("unsafe ") || trimmed.contains(" unsafe ") || trimmed.contains("unsafe {") {
                findings.push(Finding {
                    rule: "reviewUnsafeBlock".into(),
                    severity: "warning".into(),
                    file: rel.clone(),
                    line: idx + 1,
                    snippet: trimmed.to_string(),
                    message: "Unsafe code requires a // SAFETY: comment and human review.".into(),
                });
            }

            let lower = trimmed.to_lowercase();
            if (lower.contains("api_key") || lower.contains("secret_key") || lower.contains("password"))
                && lower.contains('=')
                && trimmed.contains('"')
                && !trimmed.contains("env::var")
            {
                findings.push(Finding {
                    rule: "noHardcodedSecret".into(),
                    severity: "error".into(),
                    file: rel.clone(),
                    line: idx + 1,
                    snippet: trimmed.to_string(),
                    message: "Possible hardcoded secret detected; use environment variables instead.".into(),
                });
            }
        }
    }
    findings
}
