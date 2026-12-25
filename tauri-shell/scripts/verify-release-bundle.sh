#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
APP_PATH="${1:-}"
SOURCE_SERVER_DIR="${2:-$REPO_ROOT/tauri-shell/src-tauri/resources/vscode-server-web}"

fail() { printf '[FAIL] %s\n' "$*" >&2; exit 2; }
pass() { printf '[PASS] %s\n' "$*"; }

[[ -n "$APP_PATH" ]] || fail "Usage: $0 /path/to/Code - OSS (Tauri).app [staged-server-directory]"
[[ -d "$APP_PATH" && "$APP_PATH" == *.app ]] || fail "Not a macOS .app bundle: $APP_PATH"
[[ -d "$SOURCE_SERVER_DIR" ]] || fail "Staged source server directory is missing: $SOURCE_SERVER_DIR"

APP_RESOURCES="$APP_PATH/Contents/Resources"
APP_SERVER_DIR="$APP_RESOURCES/resources/vscode-server-web"
INFO_PLIST="$APP_PATH/Contents/Info.plist"

[[ -f "$INFO_PLIST" ]] || fail "App Info.plist is missing: $INFO_PLIST"
[[ -d "$APP_RESOURCES" ]] || fail "App Resources directory is missing: $APP_RESOURCES"
[[ -d "$APP_SERVER_DIR" ]] || fail "Packaged server resource directory is missing: $APP_SERVER_DIR"

PLIST_BUDDY="/usr/libexec/PlistBuddy"
LIPO="/usr/bin/lipo"
[[ -x "$PLIST_BUDDY" ]] || fail "PlistBuddy is unavailable."
[[ -x "$LIPO" ]] || fail "lipo is unavailable."

APP_EXECUTABLE="$("$PLIST_BUDDY" -c 'Print :CFBundleExecutable' "$INFO_PLIST" 2>/dev/null)" \
  || fail "CFBundleExecutable is missing from app Info.plist."
APP_BINARY="$APP_PATH/Contents/MacOS/$APP_EXECUTABLE"
[[ -f "$APP_BINARY" ]] || fail "Packaged app executable is missing: $APP_BINARY"

check_arm64() {
  local file="$1"
  local description="$2"
  local architectures
  architectures="$("$LIPO" -archs "$file" 2>/dev/null)" || fail "Cannot inspect architecture: $file"
  case " $architectures " in
    *" arm64 "*) pass "$description contains arm64 ($architectures)" ;;
    *) fail "$description does not contain arm64 (found: $architectures)" ;;
  esac
}

check_arm64 "$APP_BINARY" "Tauri app executable"
check_arm64 "$APP_SERVER_DIR/node" "Packaged REH Node runtime"

python3 - "$SOURCE_SERVER_DIR/product.json" "$APP_SERVER_DIR/product.json" "$APP_SERVER_DIR" <<'PY'
import json
import pathlib
import sys

source_product_path = pathlib.Path(sys.argv[1])
app_product_path = pathlib.Path(sys.argv[2])
server = pathlib.Path(sys.argv[3])

def read_product(path):
    try:
        product = json.loads(path.read_text(encoding="utf-8"))
    except Exception as exc:
        raise SystemExit(f"[FAIL] Invalid product metadata {path}: {exc}")
    for field in ("commit", "version"):
        if not isinstance(product.get(field), str) or not product[field].strip():
            raise SystemExit(f"[FAIL] {path} has no valid {field}")
    return product

source = read_product(source_product_path)
packaged = read_product(app_product_path)
if (source["commit"], source["version"]) != (packaged["commit"], packaged["version"]):
    raise SystemExit(
        "[FAIL] Packaged server identity differs from staged source: "
        f"source={source['commit']}@{source['version']} "
        f"app={packaged['commit']}@{packaged['version']}"
    )
print(f"[PASS] Packaged server identity matches staged source: {packaged['commit']} version={packaged['version']}")

required_executables = [
    server / "bin" / "code-server-oss",
    server / "node",
]
required_files = [
    server / "out" / "server-main.js",
]
required_dirs = [
    server / "node_modules",
    server / "extensions",
]
for path in required_executables:
    if not path.is_file() or not __import__("os").access(path, __import__("os").X_OK):
        raise SystemExit(f"[FAIL] Required server executable is missing or not executable: {path}")
    print(f"[PASS] Packaged server executable: {path.relative_to(server)}")
for path in required_files:
    if not path.is_file():
        raise SystemExit(f"[FAIL] Required server file is missing or not a regular file: {path}")
    print(f"[PASS] Packaged server file: {path.relative_to(server)}")
for path in required_dirs:
    if not path.is_dir():
        raise SystemExit(f"[FAIL] Required server directory is missing: {path}")
    print(f"[PASS] Packaged server directory: {path.relative_to(server)}")

if (server / "extensions" / "copilot").exists():
    raise SystemExit("[FAIL] GitHub Copilot Chat is present in the packaged Tauri app.")
if "defaultChatAgent" in packaged:
    raise SystemExit("[FAIL] Packaged product.json still declares defaultChatAgent.")
print("[PASS] Default Copilot Chat extension is absent from the packaged app.")
PY

"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$APP_SERVER_DIR"
pass "Production app bundle integrity verified: $APP_PATH"
