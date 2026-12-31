#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
TARGET=""
if (( $# > 0 )); then TARGET="$1"; fi
if [[ -z "$TARGET" ]]; then TARGET="$(printenv VSCODE_TAURI_TARGET || true)"; fi
if [[ -z "$TARGET" ]]; then TARGET="darwin-arm64"; fi
cd "$REPO_ROOT"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 1; }

case "$TARGET" in
  darwin-arm64|linux-x64|win32-x64) ;;
  *) fail "Unsupported target '$TARGET'. Supported: darwin-arm64, linux-x64, win32-x64." ;;
esac

HOST="$(uname -s)"
WINDOWS_CROSS_ON_MAC=0
if [[ "$TARGET" == win32-* ]]; then
  case "$HOST" in
    MINGW*|MSYS*|CYGWIN*) ;;
    Darwin)
      [[ "${VSCODE_TAURI_WINDOWS_CROSS:-0}" == "1" ]] || fail "Use build-windows-x64-on-macos.sh for the supported macOS Windows cross-build path."
      WINDOWS_CROSS_ON_MAC=1
      printf '[INFO] macOS cross-build skips upstream Windows PE version-resource rewriting; original PE resources/signatures are retained.\n'
      ;;
    *) fail "Windows REH cross-build is supported here only on macOS (with the dedicated cross-build wrapper) or native Windows." ;;
  esac
fi
if [[ "$TARGET" == linux-* && "$HOST" != Linux ]]; then
  fail "Build the Linux REH package inside the Linux/amd64 container using build-linux-x64-on-macos.sh."
fi

[[ -f .nvmrc && -f package.json && -f product.json ]] || fail 'Run this script from the VS Code fork checkout.'
EXPECTED_NODE="$(tr -d '[:space:]' < .nvmrc)"
ACTUAL_NODE="$(node -p 'process.versions.node' 2>/dev/null || true)"
if [[ -z "$ACTUAL_NODE" ]]; then ACTUAL_NODE="missing"; fi
[[ "$ACTUAL_NODE" == "$EXPECTED_NODE" ]] || fail "Node mismatch: expected $EXPECTED_NODE; active Node is $ACTUAL_NODE. Run nvm install && nvm use."

PINNED_PM="$(node -p "require('./package.json').packageManager || ''")"
[[ "$PINNED_PM" == pnpm@* ]] || fail "package.json#packageManager is not pinned to pnpm: $PINNED_PM"
EXPECTED_PNPM="${PINNED_PM#pnpm@}"

printf '\\n== Synchronize locked workspace dependencies with pnpm %s ==\\n' "$EXPECTED_PNPM"
# Explicit Corepack version avoids inheriting a globally selected pnpm release
# that conflicts with the repository's packageManager pin.
corepack "pnpm@$EXPECTED_PNPM" install --frozen-lockfile

GULP_CLI="$REPO_ROOT/node_modules/gulp/bin/gulp.js"
[[ -s "$GULP_CLI" ]] || fail 'Root dependencies are missing after the frozen-lockfile install.'
[[ -d remote/node_modules ]] || fail 'remote/node_modules is missing after the frozen-lockfile install.'

EXPECTED_COPILOT_RUNTIME="$(node -p "require('./package.json').copilotRuntimeVersion || ''")"
COPILOT_SDK_PACKAGE="$REPO_ROOT/node_modules/@microsoft/copilot-sdk/package.json"
[[ -s "$COPILOT_SDK_PACKAGE" ]] || fail "Installed @microsoft/copilot-sdk package is missing: $COPILOT_SDK_PACKAGE"
INSTALLED_COPILOT_SDK_VERSION="$(node -p "require('./node_modules/@microsoft/copilot-sdk/package.json').version || ''")"
INSTALLED_COPILOT_RUNTIME="$(node -p "require('./node_modules/@microsoft/copilot-sdk/package.json').copilotCliVersion || ''")"
[[ -n "$EXPECTED_COPILOT_RUNTIME" ]] || fail 'package.json#copilotRuntimeVersion is missing.'
[[ "$INSTALLED_COPILOT_RUNTIME" == "$EXPECTED_COPILOT_RUNTIME" ]] || fail "Installed @microsoft/copilot-sdk@$INSTALLED_COPILOT_SDK_VERSION bundles Copilot runtime $INSTALLED_COPILOT_RUNTIME, but package.json pins $EXPECTED_COPILOT_RUNTIME. Check the frozen pnpm lockfile and installed workspace dependencies."

SERVER_APP="$(node -p "require('./product.json').serverApplicationName || ''")"
[[ -n "$SERVER_APP" ]] || fail 'product.json does not define serverApplicationName.'
SERVER_LAUNCHER="$SERVER_APP"
if [[ "$TARGET" == win32-* && "$SERVER_LAUNCHER" != *.cmd ]]; then SERVER_LAUNCHER="$SERVER_LAUNCHER.cmd"; fi

printf '== Build browser extension bundles for %s ==\n' "$TARGET"
printf 'Node: %s\npnpm pin: %s (Gulp CLI runs directly through Node)\n' "$ACTUAL_NODE" "$PINNED_PM"

printf '\n== Apply Tauri Workbench integrations ==\n'
python3 "$SCRIPT_DIR/apply-workbench-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-menubar-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-csp-integration.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-distro-auth-activation.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-server-distro-marketplace-auth-refresh.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-workbench-navigation.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-workbench-startup-diagnostics.py" "$REPO_ROOT"
python3 "$SCRIPT_DIR/apply-tauri-keychain-secret-storage.py" "$REPO_ROOT"
printf '[PASS] Tauri Workbench integrations and native credential bridge are applied. Review git diff before committing source changes.\n'

printf '\n== Compile browser extensions ==\n'
node --experimental-strip-types --max-old-space-size=8192 "$GULP_CLI" compile-web

TS_SOURCE="$REPO_ROOT/extensions/typescript-language-features/dist/browser"
[[ -s "$TS_SOURCE/extension.js" ]] || fail "TypeScript browser extension bundle missing: $TS_SOURCE/extension.js"
[[ -s "$TS_SOURCE/typescript/tsserver.web.js" ]] || fail "TypeScript web tsserver worker missing: $TS_SOURCE/typescript/tsserver.web.js"

printf '\n== Package REH Web runtime for %s ==\n' "$TARGET"
if [[ "$WINDOWS_CROSS_ON_MAC" == "1" ]]; then
  python3 "$SCRIPT_DIR/apply-tauri-win32-cross-build.py" "$REPO_ROOT"
  VSCODE_TAURI_SKIP_WIN32_RESOURCE_PATCH=1 node --experimental-strip-types --max-old-space-size=8192 "$GULP_CLI" "vscode-reh-web-$TARGET-min"
else
  node --experimental-strip-types --max-old-space-size=8192 "$GULP_CLI" "vscode-reh-web-$TARGET-min"
fi

SERVER_DIR="$(printenv VSCODE_TAURI_SERVER_DIR || true)"
if [[ -z "$SERVER_DIR" ]]; then SERVER_DIR="$BUILD_ROOT/vscode-reh-web-$TARGET"; fi
[[ -d "$SERVER_DIR" ]] || fail "REH web package directory not found: $SERVER_DIR"
[[ -f "$SERVER_DIR/product.json" ]] || fail "REH package product.json is missing: $SERVER_DIR/product.json"
[[ -f "$SERVER_DIR/bin/$SERVER_LAUNCHER" ]] || fail "Server launcher missing: $SERVER_DIR/bin/$SERVER_LAUNCHER"
[[ -f "$SERVER_DIR/out/server-main.js" ]] || fail "REH entrypoint missing: $SERVER_DIR/out/server-main.js"

python3 "$SCRIPT_DIR/configure-open-vsx-gallery.py" "$SERVER_DIR"

if [[ "$TARGET" == win32-* ]]; then
  [[ -f "$SERVER_DIR/node.exe" ]] || fail "Windows Node runtime missing: $SERVER_DIR/node.exe"
  if [[ "$WINDOWS_CROSS_ON_MAC" == "1" ]]; then
    python3 "$SCRIPT_DIR/verify-windows-pe-x64.py" "$SERVER_DIR/node.exe"
  else
    "$SERVER_DIR/node.exe" --version >/dev/null
  fi
else
  [[ -x "$SERVER_DIR/node" ]] || fail "Node runtime missing or not executable: $SERVER_DIR/node"
  [[ -x "$SERVER_DIR/bin/$SERVER_LAUNCHER" ]] || fail "Server launcher is not executable: $SERVER_DIR/bin/$SERVER_LAUNCHER"
  "$SERVER_DIR/bin/$SERVER_LAUNCHER" --help >/dev/null
fi

"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$SERVER_DIR"
printf '\n[PASS] %s REH Web package produced: %s\n' "$TARGET" "$SERVER_DIR"
printf 'Next: VSCODE_TAURI_TARGET=%s ./tauri-shell/scripts/copy-server-bundle.sh\n' "$TARGET"
