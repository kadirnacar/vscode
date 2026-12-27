#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
TARGET="$(printenv VSCODE_TAURI_TARGET || true)"
fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

if [[ -z "$TARGET" ]]; then
  case "$(uname -s)" in
    Darwin) TARGET="darwin-arm64" ;;
    Linux) TARGET="linux-x64" ;;
    MINGW*|MSYS*|CYGWIN*) TARGET="win32-x64" ;;
    *) fail "Set VSCODE_TAURI_TARGET to the server package target." ;;
  esac
fi

SERVER_APP="$(cd "$REPO_ROOT" && node -p "require('./product.json').serverApplicationName || 'code-server-oss'")"
SERVER_LAUNCHER="$SERVER_APP"
if [[ "$TARGET" == win32-* && "$SERVER_LAUNCHER" != *.cmd ]]; then SERVER_LAUNCHER="$SERVER_LAUNCHER.cmd"; fi
SERVER_DIR="$(printenv VSCODE_TAURI_SERVER_DIR || true)"
if [[ -z "$SERVER_DIR" ]]; then SERVER_DIR="$BUILD_ROOT/vscode-reh-web-$TARGET"; fi
[[ -f "$SERVER_DIR/bin/$SERVER_LAUNCHER" ]] || fail "Server launcher not found: $SERVER_DIR/bin/$SERVER_LAUNCHER"

printf '== Reuse existing %s REH package (no Gulp rebuild) ==\n' "$TARGET"
printf 'Server package: %s\nLauncher:       %s\n' "$SERVER_DIR" "$SERVER_LAUNCHER"

if [[ "$TARGET" == win32-* ]]; then
  "$SERVER_DIR/node.exe" "$SERVER_DIR/out/server-main.js" --help >/dev/null
else
  "$SERVER_DIR/bin/$SERVER_LAUNCHER" --help >/dev/null
fi

VSCODE_TAURI_TARGET="$TARGET" VSCODE_TAURI_SERVER_DIR="$SERVER_DIR" "$SCRIPT_DIR/copy-server-bundle.sh"
printf '\n[PASS] Existing server package staged for Tauri.\n'
