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

product_path = server / "product.json"
try:
    product = json.loads(product_path.read_text(encoding="utf-8"))
except Exception as exc:
    print(f"[FAIL] Cannot read packaged product metadata {product_path}: {exc}")
    failed.append(str(product_path))
    product = {}

copilot_dir = extensions / "copilot"
if copilot_dir.exists():
    print("[FAIL] GitHub Copilot Chat is bundled in the default Tauri server package.")
    failed.append(str(copilot_dir))
else:
    print("[PASS] GitHub Copilot Chat is not installed in the default Tauri server package.")

if "defaultChatAgent" in product:
    print("[FAIL] Packaged product.json still selects a default Copilot chat agent.")
    failed.append("product.json#defaultChatAgent")
else:
    print("[PASS] Packaged product.json has no default Copilot chat agent.")

auto_update_ids = product.get("builtInExtensionsEnabledWithAutoUpdates", [])
if not isinstance(auto_update_ids, list):
    print("[FAIL] Packaged product.json has an invalid builtInExtensionsEnabledWithAutoUpdates value.")
    failed.append("product.json#builtInExtensionsEnabledWithAutoUpdates")
elif any(isinstance(value, str) and value.lower() == "github.copilot-chat" for value in auto_update_ids):
    print("[FAIL] Packaged product.json still auto-updates the excluded GitHub.copilot-chat extension.")
    failed.append("product.json#builtInExtensionsEnabledWithAutoUpdates")
else:
    print("[PASS] Packaged product.json does not auto-update the excluded Copilot Chat extension.")

trusted_auth_access = product.get("trustedExtensionAuthAccess", {})
if not isinstance(trusted_auth_access, dict):
    print("[FAIL] Packaged product.json has an invalid trustedExtensionAuthAccess value.")
    failed.append("product.json#trustedExtensionAuthAccess")
elif any(
    isinstance(extension_id, str) and extension_id.lower() == "github.copilot-chat"
    for extension_ids in trusted_auth_access.values()
    if isinstance(extension_ids, list)
    for extension_id in extension_ids
):
    print("[FAIL] Packaged product.json still grants auth access to the omitted GitHub.copilot-chat extension.")
    failed.append("product.json#trustedExtensionAuthAccess")
else:
    print("[PASS] Packaged product.json has no auth trust grant for the omitted Copilot Chat extension.")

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
