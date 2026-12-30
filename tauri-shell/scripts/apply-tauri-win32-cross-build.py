#!/usr/bin/env python3
"""Make the upstream Windows PE version-resource rewrite optional for macOS cross-builds.

The upstream task strips Authenticode data and rewrites VERSIONINFO fields using
rcedit. Those fields are descriptive metadata, not runtime inputs. A macOS
cross-build retains the original PE resources and signatures instead of needing
Wine. Native Windows builds keep the upstream task enabled by default.
"""
from __future__ import annotations

from pathlib import Path
import sys

MARKER = "TAURI_WIN32_CROSS_BUILD_SKIP_RESOURCE_PATCH_V0_0_139"
OLD = (
    "\t\t\tif (platform === 'win32') {\n"
    "\t\t\t\tpackageTasks.push(patchWin32DependenciesTask(destinationFolderName));\n"
    "\t\t\t}"
)
NEW = (
    f"\t\t\t// {MARKER}\n"
    "\t\t\tif (platform === 'win32' && process.env['VSCODE_TAURI_SKIP_WIN32_RESOURCE_PATCH'] !== '1') {{\n"
    "\t\t\t\tpackageTasks.push(patchWin32DependenciesTask(destinationFolderName));\n"
    "\t\t\t}}"
)

def main() -> int:
    if len(sys.argv) > 2:
        print("usage: apply-tauri-win32-cross-build.py [repository-root]", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve() if len(sys.argv) == 2 else Path.cwd()
    target = root / "build" / "gulpfile.reh.ts"
    if not target.is_file():
        print(f"[FAIL] Required upstream REH Gulp file is missing: {target}", file=sys.stderr)
        return 1

    content = target.read_text(encoding="utf-8")
    if MARKER in content:
        if NEW not in content:
            print("[FAIL] Existing Tauri Win32 cross-build marker has unexpected contents.", file=sys.stderr)
            return 1
        print("[PASS] Windows PE metadata patch is already optional for macOS cross-builds.")
        return 0

    if content.count(OLD) != 1:
        print(f"[FAIL] Expected one Windows resource patch task anchor, found {content.count(OLD)}.", file=sys.stderr)
        return 1

    target.write_text(content.replace(OLD, NEW, 1), encoding="utf-8")
    print("[PASS] Made the non-runtime Windows PE VERSIONINFO rewrite optional for macOS cross-builds.")
    print("[INFO] The Windows target package retains vendor PE metadata and signatures.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
