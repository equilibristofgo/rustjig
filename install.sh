#!/usr/bin/env bash
set -euo pipefail

# rustjig installer (SDKMAN-style)
# Usage:
#   ./install.sh [workspace_path]
#   ./install.sh --workspace /path/to/repo [--version latest|vX.Y.Z] [--install-dir ~/.local/bin] [--init-roo] [--local] [--update] [--uninstall]

REPO="${RUSTJIG_REPO:-equilibristofgo/rustjig}"
VERSION="latest"
INSTALL_DIR="${RUSTJIG_INSTALL_DIR:-$HOME/.local/bin}"
WORKSPACE=""
INIT_ROO=0
FORCE_LOCAL=0
UPDATE=0
UNINSTALL=0
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

while [[ $# -gt 0 ]]; do
  case "$1" in
    --workspace|-w) WORKSPACE="$2"; shift 2 ;;
    --version|-v)   VERSION="$2"; shift 2 ;;
    --install-dir)  INSTALL_DIR="$2"; shift 2 ;;
    --init-roo)     INIT_ROO=1; shift ;;
    --local)        FORCE_LOCAL=1; shift ;;
    --update|-u)    UPDATE=1; shift ;;
    --uninstall)    UNINSTALL=1; shift ;;
    --help|-h)
      echo "Usage: install.sh [--workspace <path>] [--version latest|vX.Y.Z] [--install-dir <dir>] [--init-roo] [--local] [--update] [--uninstall]"
      exit 0
      ;;
    *)
      if [[ -z "$WORKSPACE" ]]; then
        WORKSPACE="$1"; shift
      else
        echo "Unknown argument: $1" >&2; exit 2
      fi
      ;;
  esac
done

WORKSPACE="${WORKSPACE:-$PWD}"

ok()   { printf "  \033[32m✓\033[0m %s\n" "$1"; }
warn() { printf "  \033[33m!\033[0m %s\n" "$1"; }
fail() { printf "  \033[31m✗\033[0m %s\n" "$1"; }

if [[ "$UNINSTALL" -eq 1 ]]; then
  BIN_PATH="${INSTALL_DIR}/rustjig"
  CONTINUE_MCP="${WORKSPACE}/.continue/mcpServers/rustjig.yaml"
  echo ""
  echo "╔══════════════════════════════════════════════╗"
  echo "║            rustjig uninstaller               ║"
  echo "╚══════════════════════════════════════════════╝"
  echo ""

  if [[ -f "$BIN_PATH" ]]; then
    rm -f "$BIN_PATH"
    ok "Removed binary: ${BIN_PATH}"
  else
    warn "Binary not found: ${BIN_PATH}"
  fi

  if [[ -f "$CONTINUE_MCP" ]]; then
    rm -f "$CONTINUE_MCP"
    ok "Removed Continue MCP config: ${CONTINUE_MCP}"
  else
    warn "Continue MCP config not found: ${CONTINUE_MCP}"
  fi

  echo ""
  echo "Uninstall complete."
  echo ""
  exit 0
fi

if [[ "$UPDATE" -eq 1 ]]; then
  echo ""
  echo "╔══════════════════════════════════════════════╗"
  echo "║              rustjig updater                 ║"
  echo "╚══════════════════════════════════════════════╝"
  echo ""
  OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
  ARCH="$(uname -m)"
  case "$ARCH" in
    x86_64|amd64) ARCH="amd64" ;;
    aarch64|arm64) ARCH="arm64" ;;
  esac
  mkdir -p "$INSTALL_DIR"
  BIN_PATH="${INSTALL_DIR}/rustjig"
  if [[ "$FORCE_LOCAL" -eq 0 ]] && command -v curl >/dev/null 2>&1; then
    if [[ "$VERSION" == "latest" ]]; then
      URL="https://github.com/${REPO}/releases/latest/download/rustjig_${OS}_${ARCH}.tar.gz"
    else
      URL="https://github.com/${REPO}/releases/download/${VERSION}/rustjig_${OS}_${ARCH}.tar.gz"
    fi
    TMP_TAR="$(mktemp)"
    if curl -fsSL "$URL" -o "$TMP_TAR" 2>/dev/null; then
      tar -xzf "$TMP_TAR" -C "$INSTALL_DIR" rustjig
      chmod +x "$BIN_PATH"
      rm -f "$TMP_TAR"
      ok "Updated rustjig from ${URL}"
      exit 0
    else
      rm -f "$TMP_TAR"
      warn "No downloadable release found at ${URL}; trying local rebuild..."
    fi
  fi
  if [[ -f "${SCRIPT_DIR}/Cargo.toml" ]] && command -v cargo >/dev/null 2>&1; then
    (cd "$SCRIPT_DIR" && cargo build --release)
    cp "${SCRIPT_DIR}/target/release/rustjig" "$BIN_PATH"
    chmod +x "$BIN_PATH"
    ok "Rebuilt and updated rustjig from local checkout"
    exit 0
  fi
  fail "Could not update rustjig."
  exit 1
fi

echo ""
echo "╔══════════════════════════════════════════════╗"
echo "║      rustjig installer (SDKMAN-style)        ║"
echo "╚══════════════════════════════════════════════╝"
echo ""

echo "1) Checking prerequisites..."
OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
ARCH="$(uname -m)"
case "$ARCH" in
  x86_64|amd64) ARCH="amd64" ;;
  aarch64|arm64) ARCH="arm64" ;;
esac
ok "Platform: ${OS}/${ARCH}"

for tool in git curl; do
  if command -v "$tool" >/dev/null 2>&1; then
    ok "$tool found"
  else
    warn "$tool not found (recommended)"
  fi
done

HAS_CARGO=0
if command -v cargo >/dev/null 2>&1 && command -v rustc >/dev/null 2>&1; then
  ok "rustc $(rustc --version | awk '{print $2}')"
  ok "cargo $(cargo --version | awk '{print $2}')"
  HAS_CARGO=1
else
  fail "Rust toolchain (rustc/cargo) not found. Install via: curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
fi

if [[ "$HAS_CARGO" -eq 1 ]]; then
  command -v rustfmt >/dev/null 2>&1 && ok "rustfmt found" || warn "rustfmt missing (rustup component add rustfmt)"
  cargo clippy --version >/dev/null 2>&1 && ok "clippy found" || warn "clippy missing (rustup component add clippy)"
fi
command -v rust-analyzer >/dev/null 2>&1 && ok "rust-analyzer found" || warn "rust-analyzer missing (optional LSP)"

echo ""
echo "2) Installing rustjig binary into ${INSTALL_DIR}..."
mkdir -p "$INSTALL_DIR"
BIN_PATH="${INSTALL_DIR}/rustjig"

INSTALLED=0
if [[ "$FORCE_LOCAL" -eq 0 ]] && command -v curl >/dev/null 2>&1; then
  if [[ "$VERSION" == "latest" ]]; then
    URL="https://github.com/${REPO}/releases/latest/download/rustjig_${OS}_${ARCH}.tar.gz"
  else
    URL="https://github.com/${REPO}/releases/download/${VERSION}/rustjig_${OS}_${ARCH}.tar.gz"
  fi
  TMP_TAR="$(mktemp)"
  if curl -fsSL "$URL" -o "$TMP_TAR" 2>/dev/null; then
    tar -xzf "$TMP_TAR" -C "$INSTALL_DIR" rustjig
    chmod +x "$BIN_PATH"
    rm -f "$TMP_TAR"
    ok "Downloaded release binary from ${URL}"
    INSTALLED=1
  else
    rm -f "$TMP_TAR"
    warn "No downloadable release found at ${URL}; trying local build..."
  fi
fi

if [[ "$INSTALLED" -eq 0 ]]; then
  if [[ -f "${SCRIPT_DIR}/target/release/rustjig" ]]; then
    cp "${SCRIPT_DIR}/target/release/rustjig" "$BIN_PATH"
    chmod +x "$BIN_PATH"
    ok "Installed prebuilt local binary from ${SCRIPT_DIR}/target/release/rustjig"
    INSTALLED=1
  elif [[ "$HAS_CARGO" -eq 1 && -f "${SCRIPT_DIR}/Cargo.toml" ]]; then
    (cd "$SCRIPT_DIR" && cargo build --release)
    cp "${SCRIPT_DIR}/target/release/rustjig" "$BIN_PATH"
    chmod +x "$BIN_PATH"
    ok "Built and installed from local checkout"
    INSTALLED=1
  else
    fail "Could not install rustjig binary."
    exit 1
  fi
fi

echo ""
echo "3) Running rustjig CLI self-check..."
"$BIN_PATH" --explain | head -n 4
"$BIN_PATH" --debug-check | sed 's/^/  /'

if [[ -f "${WORKSPACE}/Cargo.toml" ]]; then
  echo "  Checking Cargo workspace: ${WORKSPACE}"
  if "$BIN_PATH" --check --workspace "$WORKSPACE" >/dev/null 2>&1; then
    ok "cargo check passed in ${WORKSPACE}"
  else
    warn "cargo check reported issues in ${WORKSPACE} (run: ${BIN_PATH} --check --workspace ${WORKSPACE})"
  fi
fi

echo ""
echo "4) Configuring Continue MCP in workspace: ${WORKSPACE}"
INIT_ARGS=(--init --workspace "$WORKSPACE")
[[ "$INIT_ROO" -eq 1 ]] && INIT_ARGS+=(--init-roo)
"$BIN_PATH" "${INIT_ARGS[@]}"

echo ""
echo "Done! Add ${INSTALL_DIR} to your PATH if needed:"
echo "  export PATH=\"${INSTALL_DIR}:\$PATH\""
echo ""
