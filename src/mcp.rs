//! Minimal stdio JSON-RPC 2.0 MCP server exposing all rustjig deterministic tools.

use crate::{
    analyzer, cargo_runner, contracts, conventions, debug, decision, diag_log, docs, explain_html,
    human, init, json, json::Value, lsp, mutants, rules, search, tx,
};
use std::io::{self, BufRead, Write};
use std::path::Path;

pub const TOOLS: &[(&str, &str)] = &[
    ("rust_audit", "Run deterministic static audit (unwrap, expect, panic!, todo!, unsafe, hardcoded secrets) filtered against .rustjig/baseline.json."),
    ("rust_check", "Run `cargo check --all-targets` on the workspace."),
    ("rust_clippy", "Run `cargo clippy --all-targets -- -D warnings` on the workspace."),
    ("rust_fmt_check", "Run `cargo fmt --check` on the workspace."),
    ("rust_test", "Run `cargo test` on the workspace."),
    ("rust_symbols", "Extract Rust symbols (fn, struct, enum, trait, mod, impl, tests) across the workspace."),
    ("rust_baseline_snapshot", "Freeze current static findings into `.rustjig/baseline.json`."),
    ("rust_prepare_pr", "Run the full PR gate: fmt check, check, clippy, test, and static audit."),
    ("rust_explain", "Explain rustjig's available MCP tools and guardrails."),
    ("rust_explain_html", "Generate self-contained interactive `harness.html` in the workspace."),
    ("rust_init_workspace", "Create `.rustjig/rules.json` and `.continue/mcpServers/rustjig.yaml` in the workspace."),
    ("rust_lsp_diagnostics", "Run `rust-analyzer diagnostics` or fall back to `cargo check --message-format=short`."),
    ("rust_mutants", "Check or run `cargo-mutants` mutation testing."),
    ("rust_debug_check", "Detect installed runtime debuggers (`rust-lldb`, `lldb`, `rust-gdb`, `gdb`)."),
    ("rust_search_code", "Search Rust source code with token overlap and trigram scoring."),
    ("rust_doc_render", "Generate living Antora docs (`docs/antora.yml`, `index.adoc`, `nav.adoc`)."),
    ("rust_doc_next_slice", "Return the next undocumented `.rs` file slice for incremental Antora docs."),
    ("rust_doc_commit_slice", "Commit an Antora documentation slice for a `.rs` file and update `nav.adoc`."),
    ("rust_human_prompt", "Generate 0-token `.rustjig_human_prompt.md` with clickable file:// links."),
    ("rust_route_intent", "Route a development goal to the recommended rustjig tool."),
    ("rust_tx_status", "Show `git status --short` for transactional rollback awareness."),
    ("rust_tx_rollback", "Roll back a file using `git checkout -- <file>`."),
    ("rust_tx_apply_patch", "Apply an exact search/replace patch to a file, validate with `cargo check` and `cargo test`, and auto-rollback on failure."),
    ("rust_contracts_audit", "Audit OpenAPI and AsyncAPI contract files in the workspace or `docs/`."),
    ("rust_mine_conventions", "Mine competing Rust patterns across the workspace ('Git proposes, the human decides')."),
    ("rust_set_phase", "Switch active MCP tool phase (`learning`, `design`, `build`, `delivery`, or `all`) to cut schema tokens and emit `notifications/tools/list_changed`."),
    ("rust_guide", "Infer the optimal rustjig phase from a natural-language goal, activate it, and return the playbook and next step."),
];

pub const PROMPTS: &[(&str, &str)] = &[
    ("rustjig_learn", "Activa la fase de aprendizaje para explorar el código Rust, símbolos y convenciones."),
    ("rustjig_design", "Activa la fase de diseño para auditar contratos OpenAPI/AsyncAPI y diseñar tipos y traits puros."),
    ("rustjig_build", "Activa la fase de construcción TDD (1 archivo por turno con validación cargo check/clippy/test)."),
    ("rustjig_harden", "Endurece el código: revisa unwrap/expect/panic/todo/unsafe y valida con audit, clippy y mutants."),
    ("rustjig_deliver", "Activa la fase de entrega: audita contratos, actualiza Antora docs y ejecuta el gate rust_prepare_pr."),
];

pub fn normalize_phase(p: &str) -> &'static str {
    match p.trim().to_ascii_lowercase().as_str() {
        "learning" | "learn" | "stdlib" => "learning",
        "design" | "contracts" | "discover" => "design",
        "build" | "implement" | "verify" | "code" | "test" => "build",
        "delivery" | "deliver" | "docs" | "pr" | "ship" => "delivery",
        _ => "all",
    }
}

pub fn phase_tool_allowlist(phase: &str) -> Option<&'static [&'static str]> {
    match normalize_phase(phase) {
        "learning" => Some(&[
            "rust_guide",
            "rust_set_phase",
            "rust_search_code",
            "rust_symbols",
            "rust_explain",
            "rust_mine_conventions",
        ]),
        "design" => Some(&[
            "rust_guide",
            "rust_set_phase",
            "rust_contracts_audit",
            "rust_symbols",
            "rust_search_code",
            "rust_mine_conventions",
            "rust_route_intent",
        ]),
        "build" => Some(&[
            "rust_guide",
            "rust_set_phase",
            "rust_tx_apply_patch",
            "rust_tx_status",
            "rust_tx_rollback",
            "rust_check",
            "rust_clippy",
            "rust_fmt_check",
            "rust_test",
            "rust_audit",
            "rust_lsp_diagnostics",
            "rust_mutants",
            "rust_debug_check",
        ]),
        "delivery" => Some(&[
            "rust_guide",
            "rust_set_phase",
            "rust_contracts_audit",
            "rust_doc_next_slice",
            "rust_doc_commit_slice",
            "rust_doc_render",
            "rust_prepare_pr",
            "rust_human_prompt",
            "rust_baseline_snapshot",
            "rust_audit",
        ]),
        _ => None,
    }
}

pub fn infer_phase_from_intent(intent: &str) -> &'static str {
    let low = format!(" {} ", intent.trim().to_ascii_lowercase());
    if low.contains(" pr ")
        || low.contains(" pr,")
        || low.contains(" pr.")
        || low.contains("pull request")
        || low.contains("antora")
        || low.contains("document")
        || low.contains("docs")
        || low.contains("release")
        || low.contains("merge")
    {
        "delivery"
    } else if low.contains("openapi")
        || low.contains("asyncapi")
        || low.contains("contrat")
        || low.contains("contract")
        || low.contains("diseñ")
        || low.contains("design")
        || low.contains("discover")
        || low.contains("arquitect")
    {
        "design"
    } else if low.contains("learn")
        || low.contains("aprend")
        || low.contains("explor")
        || low.contains("entender")
        || low.contains("estudi")
        || low.contains("símbol")
        || low.contains("symbol")
    {
        "learning"
    } else if low.contains("all") || low.contains("todas") {
        "all"
    } else {
        "build"
    }
}

pub fn format_phase_activation(phase: &str) -> String {
    let norm = normalize_phase(phase);
    match phase_tool_allowlist(norm) {
        None => format!(
            "STATUS: PHASE_ACTIVE (all — {} tools exposed)\n\
             NOTE: Use rust_set_phase('learning'|'design'|'build'|'delivery') to reduce MCP schema tokens.\n\
             NEXT_STEP: Call rust_guide with your goal in natural language, or invoke any tool directly.",
            TOOLS.len()
        ),
        Some(allow) => format!(
            "STATUS: PHASE_ACTIVE ({norm} — {} tools exposed instead of {})\n\
             ACTIVE_TOOLS: {}\n\
             NOTIFICATION: Sent notifications/tools/list_changed to IDE.\n\
             NEXT_STEP: {}",
            allow.len(),
            TOOLS.len(),
            allow.join(", "),
            if norm == "learning" {
                "Call rust_search_code / rust_symbols / rust_mine_conventions directly as MCP tools (do NOT run rustjig via bash)."
            } else {
                "Work on 1 Rust file per turn and invoke active tools directly as MCP tools (do NOT run rustjig via bash)."
            }
        ),
    }
}

pub fn format_natural_guide(intent: &str, phase: &str) -> String {
    let norm = normalize_phase(phase);
    let (playbook, next_step) = match norm {
        "learning" => (
            "1) Call rust_search_code / rust_symbols to inspect the codebase structure.\n\
             2) Run rust_mine_conventions to see competing Rust patterns in this repo.\n\
             3) Switch to 'design' or 'build' once you understand the target module.",
            "Call rust_symbols or rust_search_code with your topic.",
        ),
        "design" => (
            "1) Read openapi.yaml / asyncapi.yaml and run rust_contracts_audit.\n\
             2) Check existing types and traits with rust_symbols.\n\
             3) Define pure domain types and traits before implementing handlers or I/O.",
            "Call rust_contracts_audit now to verify the workspace contracts.",
        ),
        "delivery" => (
            "1) Audit contracts with rust_contracts_audit.\n\
             2) Refresh living Antora docs via rust_doc_next_slice -> rust_doc_commit_slice.\n\
             3) Run the full gate with rust_prepare_pr (fmt, check, clippy, test, audit).",
            "Call rust_doc_next_slice (or rust_prepare_pr if docs are already up to date).",
        ),
        _ => (
            "1) Edit 1 Rust file per turn (use rust_tx_apply_patch for transactional check+test with auto-rollback).\n\
             2) Validate with rust_check, rust_clippy, rust_test, and rust_audit.\n\
             3) Avoid unwrap/expect/panic!/todo! in production code.",
            "Call rust_check or rust_audit to inspect current compiler and static-audit status.",
        ),
    };
    format!(
        "INTENT: {}\n{}\nPLAYBOOK ({norm}):\n{playbook}\nNEXT_STEP: {next_step}",
        intent.trim(),
        format_phase_activation(norm)
    )
}

pub fn prompt_definitions() -> Value {
    Value::Array(
        PROMPTS
            .iter()
            .map(|(name, desc)| {
                json::obj([
                    ("name", Value::String((*name).into())),
                    ("description", Value::String((*desc).into())),
                ])
            })
            .collect(),
    )
}

pub fn build_prompt_template(name: &str) -> &'static str {
    match name {
        "rustjig_learn" => "Activa la fase de aprendizaje llamando a rust_set_phase con phase='learning' (usa las tools MCP directamente; NO ejecutes rustjig por bash).\n1) Usa rust_search_code y rust_symbols para localizar módulos, structs, traits y funciones relevantes.\n2) Ejecuta rust_mine_conventions para detectar patrones y convenciones del repositorio.\n3) Antes de proponer cambios, resume la estructura encontrada con rutas exactas y un diagrama Mermaid breve cuando ayude.",
        "rustjig_design" => "Activa la fase de diseño llamando a rust_set_phase con phase='design'. Ejecuta rust_contracts_audit, inspecciona los tipos existentes con rust_symbols y diseña tipos y traits de dominio puros antes de tocar adaptadores o I/O.",
        "rustjig_build" => "Activa la fase de construcción llamando a rust_set_phase con phase='build'. Trabaja 1 archivo Rust por turno (usa rust_tx_apply_patch para aplicar cambios con validación y rollback automático) y verifica con rust_check, rust_clippy, rust_test y rust_audit.",
        "rustjig_harden" => "Activa la fase de construcción (rust_set_phase phase='build'). Revisa los hallazgos de rust_audit (unwrap, expect, panic!, todo!, unsafe, secretos), añade tests cubriendo happy path y errores, y valida con rust_clippy y rust_mutants.",
        "rustjig_deliver" => "Activa la fase de entrega llamando a rust_set_phase con phase='delivery'. Ejecuta rust_contracts_audit, actualiza la documentación viva con rust_doc_next_slice / rust_doc_commit_slice y ejecuta el gate completo con rust_prepare_pr.",
        _ => "Llama primero a rust_guide con el objetivo del usuario en lenguaje natural para activar la fase óptima de rustjig y recibir el playbook exacto.",
    }
}

pub fn tool_definitions() -> Value {
    tool_definitions_for_phase("all")
}

pub fn tool_definitions_for_phase(phase: &str) -> Value {
    let allow = phase_tool_allowlist(phase);
    Value::Array(
        TOOLS
            .iter()
            .filter(|(name, _)| allow.is_none_or(|list| list.contains(name)))
            .map(|(name, desc)| {
                let mut props = std::collections::BTreeMap::new();
                if *name == "rust_search_code" {
                    props.insert("query".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_route_intent" || *name == "rust_guide" {
                    props.insert("goal".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_set_phase" {
                    props.insert("phase".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_tx_rollback" {
                    props.insert("file".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_tx_apply_patch" {
                    props.insert("file".into(), json::obj([("type", Value::String("string".into()))]));
                    props.insert("search".into(), json::obj([("type", Value::String("string".into()))]));
                    props.insert("replace".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_doc_commit_slice" {
                    props.insert("file".into(), json::obj([("type", Value::String("string".into()))]));
                    props.insert("body".into(), json::obj([("type", Value::String("string".into()))]));
                } else if *name == "rust_mutants" {
                    props.insert("run".into(), json::obj([("type", Value::String("boolean".into()))]));
                }
                json::obj([
                    ("name", Value::String((*name).into())),
                    ("description", Value::String((*desc).into())),
                    (
                        "inputSchema",
                        json::obj([
                            ("type", Value::String("object".into())),
                            ("properties", Value::Object(props)),
                        ]),
                    ),
                ])
            })
            .collect(),
    )
}

pub fn call_tool(name: &str, workspace: &Path) -> Result<String, String> {
    call_tool_with_args(name, workspace, None)
}

pub fn call_tool_with_args(
    name: &str,
    workspace: &Path,
    args: Option<&Value>,
) -> Result<String, String> {
    let started = std::time::Instant::now();
    let result = dispatch_tool(name, workspace, args);
    diag_log::log_tool_event(name, started.elapsed().as_millis(), result.is_ok());
    result
}

fn dispatch_tool(
    name: &str,
    workspace: &Path,
    args: Option<&Value>,
) -> Result<String, String> {
    match name {
        "rust_audit" => {
            let findings = analyzer::scan_findings(workspace);
            let baseline = rules::load_baseline(workspace);
            let (new_findings, baselined) = rules::filter_against_baseline(&findings, &baseline);
            let mut out = format!(
                "rustjig audit: {} total findings ({} new, {} baselined)\n",
                findings.len(),
                new_findings.len(),
                baselined
            );
            for f in new_findings {
                out.push_str(&format!(
                    "- [{}] {}:{} ({}) {}\n  {}\n",
                    f.severity, f.file, f.line, f.rule, f.message, f.snippet
                ));
            }
            Ok(out)
        }
        "rust_check" => Ok(format_cmd(cargo_runner::cargo_check(workspace))),
        "rust_clippy" => Ok(format_cmd(cargo_runner::cargo_clippy(workspace))),
        "rust_fmt_check" => Ok(format_cmd(cargo_runner::cargo_fmt_check(workspace))),
        "rust_test" => Ok(format_cmd(cargo_runner::cargo_test(workspace))),
        "rust_symbols" => {
            let syms = analyzer::extract_symbols(workspace);
            let mut out = format!("rustjig symbols: {} found\n", syms.len());
            for s in syms {
                let vis = if s.is_pub { "pub " } else { "" };
                let test = if s.is_test { " [test]" } else { "" };
                out.push_str(&format!(
                    "- {}:{} {}{} {}{}\n",
                    s.file, s.line, vis, s.kind, s.name, test
                ));
            }
            Ok(out)
        }
        "rust_baseline_snapshot" => {
            let findings = analyzer::scan_findings(workspace);
            let count = rules::save_baseline(workspace, &findings)?;
            Ok(format!("Saved {count} finding fingerprints to .rustjig/baseline.json"))
        }
        "rust_prepare_pr" => {
            let fmt = cargo_runner::cargo_fmt_check(workspace);
            let chk = cargo_runner::cargo_check(workspace);
            let clip = cargo_runner::cargo_clippy(workspace);
            let tst = cargo_runner::cargo_test(workspace);
            let findings = analyzer::scan_findings(workspace);
            let baseline = rules::load_baseline(workspace);
            let (new_findings, baselined) = rules::filter_against_baseline(&findings, &baseline);
            let errors = new_findings.iter().filter(|f| f.severity == "error").count();
            let all_ok = fmt.ok && chk.ok && clip.ok && tst.ok && errors == 0;
            Ok(format!(
                "rustjig prepare-pr: {}\n- fmt: {}\n- check: {}\n- clippy: {}\n- test: {}\n- audit: {} new ({} error, {} baselined)\n",
                if all_ok { "PASS" } else { "FAIL" },
                if fmt.ok { "PASS" } else { "FAIL" },
                if chk.ok { "PASS" } else { "FAIL" },
                if clip.ok { "PASS" } else { "FAIL" },
                if tst.ok { "PASS" } else { "FAIL" },
                new_findings.len(),
                errors,
                baselined
            ))
        }
        "rust_explain" => Ok(explain_text()),
        "rust_explain_html" => {
            let path = explain_html::write_harness_html(workspace, TOOLS)?;
            Ok(format!("Generated {path}"))
        }
        "rust_init_workspace" => {
            let created = init::init_workspace(workspace, false)?;
            Ok(format!("Initialized workspace:\n{}", created.join("\n")))
        }
        "rust_lsp_diagnostics" => Ok(lsp::diagnostics(workspace)),
        "rust_mutants" => {
            let run = args
                .and_then(|a| a.get("run"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            Ok(mutants::check_or_run(workspace, run))
        }
        "rust_debug_check" => Ok(debug::probe_debuggers()),
        "rust_search_code" => {
            let q = args
                .and_then(|a| a.get("query"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let hits = search::search(workspace, q, 20);
            let mut out = format!("rustjig search '{q}': {} hit(s)\n", hits.len());
            for h in hits {
                out.push_str(&format!(
                    "- {}:{} (score {}) {}\n",
                    h.file, h.line, h.score, h.snippet
                ));
            }
            Ok(out)
        }
        "rust_doc_render" => {
            let files = docs::render_antora_docs(workspace)?;
            Ok(format!("Rendered Antora docs:\n{}", files.join("\n")))
        }
        "rust_doc_next_slice" => match docs::next_slice(workspace) {
            Some((rel, slug, syms)) => Ok(format!(
                "Next slice: {rel} (slug: {slug})\nSymbols:\n{}",
                if syms.is_empty() {
                    "- (none)".into()
                } else {
                    syms.iter()
                        .map(|s| format!("- {s}"))
                        .collect::<Vec<_>>()
                        .join("\n")
                }
            )),
            None => Ok("All .rs files already have Antora slices.".into()),
        },
        "rust_doc_commit_slice" => {
            let file = args
                .and_then(|a| a.get("file"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: file".to_string())?;
            let body = args
                .and_then(|a| a.get("body"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: body".to_string())?;
            let path = docs::commit_slice(workspace, file, body)?;
            Ok(format!("Committed Antora slice: {path}"))
        }
        "rust_human_prompt" => {
            let path = human::write_human_prompt(workspace)?;
            Ok(format!("Generated human workbench prompt: {path}"))
        }
        "rust_route_intent" => {
            let goal = args
                .and_then(|a| a.get("goal"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            Ok(decision::route_intent(goal))
        }
        "rust_tx_status" => {
            let s = tx::git_status(workspace)?;
            Ok(if s.trim().is_empty() {
                "clean working tree".into()
            } else {
                s
            })
        }
        "rust_tx_rollback" => {
            let file = args
                .and_then(|a| a.get("file"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: file".to_string())?;
            tx::git_rollback_file(workspace, file)
        }
        "rust_tx_apply_patch" => {
            let file = args
                .and_then(|a| a.get("file"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: file".to_string())?;
            let search = args
                .and_then(|a| a.get("search"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: search".to_string())?;
            let replace = args
                .and_then(|a| a.get("replace"))
                .and_then(|v| v.as_str())
                .ok_or_else(|| "missing required argument: replace".to_string())?;
            tx::apply_patch_with_tdd_guard(workspace, file, search, replace)
        }
        "rust_contracts_audit" => Ok(contracts::audit_contracts(workspace)),
        "rust_mine_conventions" => Ok(conventions::mine_conventions(workspace)),
        "rust_set_phase" => {
            let phase = args
                .and_then(|a| a.get("phase"))
                .and_then(|v| v.as_str())
                .unwrap_or("all");
            Ok(format_phase_activation(phase))
        }
        "rust_guide" => {
            let goal = args
                .and_then(|a| a.get("goal"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let phase = infer_phase_from_intent(goal);
            Ok(format_natural_guide(goal, phase))
        }
        other => Err(format!("unknown tool: {other}")),
    }
}

pub fn explain_text() -> String {
    let mut lines = vec![
        "rustjig v0.1.0 — Deterministic Agent Harness & MCP Server for Rust".to_string(),
        String::new(),
        format!("MCP Tools ({}):", TOOLS.len()),
    ];
    for (name, desc) in TOOLS {
        lines.push(format!("  - {name:<24} {desc}"));
    }
    lines.push(String::new());
    lines.push("Built-in Rules (6):".into());
    lines.push(
        "  - noUnwrapInProd, noExpectInProd, noPanicInProd, noTodoInProd, reviewUnsafeBlock, noHardcodedSecret"
            .into(),
    );
    lines.join("\n")
}

fn format_cmd(res: cargo_runner::CommandResult) -> String {
    let status = if res.ok { "PASS" } else { "FAIL" };
    let mut out = format!("[{status}] {} (exit {})\n", res.command, res.exit_code);
    if !res.stdout.trim().is_empty() {
        out.push_str(&res.stdout);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    if !res.stderr.trim().is_empty() {
        out.push_str(&res.stderr);
        if !out.ends_with('\n') {
            out.push('\n');
        }
    }
    out
}

pub fn serve_stdio(workspace: &Path) -> io::Result<()> {
    serve_stdio_with_phase(workspace, "all")
}

pub fn serve_stdio_with_phase(workspace: &Path, initial_phase: &str) -> io::Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut active_phase: &'static str = normalize_phase(initial_phase);
    let wire_log_path = std::env::var("MCP_WIRE_LOG").ok().filter(|s| !s.is_empty());
    let log_wire = |dir: &str, payload: &str| {
        if let Some(ref path) = wire_log_path {
            if let Ok(mut f) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
            {
                let _ = writeln!(f, "{dir} {payload}");
            }
        }
    };
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        log_wire("<-", &line);
        let Ok(req) = json::parse(&line) else {
            continue;
        };
        let id = req.get("id").cloned().unwrap_or(Value::Null);
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        if id == Value::Null && method.starts_with("notifications/") {
            continue;
        }
        let mut notify_tools_changed = false;
        let resp = match method {
            "initialize" => json::obj([
                ("jsonrpc", Value::String("2.0".into())),
                ("id", id),
                (
                    "result",
                    json::obj([
                        ("protocolVersion", Value::String("2024-11-05".into())),
                        (
                            "capabilities",
                            json::obj([
                                ("tools", json::obj([("listChanged", Value::Bool(true))])),
                                ("prompts", json::obj([("listChanged", Value::Bool(false))])),
                            ]),
                        ),
                        (
                            "serverInfo",
                            json::obj([
                                ("name", Value::String("rustjig".into())),
                                ("version", Value::String("0.1.0".into())),
                            ]),
                        ),
                    ]),
                ),
            ]),
            "tools/list" => json::obj([
                ("jsonrpc", Value::String("2.0".into())),
                ("id", id),
                ("result", json::obj([("tools", tool_definitions_for_phase(active_phase))])),
            ]),
            "prompts/list" => json::obj([
                ("jsonrpc", Value::String("2.0".into())),
                ("id", id),
                ("result", json::obj([("prompts", prompt_definitions())])),
            ]),
            "prompts/get" => {
                let name = req
                    .get("params")
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("");
                let text = build_prompt_template(name);
                json::obj([
                    ("jsonrpc", Value::String("2.0".into())),
                    ("id", id),
                    (
                        "result",
                        json::obj([
                            ("description", Value::String(format!("rustjig prompt: {name}"))),
                            (
                                "messages",
                                Value::Array(vec![json::obj([
                                    ("role", Value::String("user".into())),
                                    (
                                        "content",
                                        json::obj([
                                            ("type", Value::String("text".into())),
                                            ("text", Value::String(text.into())),
                                        ]),
                                    ),
                                ])]),
                            ),
                        ]),
                    ),
                ])
            }
            "tools/call" => {
                let params = req.get("params");
                let tool_name = params
                    .and_then(|p| p.get("name"))
                    .and_then(|n| n.as_str())
                    .unwrap_or("");
                let tool_args = params.and_then(|p| p.get("arguments"));
                if tool_name == "rust_set_phase" {
                    let phase = tool_args
                        .and_then(|a| a.get("phase"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("all");
                    active_phase = normalize_phase(phase);
                    notify_tools_changed = true;
                } else if tool_name == "rust_guide" {
                    let goal = tool_args
                        .and_then(|a| a.get("goal"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    active_phase = infer_phase_from_intent(goal);
                    notify_tools_changed = true;
                }
                match call_tool_with_args(tool_name, workspace, tool_args) {
                    Ok(text) => json::obj([
                        ("jsonrpc", Value::String("2.0".into())),
                        ("id", id),
                        (
                            "result",
                            json::obj([(
                                "content",
                                Value::Array(vec![json::obj([
                                    ("type", Value::String("text".into())),
                                    ("text", Value::String(text)),
                                ])]),
                            )]),
                        ),
                    ]),
                    Err(msg) => json::obj([
                        ("jsonrpc", Value::String("2.0".into())),
                        ("id", id),
                        (
                            "result",
                            json::obj([
                                ("isError", Value::Bool(true)),
                                (
                                    "content",
                                    Value::Array(vec![json::obj([
                                        ("type", Value::String("text".into())),
                                        ("text", Value::String(msg)),
                                    ])]),
                                ),
                            ]),
                        ),
                    ]),
                }
            }
            _ => json::obj([
                ("jsonrpc", Value::String("2.0".into())),
                ("id", id),
                (
                    "error",
                    json::obj([
                        ("code", Value::Number(-32601.0)),
                        ("message", Value::String(format!("method not found: {method}"))),
                    ]),
                ),
            ]),
        };
        let resp_str = resp.to_json_string();
        log_wire("->", &resp_str);
        writeln!(stdout, "{resp_str}")?;
        if notify_tools_changed {
            let notif = json::obj([
                ("jsonrpc", Value::String("2.0".into())),
                ("method", Value::String("notifications/tools/list_changed".into())),
            ]);
            let notif_str = notif.to_json_string();
            log_wire("->", &notif_str);
            writeln!(stdout, "{notif_str}")?;
        }
        stdout.flush()?;
    }
    Ok(())
}
