//! `.rustjig/rules.json` prescriptive walls and `.rustjig/baseline.json`
//! shrinking baseline support.

use crate::analyzer::Finding;
use crate::json::{self, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

pub fn load_baseline(workspace: &Path) -> BTreeSet<String> {
    let path = workspace.join(".rustjig").join("baseline.json");
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeSet::new();
    };
    let Ok(val) = json::parse(&text) else {
        return BTreeSet::new();
    };
    let mut set = BTreeSet::new();
    if let Some(arr) = val.get("fingerprints").and_then(|v| v.as_array()) {
        for item in arr {
            if let Some(s) = item.as_str() {
                set.insert(s.to_string());
            }
        }
    }
    set
}

pub fn save_baseline(workspace: &Path, findings: &[Finding]) -> Result<usize, String> {
    let dir = workspace.join(".rustjig");
    fs::create_dir_all(&dir).map_err(|e| format!("failed to create .rustjig: {e}"))?;
    let mut fps: Vec<String> = findings.iter().map(|f| f.fingerprint()).collect();
    fps.sort();
    fps.dedup();
    let count = fps.len();
    let payload = json::obj([
        ("version", Value::Number(1.0)),
        (
            "fingerprints",
            Value::Array(fps.into_iter().map(Value::String).collect()),
        ),
    ]);
    let path = dir.join("baseline.json");
    fs::write(&path, payload.to_json_pretty() + "\n")
        .map_err(|e| format!("failed to write baseline.json: {e}"))?;
    Ok(count)
}

pub fn filter_against_baseline<'a>(
    findings: &'a [Finding],
    baseline: &BTreeSet<String>,
) -> (Vec<&'a Finding>, usize) {
    let mut new_findings = Vec::new();
    let mut baselined = 0usize;
    for f in findings {
        if baseline.contains(&f.fingerprint()) {
            baselined += 1;
        } else {
            new_findings.push(f);
        }
    }
    (new_findings, baselined)
}

pub fn default_rules_json() -> String {
    let payload = json::obj([
        ("version", Value::Number(1.0)),
        (
            "rules",
            Value::Array(vec![
                json::obj([
                    ("id", Value::String("noUnwrapInProd".into())),
                    ("severity", Value::String("warning".into())),
                    ("enabled", Value::Bool(true)),
                ]),
                json::obj([
                    ("id", Value::String("noExpectInProd".into())),
                    ("severity", Value::String("info".into())),
                    ("enabled", Value::Bool(true)),
                ]),
                json::obj([
                    ("id", Value::String("noPanicInProd".into())),
                    ("severity", Value::String("warning".into())),
                    ("enabled", Value::Bool(true)),
                ]),
                json::obj([
                    ("id", Value::String("noTodoInProd".into())),
                    ("severity", Value::String("warning".into())),
                    ("enabled", Value::Bool(true)),
                ]),
                json::obj([
                    ("id", Value::String("reviewUnsafeBlock".into())),
                    ("severity", Value::String("warning".into())),
                    ("enabled", Value::Bool(true)),
                ]),
                json::obj([
                    ("id", Value::String("noHardcodedSecret".into())),
                    ("severity", Value::String("error".into())),
                    ("enabled", Value::Bool(true)),
                ]),
            ]),
        ),
    ]);
    payload.to_json_pretty() + "\n"
}
