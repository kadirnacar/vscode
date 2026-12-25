#!/usr/bin/env python3
"""Apply the MenuRegistry-driven native menubar bridge to a VS Code checkout."""
from __future__ import annotations
from pathlib import Path
import sys

ROOT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
SHELL_ROOT = Path(__file__).resolve().parents[1]
SOURCE = SHELL_ROOT / "workbench" / "tauriNativeMenu.ts"
TARGET = ROOT / "src/vs/workbench/browser/tauriNativeMenu.ts"
ENTRY = ROOT / "src/vs/workbench/workbench.web.main.ts"
MARKER = "TAURI_NATIVE_MENUBAR_V0_0_19"
IMPORT = "import './browser/tauriNativeMenu.js';"

if not (ROOT / "src/vs/workbench").is_dir():
    raise SystemExit(f"[FAIL] Not a VS Code checkout: {ROOT}")
if not SOURCE.is_file():
    raise SystemExit(f"[FAIL] Native menubar bridge source is missing: {SOURCE}")
if not ENTRY.is_file():
    raise SystemExit(f"[FAIL] Required web Workbench entry point is missing: {ENTRY}")

source_text = SOURCE.read_text(encoding="utf-8")
entry_text = ENTRY.read_text(encoding="utf-8")
if MARKER not in source_text:
    raise SystemExit("[FAIL] Native menubar bridge marker is missing from package source.")

TARGET.parent.mkdir(parents=True, exist_ok=True)

if TARGET.is_file():
    current = TARGET.read_text(encoding="utf-8")
    if MARKER not in current:
        raise SystemExit(f"[FAIL] Refusing to overwrite an unrelated file: {TARGET}")
    if current != source_text:
        TARGET.write_text(source_text, encoding="utf-8")
else:
    TARGET.write_text(source_text, encoding="utf-8")

if IMPORT not in entry_text:
    anchor = "import './services/url/browser/urlService.js';"
    if entry_text.count(anchor) != 1:
        raise SystemExit(f"[FAIL] Expected one Workbench import anchor, found {entry_text.count(anchor)}")
    entry_text = entry_text.replace(anchor, anchor + "\n" + IMPORT, 1)
    ENTRY.write_text(entry_text, encoding="utf-8")

print("[PASS] MenuRegistry-driven native menubar bridge applied to VS Code web Workbench.")
print("[INFO] Native menus mirror resolved MenuRegistry contributions and dispatch MenuItemAction.run().")
