//! Contract-first audit for OpenAPI and AsyncAPI specifications.

use std::fs;
use std::path::Path;

pub fn audit_contracts(workspace: &Path) -> String {
    let candidates = [
        "openapi.yaml",
        "openapi.yml",
        "openapi.json",
        "docs/openapi.yaml",
        "docs/openapi.yml",
        "asyncapi.yaml",
        "asyncapi.yml",
        "docs/asyncapi.yaml",
        "docs/asyncapi.yml",
    ];
    let mut found = Vec::new();
    for rel in candidates {
        let p = workspace.join(rel);
        if p.exists() {
            let lines = fs::read_to_string(&p)
                .map(|s| s.lines().count())
                .unwrap_or(0);
            let kind = if rel.contains("asyncapi") {
                "AsyncAPI"
            } else {
                "OpenAPI"
            };
            found.push(format!("- [{kind}] {rel} ({lines} lines)"));
        }
    }

    if found.is_empty() {
        "No OpenAPI/AsyncAPI specs found in workspace or docs/.".into()
    } else {
        format!("Detected API contracts:\n{}", found.join("\n"))
    }
}
