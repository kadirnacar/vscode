#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
CROSS_TOOLS="$SCRIPT_DIR/windows-cross-tools"
TARGET="x86_64-pc-windows-msvc"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ "$(uname -s)" == "Darwin" ]] || fail "This entry point is for macOS."
command -v brew >/dev/null 2>&1 || fail "Homebrew is required."
brew list llvm >/dev/null 2>&1 || fail "LLVM is required. Install with: brew install llvm."
LLVM_BIN="$(brew --prefix llvm)/bin"
for tool in wine wineboot osslsigncode makensis; do
  command -v "$tool" >/dev/null 2>&1 || fail "Missing '$tool'. Install Rosetta 2, then install Wine with 'brew install --cask wine-stable'; install the other tools with Homebrew."
done
command -v rustup >/dev/null 2>&1 || fail "rustup is required to add the Windows Rust target."
[[ -x "$LLVM_BIN/llvm-rc" ]] || fail "LLVM resource compiler missing. Install with: brew install llvm"
[[ -x "$LLVM_BIN/lld-link" ]] || fail "LLD linker missing. Install with: brew install llvm"
command -v cargo >/dev/null 2>&1 || fail "Rust/Cargo is required."
cargo tauri --version >/dev/null 2>&1 || fail "Tauri CLI is required. Install with: cargo install tauri-cli."
command -v cargo-xwin >/dev/null 2>&1 || fail "Install cargo-xwin with: cargo install --locked cargo-xwin"
[[ -x "$CROSS_TOOLS/signtool.exe" ]] || fail "Windows PE signing compatibility shim is missing."

rustup target add "$TARGET"
mkdir -p "$HOME/.cache/code-tauri-wine"
export WINEPREFIX="$HOME/.cache/code-tauri-wine"
export WINEDEBUG=-all
export PATH="$CROSS_TOOLS:$LLVM_BIN:$PATH"

printf '== Initialize Wine prefix ==\n'
wineboot -u

printf '\n== Build Windows x64 REH web runtime on macOS ==\n'
VSCODE_TAURI_WINDOWS_CROSS=1 \
  "$SCRIPT_DIR/build-server-windows-x64.sh"

printf '\n== Stage Windows x64 REH package ==\n'
VSCODE_TAURI_TARGET=win32-x64 "$SCRIPT_DIR/copy-server-bundle.sh"

printf '\n== Cross-build Windows MSVC app and per-user NSIS installer ==\n'
cd "$REPO_ROOT/tauri-shell/src-tauri"
PATH="$LLVM_BIN:$PATH" \
  cargo tauri build \
    --runner cargo-xwin \
    --target "$TARGET" \
    --config tauri.windows.conf.json

printf '\n[PASS] Windows x64 cross-build finished.\n'
printf 'Artifacts: %s/target/%s/release/bundle/nsis\n' "$PWD" "$TARGET"
