//! Workspace initializer: generates `.continue/mcpServers/rustjig.yaml`,
//! optional `.roo/mcp.json`, and default `.rustjig/rules.json`.

use crate::json::{self, Value};
use crate::rules;
use std::fs;
use std::path::Path;

pub fn init_workspace(workspace: &Path, init_roo: bool) -> Result<Vec<String>, String> {
    let abs_ws = fs::canonicalize(workspace).unwrap_or_else(|_| workspace.to_path_buf());
    let exe = std::env::current_exe()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| "rustjig".to_string());
    let mut created = Vec::new();

    // .rustjig/rules.json
    let rules_dir = abs_ws.join(".rustjig");
    fs::create_dir_all(&rules_dir).map_err(|e| format!("create .rustjig failed: {e}"))?;
    let rules_path = rules_dir.join("rules.json");
    if !rules_path.exists() {
        fs::write(&rules_path, rules::default_rules_json())
            .map_err(|e| format!("write rules.json failed: {e}"))?;
        created.push(rules_path.display().to_string());
    }

    // .continue/mcpServers/rustjig.yaml
    let continue_dir = abs_ws.join(".continue").join("mcpServers");
    fs::create_dir_all(&continue_dir).map_err(|e| format!("create .continue failed: {e}"))?;
    let yaml_path = continue_dir.join("rustjig.yaml");
    let yaml = format!(
        "name: rustjig\nversion: 0.1.0\nschema: v1\nmcpServers:\n  - name: rustjig\n    command: {exe}\n    connectionTimeout: 300000\n    args:\n      - \"--mcp\"\n      - \"--workspace\"\n      - \"{}\"\n      - \"--phase\"\n      - \"build\"\n",
        abs_ws.display()
    );
    fs::write(&yaml_path, yaml).map_err(|e| format!("write rustjig.yaml failed: {e}"))?;
    created.push(yaml_path.display().to_string());

    // Optional .roo/mcp.json
    if init_roo {
        let roo_dir = abs_ws.join(".roo");
        fs::create_dir_all(&roo_dir).map_err(|e| format!("create .roo failed: {e}"))?;
        let roo_path = roo_dir.join("mcp.json");
        let payload = json::obj([(
            "mcpServers",
            json::obj([(
                "rustjig",
                json::obj([
                    ("command", Value::String(exe)),
                    (
                        "args",
                        Value::Array(vec![
                            Value::String("--mcp".into()),
                            Value::String("--workspace".into()),
                            Value::String(abs_ws.display().to_string()),
                        ]),
                    ),
                ]),
            )]),
        )]);
        fs::write(&roo_path, payload.to_json_pretty() + "\n")
            .map_err(|e| format!("write .roo/mcp.json failed: {e}"))?;
        created.push(roo_path.display().to_string());
    }

    Ok(created)
}
