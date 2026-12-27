#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
DEST_DIR="$REPO_ROOT/tauri-shell/src-tauri/resources/vscode-server-web"

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 2; }

detect_target() {
  case "$(uname -s)" in
    Darwin) printf 'darwin-arm64\n' ;;
    Linux)
      case "$(uname -m)" in
        x86_64|amd64) printf 'linux-x64\n' ;;
        aarch64|arm64) printf 'linux-arm64\n' ;;
        *) fail "Unsupported Linux architecture: $(uname -m)" ;;
      esac
      ;;
    MINGW*|MSYS*|CYGWIN*)
      case "$(uname -m)" in
        x86_64|amd64) printf 'win32-x64\n' ;;
        *) fail "Unsupported Windows architecture: $(uname -m)" ;;
      esac
      ;;
    *) fail "Set VSCODE_TAURI_TARGET explicitly for host $(uname -s)." ;;
  esac
}

TARGET="$(printenv VSCODE_TAURI_TARGET || true)"
if [[ -z "$TARGET" ]]; then TARGET="$(detect_target)"; fi
case "$TARGET" in
  darwin-arm64|linux-x64|linux-arm64|win32-x64) ;;
  *) fail "Unsupported target '$TARGET'." ;;
esac

SERVER_APP="$(cd "$REPO_ROOT" && node -p "require('./product.json').serverApplicationName || 'code-server-oss'")"
SERVER_LAUNCHER="$SERVER_APP"
if [[ "$TARGET" == win32-* && "$SERVER_LAUNCHER" != *.cmd ]]; then SERVER_LAUNCHER="$SERVER_LAUNCHER.cmd"; fi

SOURCE_DIR="$(printenv VSCODE_TAURI_SERVER_DIR || true)"
if [[ -z "$SOURCE_DIR" ]]; then
  for candidate in \
    "$BUILD_ROOT/vscode-reh-web-$TARGET" \
    "$BUILD_ROOT/vscode-server-$TARGET-web" \
    "$REPO_ROOT/vscode-reh-web-$TARGET" \
    "$REPO_ROOT/vscode-server-$TARGET-web"; do
    if [[ -f "$candidate/bin/$SERVER_LAUNCHER" ]]; then SOURCE_DIR="$candidate"; break; fi
  done
fi

[[ -n "$SOURCE_DIR" && -f "$SOURCE_DIR/bin/$SERVER_LAUNCHER" ]] || fail "Server launcher not found: bin/$SERVER_LAUNCHER"
[[ -f "$SOURCE_DIR/product.json" ]] || fail "Server package has no product.json: $SOURCE_DIR"

read_product_field() {
  node -e '
    const fs = require("node:fs");
    const file = process.argv[1];
    const key = process.argv[2];
    const product = JSON.parse(fs.readFileSync(file, "utf8"));
    const value = product[key];
    if (typeof value !== "string" || value.trim().length === 0) {
      process.stderr.write("Missing string product.json field: " + key + " (" + file + ")\n");
      process.exit(3);
    }
    process.stdout.write(value);
  ' "$1" "$2"
}

SOURCE_COMMIT="$(read_product_field "$SOURCE_DIR/product.json" commit)" || fail 'Could not read source product.json commit.'
SOURCE_VERSION="$(read_product_field "$SOURCE_DIR/product.json" version)" || fail 'Could not read source product.json version.'

python3 "$SCRIPT_DIR/configure-open-vsx-gallery.py" "$SOURCE_DIR"
python3 - "$SOURCE_DIR" "$DEST_DIR" <<'PY'
import pathlib
import shutil
import sys

source = pathlib.Path(sys.argv[1])
destination = pathlib.Path(sys.argv[2])
if destination.exists():
    shutil.rmtree(destination)
destination.parent.mkdir(parents=True, exist_ok=True)
shutil.copytree(source, destination, copy_function=shutil.copy2)
PY

DEST_COMMIT="$(read_product_field "$DEST_DIR/product.json" commit)" || fail 'Could not read staged product.json commit.'
DEST_VERSION="$(read_product_field "$DEST_DIR/product.json" version)" || fail 'Could not read staged product.json version.'
[[ "$SOURCE_COMMIT" == "$DEST_COMMIT" && "$SOURCE_VERSION" == "$DEST_VERSION" ]] || fail "Staged server identity mismatch."

[[ -f "$DEST_DIR/node.exe" || -f "$DEST_DIR/node" ]] || fail "Packaged Node runtime is missing from $DEST_DIR."
[[ -f "$DEST_DIR/out/server-main.js" ]] || fail "Packaged REH entrypoint missing from $DEST_DIR."
"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$DEST_DIR"

printf 'Copied platform package %s and verified identity.\nSource:      %s\nDestination: %s\n' "$TARGET" "$SOURCE_DIR" "$DEST_DIR"
printf 'Identity:    commit=%s version=%s\nLauncher:    bin/%s\n' "$DEST_COMMIT" "$DEST_VERSION" "$SERVER_LAUNCHER"
printf 'Files copied: '
find "$DEST_DIR" -type f | wc -l | tr -d ' '
printf '\n'
