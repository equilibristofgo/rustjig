# `rustjig` — Deterministic Agent Harness & MCP Server for Rust

Sibling MVP of [`gojig`](../gojig) and [`tsjig`](../tsjig), built in pure Rust (`std` only, zero external dependencies) so it compiles fast and offline.

## Features (MVP)

- **Zero-dependency MCP stdio server (`--mcp`)** exposing 10 deterministic tools:
  - `rust_audit` — static rule audit (`noUnwrapInProd`, `noExpectInProd`, `noPanicInProd`, `noTodoInProd`, `reviewUnsafeBlock`, `noHardcodedSecret`) filtered against `.rustjig/baseline.json`
  - `rust_check` — `cargo check --all-targets`
  - `rust_clippy` — `cargo clippy --all-targets -- -D warnings`
  - `rust_fmt_check` — `cargo fmt --check`
  - `rust_test` — `cargo test`
  - `rust_symbols` — Rust symbol index (`fn`, `struct`, `enum`, `trait`, `mod`, `impl`, `#[test]`)
  - `rust_baseline_snapshot` — freeze current findings into `.rustjig/baseline.json`
  - `rust_prepare_pr` — full PR gate (`fmt` + `check` + `clippy` + `test` + `audit`)
  - `rust_explain` — list available tools and rules
  - `rust_init_workspace` — generate `.rustjig/rules.json` and `.continue/mcpServers/rustjig.yaml` (and optional `.roo/mcp.json` with `--init-roo`)

## Quickstart

```bash
cargo build --release
cargo test

./target/release/rustjig --explain
./target/release/rustjig --audit --workspace sandboxes/01_task_service
./target/release/rustjig --symbols --workspace sandboxes/01_task_service
./target/release/rustjig --prepare-pr --workspace sandboxes/01_task_service
./target/release/rustjig --init --workspace /path/to/your-rust-repo
./target/release/rustjig --mcp --phase learning --workspace /path/to/your-rust-repo
```

## Continue Timeouts & Tool Policies (Auto-Approve)

The generated `.continue/mcpServers/*.yaml` configs set `connectionTimeout: 300000` (300 s) so slow local LLMs or long `cargo` runs do not time out prematurely.

To auto-approve MCP tools without clicking *Continue* on every call, configure `~/.continue/permissions.yaml`:

```yaml
allow:
  - mcp__gojig__*
  - mcp__rustjig__*
  - mcp__tsjig__*
ask:
  - Bash
exclude: []
```

Changes to `~/.continue/permissions.yaml` take effect on the next Continue session. You can also toggle policies from the Continue **tools icon** in the chat bar.
