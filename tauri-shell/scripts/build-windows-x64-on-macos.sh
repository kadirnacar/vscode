#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
LLVM_BIN="$(brew --prefix llvm 2>/dev/null)/bin"
TARGET="x86_64-pc-windows-msvc"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ "$(uname -s)" == "Darwin" ]] || fail "This entry point is for macOS."
command -v brew >/dev/null 2>&1 || fail "Homebrew is required."
brew list llvm >/dev/null 2>&1 || fail "LLVM is required. Install with: brew install llvm."
command -v makensis >/dev/null 2>&1 || fail "NSIS is required. Install with: brew install nsis."
[[ -x "$LLVM_BIN/llvm-rc" ]] || fail "LLVM resource compiler missing. Install with: brew install llvm."
[[ -x "$LLVM_BIN/lld-link" ]] || fail "LLD linker missing. Install with: brew install llvm."
command -v rustup >/dev/null 2>&1 || fail "rustup is required to add the Windows Rust target."
command -v cargo >/dev/null 2>&1 || fail "Rust/Cargo is required."
cargo tauri --version >/dev/null 2>&1 || fail "Tauri CLI is required. Install with: cargo install tauri-cli."
command -v cargo-xwin >/dev/null 2>&1 || fail "Install cargo-xwin with: cargo install --locked cargo-xwin"

rustup target add "$TARGET"
export XWIN_CACHE_DIR="${XWIN_CACHE_DIR:-$HOME/Library/Caches/code-tauri-xwin}"
mkdir -p "$XWIN_CACHE_DIR"
export PATH="$LLVM_BIN:$PATH"

printf '== Build Windows x64 REH web runtime on macOS ==\n'
VSCODE_TAURI_WINDOWS_CROSS=1 \
  "$SCRIPT_DIR/build-server-windows-x64.sh"

printf '\n== Stage Windows x64 REH package ==\n'
VSCODE_TAURI_TARGET=win32-x64 "$SCRIPT_DIR/copy-server-bundle.sh"

printf '\n== Cross-build Windows MSVC app and per-user NSIS installer ==\n'
cd "$REPO_ROOT/tauri-shell/src-tauri"
cargo tauri build \
  --runner cargo-xwin \
  --target "$TARGET" \
  --config tauri.windows.conf.json

printf '\n[PASS] Windows x64 cross-build finished.\n'
printf 'Artifacts: %s/target/%s/release/bundle/nsis\n' "$PWD" "$TARGET"
