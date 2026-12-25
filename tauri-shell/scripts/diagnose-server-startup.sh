#!/usr/bin/env bash
set -euo pipefail

APP_DATA="${VSCODE_TAURI_APP_DATA:-$HOME/Library/Application Support/com.kadirnacar.code-tauri}"
LOG_ROOT="$APP_DATA/logs"

if [[ ! -d "$LOG_ROOT" ]]; then
  echo "[FAIL] Server log directory not found: $LOG_ROOT" >&2
  exit 1
fi

if [[ -f "$LOG_ROOT/latest-session.txt" ]]; then
  SESSION_ID="$(tr -d '\r\n' < "$LOG_ROOT/latest-session.txt")"
  SESSION_DIR="$LOG_ROOT/sessions/$SESSION_ID"
else
  SESSION_DIR="$LOG_ROOT"
fi

echo "== App data =="
echo "$APP_DATA"
echo
echo "== Latest startup session =="
echo "$SESSION_DIR"

echo
echo "== Runtime lock ownership record =="
if [[ -f "$APP_DATA/runtime.lock" ]]; then
  cat "$APP_DATA/runtime.lock"
else
  echo "[INFO] No runtime.lock exists yet (overlay v0.0.11 has not started)."
fi

for stream in stdout stderr; do
  log="$SESSION_DIR/server-$stream.log"
  echo
  # macOS ships Bash 3.2, which lacks Bash 4 uppercase parameter expansion.
  # uppercase parameter expansion. Use a portable case statement instead.
  case "$stream" in
    stdout) stream_label="STDOUT" ;;
    stderr) stream_label="STDERR" ;;
    *) stream_label="$stream" ;;
  esac
  echo "== SERVER $stream_label =="
  if [[ -f "$log" ]]; then
    tail -n 160 "$log"
  else
    echo "[WARN] Log not found: $log"
  fi
done

echo
echo "== Owned server-related processes =="
ps -axo pid,ppid,pgid,sess,stat,etime,command \
  | grep -E 'code-server-oss|out/server-main.js|out/bootstrap-fork' \
  | grep -v grep || true

echo
echo "== Listening loopback ports (lsof) =="
if command -v lsof >/dev/null 2>&1; then
  lsof -nP -iTCP -sTCP:LISTEN 2>/dev/null \
    | grep -E 'code-server|server-main|node' || true
else
  echo "lsof is not installed"
fi
