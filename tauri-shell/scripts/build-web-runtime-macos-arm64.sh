#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
cd "$REPO_ROOT"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

[[ -f .nvmrc && -f package.json && -f product.json ]] || fail 'Run this script from the VS Code fork checkout.'
EXPECTED_NODE="$(tr -d '[:space:]' < .nvmrc)"
ACTUAL_NODE="$(node -p 'process.versions.node' 2>/dev/null || true)"
[[ "$ACTUAL_NODE" == "$EXPECTED_NODE" ]] || fail "Node mismatch: expected $EXPECTED_NODE from .nvmrc; active Node is ${ACTUAL_NODE:-missing}. Run nvm install && nvm use."

EXPECTED_PM="$(node -p "require('./package.json').packageManager || ''")"
[[ "$EXPECTED_PM" == pnpm@* ]] || fail "package.json#packageManager is not pinned to pnpm: $EXPECTED_PM"
EXPECTED_PNPM="${EXPECTED_PM#pnpm@}"
ACTUAL_PNPM="$(corepack pnpm --version)"
[[ "$ACTUAL_PNPM" == "$EXPECTED_PNPM" ]] || fail "pnpm mismatch: expected $EXPECTED_PNPM; Corepack resolved $ACTUAL_PNPM"

[[ -f node_modules/gulp/bin/gulp.js ]] || fail 'Root dependencies are missing. Complete corepack pnpm install --frozen-lockfile first.'
[[ -d remote/node_modules ]] || fail 'remote/node_modules is missing. Resolve the remote pnpm install failure before building.'

SERVER_APP="$(node -p "require('./product.json').serverApplicationName || ''")"
[[ -n "$SERVER_APP" ]] || fail 'product.json does not define serverApplicationName.'

printf '== Build browser extension bundles ==\n'
printf 'Node: %s\npnpm: %s\n' "$ACTUAL_NODE" "$ACTUAL_PNPM"
printf '\n== Apply Tauri Workbench integrations ==\n'
python3 "$SCRIPT_DIR/apply-workbench-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-menubar-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-csp-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-distro-auth-activation.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-distro-marketplace-auth-refresh.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-single-webview-close-folder.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-multi-instance-new-window.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-close-folder-host-route.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-close-folder-tracing.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-keychain-secret-storage.py" "$REPO_ROOT"
printf '[PASS] Native dialogs, external URL, MenuRegistry, Tauri REH IPC CSP, server-distro authentication, post-auth Marketplace refresh, direct same-WebView Close Folder host route with lifecycle and storage-scope tracing, independent-process New Window, canonical File-menu Close Folder and macOS Keychain secret-storage bridges are applied. Review git diff before committing source changes.\n'

printf 'Running the official compile-web Gulp task. This builds every extensions/**/esbuild.browser.mts target and browser typechecks.\n'
corepack pnpm run compile-web

TS_SOURCE="$REPO_ROOT/extensions/typescript-language-features/dist/browser"
[[ -s "$TS_SOURCE/extension.js" ]] || fail "TypeScript browser extension bundle was not produced: $TS_SOURCE/extension.js"
[[ -s "$TS_SOURCE/typescript/tsserver.web.js" ]] || fail "TypeScript web tsserver worker was not produced: $TS_SOURCE/typescript/tsserver.web.js"
printf '[PASS] TypeScript browser entry: %s\n' "$TS_SOURCE/extension.js"
printf '[PASS] TypeScript web tsserver worker: %s\n' "$TS_SOURCE/typescript/tsserver.web.js"

printf '\n== Package the macOS ARM64 REH web server ==\n'
printf 'The package task runs after compile-web so VSCE can include the browser bundles under dist/browser.\n'
corepack pnpm run gulp vscode-reh-web-darwin-arm64-min

SERVER_DIR="${VSCODE_TAURI_SERVER_DIR:-$BUILD_ROOT/vscode-reh-web-darwin-arm64}"
[[ -d "$SERVER_DIR" ]] || fail "REH web package directory not found: $SERVER_DIR"
[[ -f "$SERVER_DIR/product.json" ]] || fail "REH package product.json is missing: $SERVER_DIR/product.json"

printf '\\n== Configure Open VSX for the Tauri REH package ==\\n'
python3 "$SCRIPT_DIR/configure-open-vsx-gallery.py" "$SERVER_DIR"

[[ -x "$SERVER_DIR/bin/$SERVER_APP" ]] || fail "Server launcher missing or not executable: $SERVER_DIR/bin/$SERVER_APP"

"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$SERVER_DIR"
"$SERVER_DIR/bin/$SERVER_APP" --help >/dev/null
printf '\n[PASS] Server launcher smoke check\n'
printf 'Server package is ready: %s\n' "$SERVER_DIR"
printf '\nNext: ./tauri-shell/scripts/copy-server-bundle.sh\n'
