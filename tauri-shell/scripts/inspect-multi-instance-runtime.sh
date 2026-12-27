#!/usr/bin/env bash
set -euo pipefail

APP_DATA="\${VSCODE_TAURI_APP_DATA:-$HOME/Library/Application Support/com.kadirnacar.code-tauri}"
RUNTIME_LOCK="$APP_DATA/runtime.lock"
PORT_FILE="$APP_DATA/server-port"
TOKEN_FILE="$APP_DATA/connection-token"

printf '%s\n' '== Shared Tauri multi-instance runtime snapshot =='
printf 'Application data: %s\n' "$APP_DATA"
if [[ ! -d "$APP_DATA" ]]; then
  echo '[INFO] Application data directory does not exist; no running shared runtime can be inspected.'
  exit 0
fi

printf '\n%s\n' '== Window leases (read-only lock probes) =='
python3 - "$APP_DATA" <<'PY'
import fcntl
import os
from pathlib import Path
import sys

root = Path(sys.argv[1])
leases = [("primary", root / "window.lock")]
instances = root / "instances"
if instances.is_dir():
    for directory in sorted(instances.iterdir()):
        if directory.is_dir():
            leases.append((directory.name, directory / "window.lock"))

def inspect(path: Path) -> str:
    if not path.exists():
        return "MISSING"
    try:
        fd = os.open(path, os.O_RDWR)
    except OSError as error:
        return f"UNREADABLE({error.__class__.__name__})"
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return "ACTIVE"
        except OSError as error:
            return f"ERROR({error.__class__.__name__})"
        else:
            fcntl.flock(fd, fcntl.LOCK_UN)
            return "FREE"
    finally:
        os.close(fd)

active = 0
for instance_id, path in leases:
    state = inspect(path)
    active += state == "ACTIVE"
    print(f"{instance_id}: {state}  [{path}]")
print(f"Active window leases: {active}")
print("Lease status is inferred from the kernel flock; this probe does not retain or alter a lock.")
PY

printf '\n%s\n' '== Shared REH ownership record =='
if [[ -f "$RUNTIME_LOCK" ]]; then
  STATE="$(sed -n 's/^state=//p' "$RUNTIME_LOCK" | head -n 1)"
  PID="$(sed -n 's/^pid=//p' "$RUNTIME_LOCK" | head -n 1)"
  PGID="$(sed -n 's/^pgid=//p' "$RUNTIME_LOCK" | head -n 1)"
  SESSION="$(sed -n 's/^session=//p' "$RUNTIME_LOCK" | head -n 1)"
  EXECUTABLE="$(sed -n 's/^server_executable=//p' "$RUNTIME_LOCK" | head -n 1)"
  printf 'state=%s\npid=%s\npgid=%s\nsession=%s\nserver_executable=%s\n' \
    "\${STATE:-unknown}" "\${PID:-unknown}" "\${PGID:-unknown}" "\${SESSION:-unknown}" "\${EXECUTABLE:-unknown}"
  python3 - "$RUNTIME_LOCK" <<'PY'
import fcntl
import os
from pathlib import Path
import sys

path = Path(sys.argv[1])
try:
    fd = os.open(path, os.O_RDWR)
except OSError as error:
    print(f"runtime.lock kernel lock: UNREADABLE ({error})")
else:
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print("runtime.lock kernel lock: HELD")
        else:
            print("runtime.lock kernel lock: FREE")
            fcntl.flock(fd, fcntl.LOCK_UN)
    finally:
        os.close(fd)
PY
else
  echo '[INFO] runtime.lock is missing.'
  STATE=''
  PID=''
  PGID=''
fi

PORT=''
if [[ -f "$PORT_FILE" ]]; then
  PORT="$(tr -d '[:space:]' < "$PORT_FILE")"
fi
printf '\n%s\n' '== Shared Workbench origin and token identity =='
if [[ "$PORT" =~ ^[0-9]+$ ]] && [[ "$PORT" -gt 0 ]] && [[ "$PORT" -le 65535 ]]; then
  printf 'shared_origin=http://127.0.0.1:%s/\n' "$PORT"
  if command -v lsof >/dev/null 2>&1; then
    echo 'Listener(s) on the shared port:'
    lsof -nP -iTCP:"$PORT" -sTCP:LISTEN 2>/dev/null || echo '[INFO] No TCP listener found on the persisted port.'
  else
    echo '[INFO] lsof is unavailable; listener inspection skipped.'
  fi
else
  printf 'server-port: missing or invalid (%s)\n' "\${PORT:-empty}"
fi

printf 'connection-token-file=%s\n' "$TOKEN_FILE"
if [[ -s "$TOKEN_FILE" ]]; then
  TOKEN_HASH="$(shasum -a 256 "$TOKEN_FILE" | awk '{print $1}')"
  printf 'connection-token-sha256=%s\n' "$TOKEN_HASH"
else
  echo 'connection-token-sha256=MISSING'
fi
echo '[INFO] The token value is never displayed.'

printf '\n%s\n' '== Recorded REH process group =='
if [[ "\${STATE:-}" == 'running' && "\${PGID:-}" =~ ^[0-9]+$ && "\${PGID:-0}" -gt 1 ]]; then
  ps -axo pid,ppid,pgid,stat,etime,command \
    | awk -v target="$PGID" 'NR == 1 || $3 == target { print }'
else
  echo '[INFO] runtime.lock does not identify a running process group.'
fi

printf '\n%s\n' '== Visible REH server processes =='
ps -axo pid,ppid,pgid,stat,etime,command \
  | grep -E 'code-server-oss|out/server-main.js|out/bootstrap-fork' \
  | grep -v grep || true

printf '\n%s\n' '== Visible Tauri application processes =='
ps -axo pid,ppid,pgid,stat,etime,command \
  | grep -E 'code-tauri|code-oss-tauri|Code - OSS Tauri' \
  | grep -v grep || true

printf '\n%s\n' 'Read-only snapshot complete. No processes are signalled and no files or locks are modified.'
