#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ICON_DIR="$SCRIPT_DIR/../src-tauri/icons"

if [[ ! -d "$ICON_DIR" ]]; then
  printf '[FAIL] Tauri icon directory is missing: %s\n' "$ICON_DIR" >&2
  printf 'Run ./tauri-shell/scripts/prepare-icons.sh from the VS Code checkout root.\n' >&2
  exit 1
fi

python3 - "$ICON_DIR" <<'PY'
from pathlib import Path
import struct
import sys

root = Path(sys.argv[1])
expected = {
    "32x32.png": (32, 32),
    "128x128.png": (128, 128),
    "128x128@2x.png": (256, 256),
}
signature = b"\x89PNG\r\n\x1a\n"
errors = []
for name, size in expected.items():
    path = root / name
    if not path.is_file():
        errors.append(f"Missing: {path}")
        continue
    data = path.read_bytes()
    if len(data) < 33 or data[:8] != signature or data[12:16] != b"IHDR":
        errors.append(f"Invalid PNG/IHDR: {path}")
        continue
    width, height = struct.unpack(">II", data[16:24])
    bit_depth = data[24]
    color_type = data[25]
    if (width, height) != size:
        errors.append(f"{name}: expected {size[0]}x{size[1]}, got {width}x{height}")
    if bit_depth != 8 or color_type != 6:
        errors.append(
            f"{name}: expected 8-bit RGBA (PNG color type 6), "
            f"got bit_depth={bit_depth}, color_type={color_type}"
        )
    else:
        print(f"[PASS] {name}: {width}x{height}, 8-bit RGBA")

if errors:
    for error in errors:
        print(f"[FAIL] {error}", file=sys.stderr)
    raise SystemExit(1)
print("All Tauri PNG icons are valid 8-bit RGBA images.")
PY
