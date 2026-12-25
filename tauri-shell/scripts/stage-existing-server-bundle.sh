#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ -f "$REPO_ROOT/product.json" ]] || fail "Not a VS Code checkout: $REPO_ROOT"
SERVER_APP="$(cd "$REPO_ROOT" && node -p "require('./product.json').serverApplicationName || 'code-server-oss'")"

if [[ -n "${VSCODE_TAURI_SERVER_DIR:-}" ]]; then
  SERVER_DIR="$VSCODE_TAURI_SERVER_DIR"
else
  SERVER_DIR=""
  for candidate in \
    "$BUILD_ROOT/vscode-reh-web-darwin-arm64" \
    "$BUILD_ROOT/vscode-server-darwin-arm64-web" \
    "$REPO_ROOT/vscode-reh-web-darwin-arm64" \
    "$REPO_ROOT/vscode-server-darwin-arm64-web"; do
    if [[ -x "$candidate/bin/$SERVER_APP" ]]; then
      SERVER_DIR="$candidate"
      break
    fi
  done
fi

[[ -n "$SERVER_DIR" && -x "$SERVER_DIR/bin/$SERVER_APP" ]] || fail \
  "Existing server package or launcher not found. Run inspect-server-output.sh; expected bin/$SERVER_APP."

printf '== Reuse existing server build (no Gulp rebuild) ==\n'
printf 'Server package: %s\nLauncher:       %s\n' "$SERVER_DIR" "$SERVER_DIR/bin/$SERVER_APP"

"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$SERVER_DIR"
"$SERVER_DIR/bin/$SERVER_APP" --help >/dev/null
printf '[PASS] Existing server launcher smoke check\n'

VSCODE_TAURI_SERVER_DIR="$SERVER_DIR" "$SCRIPT_DIR/copy-server-bundle.sh"
printf '\n[PASS] Existing server package verified and staged for Tauri.\n'
