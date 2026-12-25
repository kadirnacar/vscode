#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
if [[ -n "${1:-}" ]]; then
  SERVER_DIR="$1"
elif [[ -n "${VSCODE_TAURI_SERVER_DIR:-}" ]]; then
  SERVER_DIR="$VSCODE_TAURI_SERVER_DIR"
else
  SERVER_DIR="$BUILD_ROOT/vscode-reh-web-darwin-arm64"
  [[ -d "$SERVER_DIR" ]] || SERVER_DIR="$REPO_ROOT/tauri-shell/src-tauri/resources/vscode-server-web"
fi

[[ -d "$SERVER_DIR/extensions" ]] || { printf '[FAIL] No extensions directory: %s\n' "$SERVER_DIR" >&2; exit 2; }
python3 - "$SERVER_DIR" <<'PY'
import json
import pathlib
import sys

server = pathlib.Path(sys.argv[1])
extensions = server / "extensions"
checked = 0
failed = []

for ext_dir in sorted(p for p in extensions.iterdir() if p.is_dir()):
    manifest_path = ext_dir / "package.json"
    if not manifest_path.is_file():
        continue
    try:
        manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    except Exception as exc:
        print(f"[FAIL] Cannot parse {manifest_path}: {exc}")
        failed.append(str(manifest_path))
        continue
    browser = manifest.get("browser")
    if not browser:
        continue
    checked += 1
    relative = pathlib.PurePosixPath(browser.removeprefix("./"))
    target = ext_dir.joinpath(*relative.parts)
    candidates = [target, target.with_suffix(".js"), target / "index.js"]
    found = next((p for p in candidates if p.is_file()), None)
    if found:
        print(f"[PASS] {manifest.get('name', ext_dir.name)} browser entry: {found.relative_to(server)}")
    else:
        print(f"[FAIL] {manifest.get('name', ext_dir.name)} browser entry missing: {browser}")
        print("       checked: " + ", ".join(str(p.relative_to(server)) for p in candidates))
        failed.append(ext_dir.name)

if checked == 0:
    print("[WARN] No packaged extension manifests declare a browser entry.")
else:
    print(f"\nBrowser entrypoints checked: {checked}")

# TypeScript requires both its browser extension bundle and the web tsserver worker.
ts_dir = extensions / "typescript-language-features" / "dist" / "browser"
for required in (ts_dir / "extension.js", ts_dir / "typescript" / "tsserver.web.js"):
    if required.is_file() and required.stat().st_size > 0:
        print(f"[PASS] Required TypeScript web asset: {required.relative_to(server)}")
    else:
        print(f"[FAIL] Required TypeScript web asset missing: {required}")
        failed.append(str(required))

if failed:
    print("\nMissing browser assets: " + ", ".join(failed))
    raise SystemExit(1)
PY
