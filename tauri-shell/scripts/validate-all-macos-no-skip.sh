#!/usr/bin/env bash
# Complete macOS Apple-Silicon validation pipeline. Any failed command or
# reported pending/skipped/ignored test stops the pipeline immediately.
set -Eeuo pipefail

SCRIPT_DIR="$(cd "$(dirname "$BASH_SOURCE")" && pwd)"
SHELL_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SHELL_ROOT/.." && pwd)"
TAURI_ROOT="$SHELL_ROOT/src-tauri"
BUILD_ROOT="$(cd "$REPO_ROOT/.." && pwd)"
EXPECTED_BRANCH="feat/tauri-shell-clean-start"
BUNDLE_ID="com.kadirnacar.code-tauri"

fail() { printf '[FAIL] %s\n' "$*" >&2; exit 1; }
pass() { printf '[PASS] %s\n' "$*"; }
info() { printf '\n[INFO] %s\n' "$*"; }

[[ "$(uname -s)" == "Darwin" ]] || fail "This full validation pipeline targets macOS."
[[ "$(uname -m)" == "arm64" ]] || fail "This pipeline requires Apple Silicon (arm64)."
[[ -d "$REPO_ROOT/.git" || -f "$REPO_ROOT/.git" ]] || fail "VS Code Git checkout not found."
cd "$REPO_ROOT"

CURRENT_BRANCH="$(git branch --show-current)"
[[ "$CURRENT_BRANCH" == "$EXPECTED_BRANCH" ]] || fail "Expected branch '$EXPECTED_BRANCH'; current branch is '$CURRENT_BRANCH'."
EXPECTED_COMMIT="$(git rev-parse HEAD)"
[[ -n "$EXPECTED_COMMIT" ]] || fail "Could not resolve checkout HEAD."

for executable in git node corepack python3 rustc cargo rustup lipo security codesign xcrun spctl hdiutil shasum; do
  command -v "$executable" >/dev/null 2>&1 || fail "Required command is missing: $executable"
done
cargo tauri --version >/dev/null 2>&1 || fail "Tauri CLI is missing. Install the Tauri v2 CLI before running this pipeline."

validate_release_signing_environment() {
  local identity identities api_any api_complete apple_any apple_id_complete
  identity="${APPLE_SIGNING_IDENTITY:-}"
  [[ "$identity" == "Developer ID Application:"* ]] || fail "APPLE_SIGNING_IDENTITY must be a Developer ID Application identity."
  identities="$(security find-identity -v -p codesigning 2>/dev/null)" || fail "Could not enumerate valid macOS code-signing identities."
  printf '%s\n' "$identities" | grep -F "\"$identity\"" >/dev/null || fail "APPLE_SIGNING_IDENTITY is not present among valid installed codesigning identities."

  api_any=no
  api_complete=no
  if [[ -n "${APPLE_API_KEY:-}" || -n "${APPLE_API_ISSUER:-}" || -n "${APPLE_API_KEY_PATH:-}" ]]; then
    api_any=yes
  fi
  if [[ -n "${APPLE_API_KEY:-}" && -n "${APPLE_API_ISSUER:-}" && -n "${APPLE_API_KEY_PATH:-}" && -r "${APPLE_API_KEY_PATH:-}" ]]; then
    api_complete=yes
  fi

  apple_any=no
  apple_id_complete=no
  if [[ -n "${APPLE_ID:-}" || -n "${APPLE_PASSWORD:-}" || -n "${APPLE_TEAM_ID:-}" ]]; then
    apple_any=yes
  fi
  if [[ -n "${APPLE_ID:-}" && -n "${APPLE_PASSWORD:-}" && -n "${APPLE_TEAM_ID:-}" ]]; then
    apple_id_complete=yes
  fi

  [[ "$api_any" == no || "$api_complete" == yes ]] || fail "The Apple API-key notarization credential tuple is incomplete."
  [[ "$apple_any" == no || "$apple_id_complete" == yes ]] || fail "The Apple ID notarization credential tuple is incomplete."
  [[ "$api_complete" == yes || "$apple_id_complete" == yes ]] || fail "Set a complete Apple notarization credential tuple: APPLE_API_KEY/APPLE_API_ISSUER/APPLE_API_KEY_PATH or APPLE_ID/APPLE_PASSWORD/APPLE_TEAM_ID."
  pass "Developer ID Application identity and a complete notarization credential set are available (values not displayed)."
}

validate_release_signing_environment

EXPECTED_NODE="$(tr -d '[:space:]' < "$REPO_ROOT/.nvmrc")"
ACTUAL_NODE="$(node -p 'process.versions.node')"
[[ "$ACTUAL_NODE" == "$EXPECTED_NODE" ]] || fail "Node mismatch: expected $EXPECTED_NODE, found $ACTUAL_NODE. Run nvm install && nvm use."

EXPECTED_PNPM="$(node -p "require('./package.json').packageManager || ''")"
[[ "$EXPECTED_PNPM" == pnpm@* ]] || fail "Root package.json does not pin pnpm."
EXPECTED_PNPM="${EXPECTED_PNPM#pnpm@}"
ACTUAL_PNPM="$(corepack pnpm --version)"
[[ "$ACTUAL_PNPM" == "$EXPECTED_PNPM" ]] || fail "pnpm mismatch: expected $EXPECTED_PNPM, found $ACTUAL_PNPM."

export VSCODE_TAURI_SERVER_DIR="$BUILD_ROOT/vscode-reh-web-darwin-arm64"
unset VSCODE_SKIP_PRELAUNCH
unset VSCODE_SKIP_AGENT_HOST_E2E

# Clear any inherited opt-out flags that could silently remove upstream test work.
while IFS='=' read -r env_name _; do
  case "$env_name" in
    VSCODE_SKIP_*) unset "$env_name" ;;
  esac
done < <(env)

RUN_ID="$(date '+%Y%m%d-%H%M%S')"
LOG_DIR="$REPO_ROOT/.build/tauri-full-validation/$RUN_ID"
mkdir -p "$LOG_DIR"
chmod 700 "$LOG_DIR"
STEP_NUMBER=0
LAST_LOG=""
trap 'result=$?; if [[ "$result" -ne 0 ]]; then printf "\n[STOPPED] Validation did not complete. Exit=%s. Logs: %s\n" "$result" "$LOG_DIR" >&2; fi' EXIT

run_step() {
  local label="$1"
  shift
  local slug
  local result
  STEP_NUMBER=$((STEP_NUMBER + 1))
  slug="$(printf '%s' "$label" | tr '[:upper:]' '[:lower:]' | tr -cs 'a-z0-9' '-')"
  LAST_LOG="$LOG_DIR/$(printf '%02d' "$STEP_NUMBER")-$slug.log"

  printf '\n============================================================\n'
  printf 'STEP %02d: %s\n' "$STEP_NUMBER" "$label"
  printf 'LOG: %s\n' "$LAST_LOG"
  printf '============================================================\n'

  set +e
  "$@" 2>&1 | tee "$LAST_LOG"
  result="${PIPESTATUS[0]}"
  set -e

  if [[ "$result" -ne 0 ]]; then
    printf '[FAIL] %s (exit %s)\n' "$label" "$result" >&2
    exit "$result"
  fi
  pass "$label"
}

assert_no_skipped_tests() {
  local logfile="$1"
  local label="$2"
  python3 - "$logfile" "$label" <<'PY'
import re
import sys
from pathlib import Path

log_path = Path(sys.argv[1])
label = sys.argv[2]
patterns = [
    re.compile(r"\b([1-9][0-9]*)\s+(?:pending|skipped|ignored|todo)\b", re.I),
    re.compile(r"\b([1-9][0-9]*)\s+tests?\s+(?:are\s+)?(?:pending|skipped|ignored|todo)\b", re.I),
    re.compile(r"\b(?:pending|skipped|ignored|todo)\s*(?:tests?)?\s*[:=]\s*([1-9][0-9]*)\b", re.I),
    re.compile(r"\b(?:skipping|skip)\s*[:=]?\s*([1-9][0-9]*)\b", re.I),
]
findings = []
for number, line in enumerate(log_path.read_text(encoding="utf-8", errors="replace").splitlines(), 1):
    for pattern in patterns:
        match = pattern.search(line)
        if match:
            findings.append((number, line.strip()))
            break

if findings:
    print(f"[FAIL] {label} reported skipped/pending/ignored tests:")
    for number, line in findings:
        print(f"  {log_path.name}:{number}: {line}")
    raise SystemExit(1)

print(f"[PASS] {label}: no non-zero pending/skipped/ignored/todo summary detected")
PY
}

run_test_step() {
  local label="$1"
  shift
  run_step "$label" "$@"
  assert_no_skipped_tests "$LAST_LOG" "$label"
}

run_rust_documentation_tests_when_available() {
  local has_doc_test_target
  has_doc_test_target="$(
    cargo metadata --no-deps --format-version 1 --manifest-path "$TAURI_ROOT/Cargo.toml" |
      python3 -c '
import json
import sys

metadata = json.load(sys.stdin)
package = next(
    (item for item in metadata.get("packages", []) if item.get("name") == "vscode-tauri-shell"),
    None,
)
if package is None:
    raise SystemExit("[FAIL] Cargo metadata does not contain vscode-tauri-shell.")

doc_targets = [
    target["name"]
    for target in package.get("targets", [])
    if target.get("doctest", False)
    and set(target.get("kind", [])).intersection({"lib", "proc-macro"})
]
print("yes" if doc_targets else "no")
'
  )" || return $?

  if [[ "$has_doc_test_target" == "yes" ]]; then
    cargo test --manifest-path "$TAURI_ROOT/Cargo.toml" --doc --all-features -- --include-ignored
  elif [[ "$has_doc_test_target" == "no" ]]; then
    printf '[INFO] DOC TESTS NOT APPLICABLE: vscode-tauri-shell exposes no library/proc-macro documentation-test target.\n'
  else
    fail "Could not determine whether vscode-tauri-shell exposes a Rust documentation-test target."
  fi
}

validate_python_sources() {
  python3 - "$SCRIPT_DIR" <<'PY'
from pathlib import Path
import sys

root = Path(sys.argv[1])
files = sorted(root.glob("*.py"))
if not files:
    raise SystemExit("[FAIL] No Tauri Python scripts found.")
for path in files:
    compile(path.read_text(encoding="utf-8"), str(path), "exec")
    print(f"[PASS] Python syntax: {path.name}")
print(f"[PASS] Checked all {len(files)} Python scripts without producing bytecode/cache files.")
PY
}

validate_tauri_test_sources() {
  python3 - "$SHELL_ROOT/workbench/tests" <<'PY'
from pathlib import Path
import re
import sys

root = Path(sys.argv[1])
files = sorted(root.glob("*.test.ts"))
if not files:
    raise SystemExit("[FAIL] Tauri Workbench test sources are missing.")
skip_patterns = [
    re.compile(r"\b(?:suite|test|describe|it)\.skip\s*\("),
    re.compile(r"\b(?:xdescribe|xit|xtest|xsuite)\s*\("),
]
failed = []
for path in files:
    source = path.read_text(encoding="utf-8")
    for pattern in skip_patterns:
        for match in pattern.finditer(source):
            line = source.count("\n", 0, match.start()) + 1
            failed.append(f"{path}:{line}: {match.group(0).strip()}")
    print(f"[PASS] Tauri test source present: {path.name}")
if failed:
    print("[FAIL] Tauri test sources contain explicit skip declarations:")
    print("\n".join(f"  {item}" for item in failed))
    raise SystemExit(1)
print(f"[PASS] No explicit skipped-test declarations in {len(files)} Tauri test files.")
PY
}

check_package_identity() {
  local file actual_commit actual_version
  for file in "$VSCODE_TAURI_SERVER_DIR/product.json" "$TAURI_ROOT/resources/vscode-server-web/product.json"; do
    [[ -s "$file" ]] || fail "REH product.json is missing: $file"
    actual_commit="$(node -e 'const p=require(process.argv[1]); process.stdout.write(p.commit || "")' "$file")"
    actual_version="$(node -e 'const p=require(process.argv[1]); process.stdout.write(p.version || "")' "$file")"
    printf '%s\n  expected commit: %s\n  actual commit:   %s\n  version:         %s\n' "$file" "$EXPECTED_COMMIT" "$actual_commit" "$actual_version"
    [[ "$actual_commit" == "$EXPECTED_COMMIT" ]] || fail "REH commit does not match checkout HEAD: $file"
    [[ -n "$actual_version" ]] || fail "REH version is empty: $file"
  done
  pass "Both REH packages match checkout HEAD $EXPECTED_COMMIT."
}

find_release_app() {
  local target_root candidate bundle_id
  target_root="${CARGO_TARGET_DIR:-$TAURI_ROOT/target}"
  if [[ "$target_root" != /* ]]; then
    target_root="$REPO_ROOT/$target_root"
  fi
  local app_dir="$target_root/aarch64-apple-darwin/release/bundle/macos"
  [[ -d "$app_dir" ]] || fail "Tauri release app bundle directory is missing: $app_dir"
  RELEASE_APP=""
  while IFS= read -r candidate; do
    bundle_id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$candidate/Contents/Info.plist" 2>/dev/null || true)"
    if [[ "$bundle_id" == "$BUNDLE_ID" ]]; then
      RELEASE_APP="$candidate"
      break
    fi
  done < <(find "$app_dir" -maxdepth 1 -type d -name '*.app' -prune -print)
  [[ -n "$RELEASE_APP" ]] || fail "Could not find a bundled app with identifier $BUNDLE_ID."
  printf '[PASS] Release app bundle: %s\n' "$RELEASE_APP"
}

find_release_dmg() {
  local target_root dmg_dir candidate count
  target_root="${CARGO_TARGET_DIR:-$TAURI_ROOT/target}"
  if [[ "$target_root" != /* ]]; then
    target_root="$REPO_ROOT/$target_root"
  fi
  dmg_dir="$target_root/aarch64-apple-darwin/release/bundle/dmg"
  [[ -d "$dmg_dir" ]] || fail "Tauri release DMG directory is missing: $dmg_dir"
  RELEASE_DMG=""
  count=0
  while IFS= read -r candidate; do
    RELEASE_DMG="$candidate"
    count=$((count + 1))
  done < <(find "$dmg_dir" -maxdepth 1 -type f -name '*.dmg' -print)
  [[ "$count" -eq 1 ]] || fail "Expected exactly one release DMG in $dmg_dir; found $count."
  printf '[PASS] Release DMG: %s\n' "$RELEASE_DMG"
}

info "Starting strict full validation for $EXPECTED_BRANCH @ $EXPECTED_COMMIT"
info "Node $ACTUAL_NODE | pnpm $ACTUAL_PNPM | macOS arm64"
info "Every stage is logged. The first failed stage stops the pipeline; no later stage is reported as passed."
info "Cargo ignored tests are explicitly included. Any reported pending/skipped/ignored test fails its test stage."

run_step "Install locked workspace dependencies" corepack pnpm install --frozen-lockfile
run_step "Install required Rust tooling components" rustup component add rustfmt clippy

run_step "Validate every Tauri shell script with Bash parser" bash -c '
  set -euo pipefail
  for file in "$1"/*.sh; do
    if [[ "$file" != "$1/validate-overlay.sh" ]]; then
      [[ -x "$file" ]] || { echo "[FAIL] Operator shell script is not executable: $file" >&2; exit 1; }
    fi
    bash -n "$file"
    echo "[PASS] $file"
  done
' _ "$SCRIPT_DIR"
run_step "Validate every Tauri Python script without creating pycache" validate_python_sources
run_step "Ensure Tauri Workbench tests contain no explicit skip declarations" validate_tauri_test_sources

run_step "Build the macOS ARM64 Web/REH runtime and apply all Tauri integrations" "$SCRIPT_DIR/build-web-runtime-macos-arm64.sh"
run_step "Stage the complete REH runtime into Tauri resources" "$SCRIPT_DIR/copy-server-bundle.sh"
run_step "Verify development, staged and checkout package identities" check_package_identity

run_step "Run the complete overlay validator with a real staged REH package" bash "$SCRIPT_DIR/validate-overlay.sh"
run_step "Run Workbench integration patcher fixtures directly" python3 "$SCRIPT_DIR/validate-workbench-integration.py" "$REPO_ROOT"
run_step "Run native menubar contract validator directly" python3 "$SCRIPT_DIR/verify-native-menubar-contract.py" "$REPO_ROOT"
run_step "Validate generated Tauri icons directly" "$SCRIPT_DIR/validate-icons.sh"
run_step "Verify every packaged browser extension asset directly" "$SCRIPT_DIR/verify-packaged-web-extensions.sh" "$TAURI_ROOT/resources/vscode-server-web"

run_step "Rust format check" bash -c 'cd "$1" && cargo fmt --check' _ "$TAURI_ROOT"
run_step "Rust Clippy with warnings treated as errors" bash -c 'cd "$1" && cargo clippy --all-targets --all-features -- -D warnings' _ "$TAURI_ROOT"
run_test_step "All Rust targets including ignored tests" cargo test --manifest-path "$TAURI_ROOT/Cargo.toml" --all-targets --all-features -- --include-ignored --test-threads=1
run_test_step "Rust documentation tests when a doc-test target exists" run_rust_documentation_tests_when_available

run_step "VS Code client TypeScript typecheck" corepack pnpm run typecheck-client
run_step "VS Code unit-test TypeScript typecheck" corepack pnpm run typecheck-test-unit
run_step "Build tooling TypeScript typecheck" corepack pnpm -C build run typecheck
run_step "TSEC compile check" corepack pnpm run tsec-compile-check
run_step "Monaco compile check" corepack pnpm run monaco-compile-check
run_step "VS Code declaration compile checks" corepack pnpm run vscode-dts-compile-check
run_step "Valid layers checks" corepack pnpm run valid-layers-check
run_step "Define class fields check" corepack pnpm run define-class-fields-check
run_step "Compile VS Code client and Copilot browser bundles" corepack pnpm run compile

[[ -s "$REPO_ROOT/out/vs/workbench/services/host/test/browser/tauriWorkspaceNavigation.test.js" ]] || fail "Compiled Tauri workspace navigation test is missing."
[[ -s "$REPO_ROOT/out/vs/workbench/test/browser/tauriWorkbenchStartup.test.js" ]] || fail "Compiled Tauri startup diagnostics test is missing."
pass "Both focused Tauri Workbench tests are present in the compiled browser test tree."

run_test_step "Build-system unit tests" corepack pnpm -C build run test
run_test_step "VS Code Node unit tests" corepack pnpm run test-node
run_test_step "All VS Code browser unit tests (Chromium, Firefox and WebKit)" corepack pnpm run test-browser
run_test_step "Electron unit tests" "$REPO_ROOT/scripts/test.sh"
run_test_step "Full desktop integration suites" "$REPO_ROOT/scripts/test-integration.sh"
run_test_step "Full remote integration suites" "$REPO_ROOT/scripts/test-remote-integration.sh"
run_test_step "Full web integration suites" "$REPO_ROOT/scripts/test-web-integration.sh"
run_test_step "Agent Host end-to-end suites (skip flags cleared)" "$REPO_ROOT/scripts/test-agent-host-e2e.sh"
run_test_step "Documentation release tests" "$REPO_ROOT/scripts/test-documentation.sh"

run_step "Build production macOS Apple Silicon .app and .dmg bundles" bash -c 'cd "$1" && cargo tauri build --target aarch64-apple-darwin --bundles app,dmg' _ "$TAURI_ROOT"
find_release_app
find_release_dmg
run_step "Verify production app bundle and embedded REH integrity" "$SCRIPT_DIR/verify-release-bundle.sh" "$RELEASE_APP" "$TAURI_ROOT/resources/vscode-server-web"
run_step "Sign, notarize and staple the final DMG separately" python3 "$SCRIPT_DIR/notarize-macos-release-dmg.py" "$RELEASE_DMG"
run_step "Verify app/DMG signatures, notarization, Gatekeeper and release manifest" python3 "$SCRIPT_DIR/verify-macos-release-artifacts.py" "$RELEASE_APP" "$RELEASE_DMG" "$TAURI_ROOT/resources/vscode-server-web"

info "All configured validation and test stages completed."
printf '[PASS] STRICT NO-SKIP VALIDATION COMPLETE\n'
printf 'Branch: %s\nCommit: %s\nLogs: %s\nApp bundle: %s\nDMG: %s\nManifest: %s/release-manifest.json\n' "$CURRENT_BRANCH" "$EXPECTED_COMMIT" "$LOG_DIR" "$RELEASE_APP" "$RELEASE_DMG" "$(dirname "$RELEASE_DMG")"
