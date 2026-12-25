#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

if [[ -n "${VSCODE_TAURI_SERVER_DIR:-}" ]]; then
  SERVER_DIR="$VSCODE_TAURI_SERVER_DIR"
else
  SERVER_DIR=""
  for candidate in \
    "$REPO_ROOT/../vscode-reh-web-darwin-arm64" \
    "$REPO_ROOT/../vscode-server-darwin-arm64-web" \
    "$REPO_ROOT/tauri-shell/src-tauri/resources/vscode-server-web"; do
    if [[ -d "$candidate" ]]; then
      SERVER_DIR="$candidate"
      break
    fi
  done
fi

printf '== VS Code checkout ==\n%s\n' "$REPO_ROOT"
printf '\n== Server package ==\n'
if [[ -z "$SERVER_DIR" || ! -d "$SERVER_DIR" ]]; then
  echo '[ERROR] Server package directory was not found.'
  echo 'Run ./tauri-shell/scripts/build-web-runtime-macos-arm64.sh first.'
  exit 2
fi
printf '%s\n' "$SERVER_DIR"

python3 - "$REPO_ROOT" "$SERVER_DIR" <<'PY'
import json
import pathlib
import sys

repo = pathlib.Path(sys.argv[1])
server = pathlib.Path(sys.argv[2])

for label, folder in (("Source", repo / "extensions" / "typescript-language-features"),
                      ("Packaged", server / "extensions" / "typescript-language-features")):
    manifest_path = folder / "package.json"
    print(f"\n== {label} TypeScript extension ==")
    if not manifest_path.is_file():
        print(f"[FAIL] Manifest missing: {manifest_path}")
        continue
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    print(f"Name: {manifest.get('name')}")
    print(f"Version: {manifest.get('version')}")
    print(f"main: {manifest.get('main')}")
    print(f"browser: {manifest.get('browser')}")
    for label2, relative in (("main", manifest.get("main")), ("browser", manifest.get("browser"))):
        if not relative:
            print(f"[{label2.upper()}] not declared")
            continue
        target = folder / relative
        candidates = (target, target.with_suffix(".js"), target / "index.js")
        found = next((candidate for candidate in candidates if candidate.is_file()), None)
        if found:
            print(f"[PASS] {label2} entry: {found}")
        else:
            print(f"[FAIL] {label2} entry missing: {target}")
    for required in (folder / "dist" / "browser" / "extension.js",
                     folder / "dist" / "browser" / "typescript" / "tsserver.web.js"):
        if required.is_file():
            print(f"[PASS] required web asset: {required}")
        else:
            print(f"[FAIL] required web asset missing: {required}")

print("\n== Browser build source ==")
script = repo / "extensions" / "typescript-language-features" / "esbuild.browser.mts"
print(f"[{'PASS' if script.is_file() else 'FAIL'}] {script}")
print("The browser entry and web tsserver worker are produced by `pnpm run compile-web`.")
PY

printf '\n== Server / Extension Host logs ==\n'
APP_DATA="$HOME/Library/Application Support/com.kadirnacar.code-tauri"
if [[ -d "$APP_DATA/logs" ]]; then
  find "$APP_DATA/logs" -maxdepth 4 -type f \
    \( -iname '*extension*' -o -iname '*renderer*' -o -iname '*server*' \) \
    -print | sort
else
  echo "[WARN] App logs directory not found: $APP_DATA/logs"
fi

cat <<'MSG'

Root-cause guidance:
- If the source browser entry is missing, run build-web-runtime-macos-arm64.sh.
- If source exists but packaged browser entry is missing, rebuild the REH package after compile-web.
- If both packaged files exist and the runtime still errors, collect the first exception from Developer: Show Logs... -> Extension Host (Web).
MSG
