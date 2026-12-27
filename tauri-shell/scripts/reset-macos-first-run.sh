#!/usr/bin/env bash
# Reset only Code - OSS (Tauri) app state/install data on macOS.
# Default mode is a dry run. Destructive mode requires --execute and a typed confirmation.
set -Eeuo pipefail

SCRIPT_DIR="$(cd "$(dirname "$BASH_SOURCE")" && pwd)"
SHELL_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
REPO_ROOT="$(cd "$SHELL_ROOT/.." && pwd)"

APP_ID="com.kadirnacar.code-tauri"
APP_NAME="Code - OSS (Tauri)"
APP_DATA="$HOME/Library/Application Support/$APP_ID"
KEYCHAIN_SERVICE="$APP_ID.vscode-secrets"
KEYCHAIN_INDEX_ACCOUNT="__vscode_secret_storage_index_v1__"
MODE="dry-run"

fail() { printf '[FAIL] %s\n' "$*" >&2; exit 1; }
info() { printf '[INFO] %s\n' "$*"; }
pass() { printf '[PASS] %s\n' "$*"; }

for arg in "$@"; do
  case "$arg" in
    --execute) MODE="execute" ;;
    --help|-h)
      cat <<'HELP'
Usage:
  reset-macos-first-run.sh             Preview the exact cleanup plan (safe dry run)
  reset-macos-first-run.sh --execute   Delete Code - OSS (Tauri) app state and app bundles

The destructive mode removes only bundle identifier:
  com.kadirnacar.code-tauri

It clears this app's Application Support, user data, server data, extensions,
logs, caches, WebKit/HTTP storage, saved state, preferences, app-specific
Keychain secrets and installed .app bundles found by macOS metadata or in
/Applications and ~/Applications.

It does not delete the VS Code source checkout, other VS Code products,
general GitHub credentials, system-wide WebKit data or unrelated Keychain items.

The app must be fully quit before cleanup. Destructive mode asks for the exact
confirmation phrase: RESET com.kadirnacar.code-tauri
HELP
      exit 0
      ;;
    *) fail "Unknown argument: $arg" ;;
  esac
done

[[ "$(uname -s)" == "Darwin" ]] || fail "This reset script is for macOS."
command -v security >/dev/null 2>&1 || fail "macOS security command is unavailable."
command -v python3 >/dev/null 2>&1 || fail "python3 is required."
command -v lsof >/dev/null 2>&1 || fail "lsof is required to verify that no runtime lock is open."
PLIST_BUDDY="/usr/libexec/PlistBuddy"
LSREGISTER="/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
[[ -x "$PLIST_BUDDY" ]] || fail "PlistBuddy is unavailable."

WORK_DIR="$(mktemp -d "${TMPDIR:-/tmp}/tauri-first-run-reset.XXXXXX")"
chmod 700 "$WORK_DIR"
trap 'rm -rf "$WORK_DIR"' EXIT
PATHS_FILE="$WORK_DIR/cleanup-paths.txt"
BUNDLES_FILE="$WORK_DIR/app-bundles.txt"
INDEX_FILE="$WORK_DIR/keychain-index.json"
: > "$PATHS_FILE"
: > "$BUNDLES_FILE"

add_path() {
  local candidate="$1"
  [[ -e "$candidate" || -L "$candidate" ]] || return 0
  grep -Fqx "$candidate" "$PATHS_FILE" 2>/dev/null || printf '%s\n' "$candidate" >> "$PATHS_FILE"
}

add_bundle_if_owned() {
  local candidate="$1"
  local bundle_id
  [[ -d "$candidate" && "$candidate" == *.app ]] || return 0
  bundle_id="$("$PLIST_BUDDY" -c 'Print :CFBundleIdentifier' "$candidate/Contents/Info.plist" 2>/dev/null || true)"
  [[ "$bundle_id" == "$APP_ID" ]] || return 0

  # Keep build products under this source checkout. They are not installed
  # copies and are deliberately separate from the user's macOS app state.
  case "$candidate/" in
    "$REPO_ROOT/"*)
      info "Keeping source-checkout build artifact: $candidate"
      return 0
      ;;
  esac

  grep -Fqx "$candidate" "$BUNDLES_FILE" 2>/dev/null || printf '%s\n' "$candidate" >> "$BUNDLES_FILE"
}

# App-owned runtime profile: this includes user-data, server-data, extensions,
# connection-token, server-port, runtime/window leases and per-session logs.
add_path "$APP_DATA"
add_path "$HOME/Library/Caches/$APP_ID"
add_path "$HOME/Library/Logs/$APP_ID"
add_path "$HOME/Library/Preferences/$APP_ID.plist"
add_path "$HOME/Library/Saved Application State/$APP_ID.savedState"
add_path "$HOME/Library/WebKit/$APP_ID"
add_path "$HOME/Library/HTTPStorages/$APP_ID"
add_path "$HOME/Library/Containers/$APP_ID"
add_path "$HOME/Library/Application Scripts/$APP_ID"
add_path "$HOME/Library/Group Containers/group.$APP_ID"
add_path "$HOME/Library/LaunchAgents/$APP_ID.plist"

for candidate in "$HOME/Library/Preferences/ByHost/$APP_ID".*.plist; do
  add_path "$candidate"
done
for candidate in "$HOME/Library/Logs/DiagnosticReports/$APP_NAME"* "$HOME/Library/Logs/DiagnosticReports/vscode-tauri-shell"*; do
  add_path "$candidate"
done
add_path "$HOME/Library/Logs/$APP_NAME"

# Discover every indexed app bundle with this exact CFBundleIdentifier.
if command -v mdfind >/dev/null 2>&1; then
  while IFS= read -r candidate; do
    [[ -n "$candidate" ]] && add_bundle_if_owned "$candidate"
  done < <(mdfind "kMDItemCFBundleIdentifier == '$APP_ID'" 2>/dev/null || true)
fi

# Spotlight can be disabled or its index can be stale. Check the standard
# system/user install roots directly as a fallback, still validating Info.plist.
for search_root in /Applications "$HOME/Applications"; do
  if [[ -d "$search_root" ]]; then
    while IFS= read -r candidate; do
      add_bundle_if_owned "$candidate"
    done < <(find "$search_root" -maxdepth 5 -type d -name '*.app' -prune -print 2>/dev/null || true)
  fi
done

# Read the app's own Keychain index only. The Rust SecretStorage provider
# stores extension secrets under the exact app-owned service name above.
KEYCHAIN_HAS_INDEX="false"
INDEX_JSON=""
set +e
INDEX_JSON="$(security find-generic-password -s "$KEYCHAIN_SERVICE" -a "$KEYCHAIN_INDEX_ACCOUNT" -w 2>&1)"
KEYCHAIN_STATUS=$?
set -e
if [[ "$KEYCHAIN_STATUS" -eq 0 ]]; then
  KEYCHAIN_HAS_INDEX="true"
  printf '%s' "$INDEX_JSON" > "$INDEX_FILE"
elif printf '%s' "$INDEX_JSON" | grep -qi 'could not be found\|not found'; then
  KEYCHAIN_HAS_INDEX="false"
else
  fail "Could not inspect the app-specific Keychain index safely: $INDEX_JSON"
fi

# Refuse to remove storage while either the Tauri shell or its managed REH
# server still runs. The user must quit the app; this script never kills processes.
ACTIVE_PROCESSES="$WORK_DIR/active-processes.txt"
ps -axo pid=,comm=,args= | awk -v self="$" -v app_data="$APP_DATA" '
  {
    if ($1 != self && $2 != "awk" && $2 != "ps") {
      if ($0 ~ /vscode-tauri-shell/) {
        print
      } else if (index($0, app_data) > 0 && $0 ~ /code-server-oss/) {
        print
      } else if (index($0, app_data) > 0 && $0 ~ /server-main[.]js/) {
        print
      }
    }
  }
' > "$ACTIVE_PROCESSES"
if [[ -s "$ACTIVE_PROCESSES" ]]; then
  printf '[FAIL] The Tauri app or its REH server is still running:\n' >&2
  cat "$ACTIVE_PROCESSES" >&2
  fail "Quit all Code - OSS (Tauri) windows and re-run this script."
fi

for lock_path in "$APP_DATA/runtime.lock" "$APP_DATA/window.lock" "$APP_DATA"/instances/*/window.lock; do
  [[ -f "$lock_path" ]] || continue
  lock_handles="$(lsof -nP "$lock_path" 2>/dev/null || true)"
  if [[ -n "$lock_handles" ]]; then
    printf '[FAIL] Runtime lock is still open:\n%s\n' "$lock_handles" >&2
    fail "Close the owning Code - OSS (Tauri) process before cleanup."
  fi
done

if [[ "$MODE" == "dry-run" ]]; then
  printf 'DRY RUN — no files, bundles or Keychain items have been changed.\n'
  printf '\nApp bundle identifier: %s\n' "$APP_ID"
  printf '\nFilesystem targets:\n'
  if [[ -s "$PATHS_FILE" ]]; then
    sed 's/^/  /' "$PATHS_FILE"
  else
    printf '  (none found)\n'
  fi
  printf '\nInstalled app bundles:\n'
  if [[ -s "$BUNDLES_FILE" ]]; then
    sed 's/^/  /' "$BUNDLES_FILE"
  else
    printf '  (none found)\n'
  fi
  if [[ "$KEYCHAIN_HAS_INDEX" == "true" ]]; then
    KEY_COUNT="$(python3 - "$INDEX_FILE" <<'PY'
import json, sys
with open(sys.argv[1], encoding="utf-8") as source:
    keys = json.load(source)
if not isinstance(keys, list) or any(not isinstance(k, str) for k in keys):
    raise SystemExit("Invalid app-specific Keychain index.")
print(len(keys))
PY
)"
    printf '\nApp-specific Keychain secrets: %s indexed entries plus the index item\n' "$KEY_COUNT"
  else
    printf '\nApp-specific Keychain secrets: no index item found\n'
  fi
  printf '\nTo execute this exact cleanup, run:\n  %s --execute\n' "$0"
  exit 0
fi

[[ -t 0 ]] || fail "Destructive mode requires an interactive terminal."
printf '\nThis permanently deletes only app-owned data for %s.\n' "$APP_ID"
printf 'It does not delete the source repository or other VS Code installations.\n'
printf 'Type exactly: RESET %s\n' "$APP_ID"
printf '> '
IFS= read -r confirmation
[[ "$confirmation" == "RESET $APP_ID" ]] || fail "Confirmation did not match; nothing was deleted."

# Delete only indexed extension secrets from the dedicated app-specific service.
if [[ "$KEYCHAIN_HAS_INDEX" == "true" ]]; then
  python3 - "$KEYCHAIN_SERVICE" "$KEYCHAIN_INDEX_ACCOUNT" "$INDEX_FILE" <<'PY'
import json
import subprocess
import sys

service, index_account, index_path = sys.argv[1:]
with open(index_path, encoding="utf-8") as source:
    keys = json.load(source)
if not isinstance(keys, list) or any(not isinstance(key, str) for key in keys):
    raise SystemExit("[FAIL] App-specific Keychain index is invalid; refusing partial cleanup.")

accounts = ["secret:" + key for key in keys]
accounts.append(index_account)
failures = []
for account in accounts:
    result = subprocess.run(
        ["/usr/bin/security", "delete-generic-password", "-s", service, "-a", account],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.PIPE,
        text=True,
        check=False,
    )
    if result.returncode != 0:
        failures.append((account, result.stderr.strip()))
if failures:
    for account, error in failures:
        print(f"[FAIL] Could not delete app Keychain account {account!r}: {error}", file=sys.stderr)
    raise SystemExit(1)
print(f"[PASS] Deleted {len(accounts) - 1} app extension secrets and their index from the dedicated Keychain service.")
PY
else
  pass "No app-specific Keychain secret index was present."
fi

# Unregister then remove the exact app bundles found above.
if [[ -s "$BUNDLES_FILE" ]]; then
  while IFS= read -r bundle; do
    [[ -n "$bundle" ]] || continue
    if [[ -x "$LSREGISTER" ]]; then
      "$LSREGISTER" -u "$bundle" >/dev/null 2>&1 || true
    fi
    rm -rf "$bundle"
    [[ ! -e "$bundle" ]] || fail "Could not remove installed app bundle: $bundle"
    pass "Removed installed app bundle: $bundle"
  done < "$BUNDLES_FILE"
fi

while IFS= read -r target; do
  [[ -n "$target" ]] || continue
  rm -rf "$target"
  [[ ! -e "$target" && ! -L "$target" ]] || fail "Could not remove app-owned path: $target"
  pass "Removed: $target"
done < "$PATHS_FILE"

# Verify the persisted app profile and common app-scoped cache locations are gone.
for target in \
  "$APP_DATA" \
  "$HOME/Library/Caches/$APP_ID" \
  "$HOME/Library/Logs/$APP_ID" \
  "$HOME/Library/Preferences/$APP_ID.plist" \
  "$HOME/Library/Saved Application State/$APP_ID.savedState" \
  "$HOME/Library/WebKit/$APP_ID" \
  "$HOME/Library/HTTPStorages/$APP_ID" \
  "$HOME/Library/Containers/$APP_ID"; do
  [[ ! -e "$target" && ! -L "$target" ]] || fail "First-run state still exists: $target"
done

pass "Tauri app data, user profile, extensions, server data, logs, cache, WebKit state and app-scoped preferences are cleared."
printf '\n[FIRST-RUN RESET COMPLETE]\n'
printf 'Next launch will create a new app profile, connection token, server port, logs and window/runtime leases.\n'
printf 'Source checkout and other VS Code installations were left untouched.\n'
