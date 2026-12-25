#!/usr/bin/env bash
set -euo pipefail

APP_DATA="${VSCODE_TAURI_APP_DATA:-$HOME/Library/Application Support/com.kadirnacar.code-tauri}"
LOCK_FILE="$APP_DATA/runtime.lock"

printf '%s\n' '== Runtime lock file =='
printf '%s\n' "$LOCK_FILE"
if [[ ! -f "$LOCK_FILE" ]]; then
  echo '[INFO] No runtime lock file found.'
  exit 0
fi
cat "$LOCK_FILE"

PGID="$(sed -n 's/^pgid=//p' "$LOCK_FILE" | head -n 1)"
STATE="$(sed -n 's/^state=//p' "$LOCK_FILE" | head -n 1)"

printf '\n%s\n' '== Recorded process group =='
if [[ "$STATE" == 'running' && "$PGID" =~ ^[0-9]+$ && "$PGID" -gt 1 ]]; then
  ps -axo pid,ppid,pgid,stat,etime,command \
    | awk -v target="$PGID" 'NR == 1 || $3 == target { print }'
else
  echo '[INFO] Lock record does not identify a running process group.'
fi

printf '\n%s\n' '== All visible VS Code REH server processes =='
ps -axo pid,ppid,pgid,stat,etime,command \
  | grep -E 'code-server-oss|out/server-main.js|out/bootstrap-fork' \
  | grep -v grep || true

echo
printf '%s\n' 'Read-only inspection complete. This script does not send signals or delete lock files.'
