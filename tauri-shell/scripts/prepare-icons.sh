#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SHELL_ROOT="$(cd "$SCRIPT_DIR/.." && pwd)"
ICON_DIR="$SHELL_ROOT/src-tauri/icons"

REQUIRED_ICONS=(
  "32x32.png"
  "128x128.png"
  "128x128@2x.png"
  "icon.icns"
  "icon.ico"
)

missing=0
for icon in "${REQUIRED_ICONS[@]}"; do
  if [[ ! -s "$ICON_DIR/$icon" ]]; then
    missing=1
    break
  fi
done

if [[ "$missing" == "1" ]]; then
  command -v cargo >/dev/null 2>&1 || {
    echo "[FAIL] cargo is required to generate the Tauri icon set." >&2
    exit 1
  }
  printf '[INFO] Generating missing Tauri icons from ui/icon.svg...\n'
  (cd "$SHELL_ROOT" && cargo tauri icon ui/icon.svg)
fi

for icon in "${REQUIRED_ICONS[@]}"; do
  if [[ ! -s "$ICON_DIR/$icon" ]]; then
    echo "[FAIL] Tauri icon generation did not produce $ICON_DIR/$icon" >&2
    exit 1
  fi
done

"$SCRIPT_DIR/validate-icons.sh"
for icon in icon.icns icon.ico; do
  [[ -s "$ICON_DIR/$icon" ]] || {
    echo "[FAIL] Required Tauri bundle icon is missing or empty: $ICON_DIR/$icon" >&2
    exit 1
  }
  printf '[PASS] %s present\n' "$icon"
done
