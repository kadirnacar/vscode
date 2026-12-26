#!/usr/bin/env python3
"""Guard Workbench extension-host deltas against duplicate IDs in one event batch."""
from __future__ import annotations
import sys
from pathlib import Path

MARKER = "TAURI_EXTENSION_DELTA_DEDUP_V0_0_67"
RELATIVE_PATH = Path("src/vs/workbench/services/extensions/common/abstractExtensionService.ts")
ORIGINAL = (
    "\t\tconst toAdd: IExtensionDescription[] = [];\n"
    "\t\tfor (let i = 0, len = _toAdd.length; i < len; i++) {\n"
    "\t\t\tconst extension = _toAdd[i];\n"
    "\n"
    "\t\t\tconst extensionDescription = toExtensionDescription(extension, false);\n"
    "\t\t\tif (!extensionDescription) {\n"
    "\t\t\t\t// could not scan extension...\n"
    "\t\t\t\tcontinue;\n"
    "\t\t\t}\n"
    "\n"
    "\t\t\tif (!this._canAddExtension(extensionDescription, toRemove)) {\n"
    "\t\t\t\tcontinue;\n"
    "\t\t\t}\n"
    "\n"
    "\t\t\ttoAdd.push(extensionDescription);\n"
    "\t\t}\n"
)
REPLACEMENT = (
    "\t\tconst toAdd: IExtensionDescription[] = [];\n"
    "\t\t// " + MARKER + ": a dynamic event batch may contain the same extension ID more than once.\n"
    "\t\tconst addedExtensionLocations = new Map<string, string>();\n"
    "\t\tfor (let i = 0, len = _toAdd.length; i < len; i++) {\n"
    "\t\t\tconst extension = _toAdd[i];\n"
    "\n"
    "\t\t\tconst extensionDescription = toExtensionDescription(extension, false);\n"
    "\t\t\tif (!extensionDescription) {\n"
    "\t\t\t\t// could not scan extension...\n"
    "\t\t\t\tcontinue;\n"
    "\t\t\t}\n"
    "\n"
    "\t\t\tif (!this._canAddExtension(extensionDescription, toRemove)) {\n"
    "\t\t\t\tcontinue;\n"
    "\t\t\t}\n"
    "\n"
    "\t\t\tconst extensionId = extensionDescription.identifier.id.toLowerCase();\n"
    "\t\t\tconst firstLocation = addedExtensionLocations.get(extensionId);\n"
    "\t\t\tif (firstLocation) {\n"
    "\t\t\t\tthis._logService.warn(\n"
    "\t\t\t\t\t\"Ignoring duplicate extension '\" + extensionDescription.identifier.id\n"
    "\t\t\t\t\t+ \"' in one extension delta batch. First location: \" + firstLocation\n"
    "\t\t\t\t\t+ \"; duplicate location: \" + extensionDescription.extensionLocation.toString() + \".\"\n"
    "\t\t\t\t);\n"
    "\t\t\t\tcontinue;\n"
    "\t\t\t}\n"
    "\t\t\taddedExtensionLocations.set(extensionId, extensionDescription.extensionLocation.toString());\n"
    "\t\t\ttoAdd.push(extensionDescription);\n"
    "\t\t}\n"
)

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-extension-delta-dedup.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    target = root / RELATIVE_PATH
    if not target.is_file():
        print(f"[FAIL] Extension service source not found: {target}", file=sys.stderr)
        return 1
    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0
    count = source.count(ORIGINAL)
    if count != 1:
        print(f"[FAIL] Expected one dynamic extension-delta anchor in {RELATIVE_PATH}; found {count}.", file=sys.stderr)
        return 1
    target.write_text(source.replace(ORIGINAL, REPLACEMENT, 1), encoding="utf-8")
    print(f"[PASS] Applied {MARKER}; duplicate IDs are skipped with path diagnostics.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
