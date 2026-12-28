use rustjig::{init, json, mcp};
use std::env;
use std::path::PathBuf;
use std::process;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut workspace = env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let mut action: Option<String> = None;
    let mut query: Option<String> = None;
    let mut phase: String = env::var("RUSTJIG_PHASE").unwrap_or_else(|_| "all".into());
    let mut init_roo = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--workspace" | "-w" => {
                if let Some(p) = args.get(i + 1) {
                    workspace = PathBuf::from(p);
                    i += 1;
                }
            }
            "--phase" | "-p" => {
                if let Some(p) = args.get(i + 1) {
                    phase = p.clone();
                    i += 1;
                }
            }
            "--search" | "--route" => {
                action = Some(args[i].clone());
                if let Some(q) = args.get(i + 1) {
                    query = Some(q.clone());
                    i += 1;
                }
            }
            "--init-roo" => init_roo = true,
            "--mcp" | "--init" | "--audit" | "--check" | "--clippy" | "--fmt" | "--test"
            | "--symbols" | "--baseline-snapshot" | "--prepare-pr" | "--explain"
            | "--explain-html" | "--lsp" | "--mutants" | "--debug-check" | "--doc-render"
            | "--human" | "--tx-status" => {
                action = Some(args[i].clone());
            }
            "--help" | "-h" => {
                println!("{}", mcp::explain_text());
                return;
            }
            other => {
                eprintln!("Unknown argument: {other}");
                process::exit(2);
            }
        }
        i += 1;
    }

    let act = action.as_deref().unwrap_or("--explain");
    match act {
        "--mcp" => {
            if let Err(e) = mcp::serve_stdio_with_phase(&workspace, &phase) {
                eprintln!("MCP server error: {e}");
                process::exit(1);
            }
        }
        "--init" => match init::init_workspace(&workspace, init_roo) {
            Ok(files) => {
                println!("Initialized rustjig in {}:", workspace.display());
                for f in files {
                    println!("  - {f}");
                }
            }
            Err(e) => {
                eprintln!("init failed: {e}");
                process::exit(1);
            }
        },
        "--audit" => run_tool_cli("rust_audit", &workspace, None),
        "--check" => run_tool_cli("rust_check", &workspace, None),
        "--clippy" => run_tool_cli("rust_clippy", &workspace, None),
        "--fmt" => run_tool_cli("rust_fmt_check", &workspace, None),
        "--test" => run_tool_cli("rust_test", &workspace, None),
        "--symbols" => run_tool_cli("rust_symbols", &workspace, None),
        "--baseline-snapshot" => run_tool_cli("rust_baseline_snapshot", &workspace, None),
        "--prepare-pr" => run_tool_cli("rust_prepare_pr", &workspace, None),
        "--explain" => println!("{}", mcp::explain_text()),
        "--explain-html" => run_tool_cli("rust_explain_html", &workspace, None),
        "--lsp" => run_tool_cli("rust_lsp_diagnostics", &workspace, None),
        "--mutants" => run_tool_cli("rust_mutants", &workspace, None),
        "--debug-check" => run_tool_cli("rust_debug_check", &workspace, None),
        "--doc-render" => run_tool_cli("rust_doc_render", &workspace, None),
        "--human" => run_tool_cli("rust_human_prompt", &workspace, None),
        "--tx-status" => run_tool_cli("rust_tx_status", &workspace, None),
        "--search" => {
            let v = json::obj([("query", json::Value::String(query.unwrap_or_default()))]);
            run_tool_cli("rust_search_code", &workspace, Some(&v));
        }
        "--route" => {
            let v = json::obj([("goal", json::Value::String(query.unwrap_or_default()))]);
            run_tool_cli("rust_route_intent", &workspace, Some(&v));
        }
        _ => unreachable!(),
    }
}

fn run_tool_cli(name: &str, workspace: &std::path::Path, args: Option<&json::Value>) {
    match mcp::call_tool_with_args(name, workspace, args) {
        Ok(out) => {
            println!("{}", out.trim_end());
            if out.contains(": FAIL") || out.starts_with("[FAIL]") {
                process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}
