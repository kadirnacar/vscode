#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
DEST_DIR="$REPO_ROOT/tauri-shell/src-tauri/resources/vscode-server-web"
SERVER_APP="$(cd "$REPO_ROOT" && node -p "require('./product.json').serverApplicationName || 'code-server-oss'")"

CANDIDATES=(
  "$BUILD_ROOT/vscode-reh-web-darwin-arm64"
  "$BUILD_ROOT/vscode-server-darwin-arm64-web"
  "$REPO_ROOT/vscode-reh-web-darwin-arm64"
  "$REPO_ROOT/vscode-server-darwin-arm64-web"
)

fail() { printf 'ERROR: %s\n' "$*" >&2; exit 2; }

read_product_field() {
  node -e '
    const fs = require("node:fs");
    const file = process.argv[1];
    const key = process.argv[2];
    const product = JSON.parse(fs.readFileSync(file, "utf8"));
    const value = product[key];
    if (typeof value !== "string" || value.trim().length === 0) {
      process.stderr.write(`Missing string product.json field: ${key} (${file})\\n`);
      process.exit(3);
    }
    process.stdout.write(value);
  ' "$1" "$2"
}

if [[ -n "${VSCODE_TAURI_SERVER_DIR:-}" ]]; then
  SOURCE_DIR="$VSCODE_TAURI_SERVER_DIR"
else
  SOURCE_DIR=""
  for candidate in "${CANDIDATES[@]}"; do
    if [[ -x "$candidate/bin/$SERVER_APP" ]]; then
      SOURCE_DIR="$candidate"
      break
    fi
  done
fi

if [[ -z "$SOURCE_DIR" || ! -x "$SOURCE_DIR/bin/$SERVER_APP" ]]; then
  printf 'ERROR: VS Code server launcher missing or not executable.\n' >&2
  printf 'Expected launcher: bin/%s\n' "$SERVER_APP" >&2
  printf 'Checked directories:\n' >&2
  printf '  %s\n' "${CANDIDATES[@]}" >&2
  printf '\nRun: ./tauri-shell/scripts/inspect-server-output.sh\n' >&2
  printf 'Or set VSCODE_TAURI_SERVER_DIR to the package directory.\n' >&2
  exit 2
fi

[[ -f "$SOURCE_DIR/product.json" ]] || fail "Server package has no product.json: $SOURCE_DIR"
command -v rsync >/dev/null 2>&1 || fail 'rsync is required.'
command -v node >/dev/null 2>&1 || fail 'node is required to verify package identity.'

SOURCE_COMMIT="$(read_product_field "$SOURCE_DIR/product.json" commit)" || fail 'Could not read source product.json commit.'
SOURCE_VERSION="$(read_product_field "$SOURCE_DIR/product.json" version)" || fail 'Could not read source product.json version.'

node - "$SOURCE_DIR" <<'NODE'
const fs = require("node:fs");
const path = require("node:path");
const root = process.argv[2];
const product = JSON.parse(fs.readFileSync(path.join(root, "product.json"), "utf8"));
if (fs.existsSync(path.join(root, "extensions", "copilot"))) {
  process.stderr.write("ERROR: bundled GitHub Copilot Chat is still present. Rebuild with build-web-runtime-macos-arm64.sh.\\n");
  process.exit(2);
}
if (Object.prototype.hasOwnProperty.call(product, "defaultChatAgent")) {
  process.stderr.write("ERROR: product.json still declares a default Copilot chat agent. Rebuild the Tauri REH package.\\n");
  process.exit(2);
}
const autoUpdateExtensions = product.builtInExtensionsEnabledWithAutoUpdates;
if (!Array.isArray(autoUpdateExtensions) ||
    autoUpdateExtensions.some(id => typeof id === "string" && id.toLowerCase() === "github.copilot-chat")) {
  process.stderr.write("ERROR: product.json still auto-updates the excluded GitHub.copilot-chat extension. Rebuild the Tauri REH package.\\n");
  process.exit(2);
}
const trustedAuthAccess = product.trustedExtensionAuthAccess;
if (trustedAuthAccess && typeof trustedAuthAccess === "object" && !Array.isArray(trustedAuthAccess) &&
    Object.values(trustedAuthAccess).some(ids =>
      Array.isArray(ids) && ids.some(id => typeof id === "string" && id.toLowerCase() === "github.copilot-chat")
    )) {
  process.stderr.write("ERROR: product.json still grants auth access to the omitted GitHub.copilot-chat extension. Rebuild the Tauri REH package.\\n");
  process.exit(2);
}
console.log("[PASS] Source package excludes Copilot Chat, auto-update registration and auth trust grants.");
NODE

mkdir -p "$DEST_DIR"
# rsync's default quick-check compares size and mtime. A rebuilt product.json
# can retain both while its commit changes, so checksum comparison is required.
# --itemize-changes also makes refreshed files visible in operator output.
rsync -a --delete --checksum --itemize-changes "$SOURCE_DIR/" "$DEST_DIR/"
test -x "$DEST_DIR/bin/$SERVER_APP"
"$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$DEST_DIR"

DEST_COMMIT="$(read_product_field "$DEST_DIR/product.json" commit)" || fail 'Could not read staged product.json commit.'
DEST_VERSION="$(read_product_field "$DEST_DIR/product.json" version)" || fail 'Could not read staged product.json version.'
if [[ "$SOURCE_COMMIT" != "$DEST_COMMIT" || "$SOURCE_VERSION" != "$DEST_VERSION" ]]; then
  printf 'ERROR: staged server identity does not match its source.\n' >&2
  printf 'Source:      commit=%s version=%s\n' "$SOURCE_COMMIT" "$SOURCE_VERSION" >&2
  printf 'Destination: commit=%s version=%s\n' "$DEST_COMMIT" "$DEST_VERSION" >&2
  exit 2
fi

printf 'Copied and identity-verified complete server package.\nSource:      %s\nDestination: %s\n' "$SOURCE_DIR" "$DEST_DIR"
printf 'Identity:    commit=%s version=%s\n' "$DEST_COMMIT" "$DEST_VERSION"
printf 'Launcher:    %s/bin/%s\n' "$DEST_DIR" "$SERVER_APP"
printf 'Files copied: '
find "$DEST_DIR" -type f | wc -l | tr -d ' '
printf '\n'
