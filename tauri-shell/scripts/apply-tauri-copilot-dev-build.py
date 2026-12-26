#!/usr/bin/env python3
"""Bundle Copilot's dev-only helper packages in local Tauri REH builds."""
from __future__ import annotations
import sys
from pathlib import Path

MARKER = "TAURI_COPILOT_DEV_BUILD_V0_0_67"
RELATIVE_PATH = Path("build/lib/extensions.ts")
ORIGINAL = "\t'copilot': { script: '.esbuild.mts', args: ['--sourcemaps', '--shipped-bundles-only'], typeCheckAfterBuild: true },"
REPLACEMENT = (
    "\t// " + MARKER + ": keep local buildType=dev consistent with its runtime helper modules.\n"
    "\t'copilot': { script: '.esbuild.mts', args: [\n"
    "\t\t'--sourcemaps', '--shipped-bundles-only',\n"
    "\t\t...(process.env.VSCODE_TAURI_LOCAL_BUILD === '1' ? ['--dev'] : [])\n"
    "\t], typeCheckAfterBuild: true },"
)

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-copilot-dev-build.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    target = root / RELATIVE_PATH
    if not target.is_file():
        print(f"[FAIL] Copilot Gulp extension build source not found: {target}", file=sys.stderr)
        return 1
    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0
    count = source.count(ORIGINAL)
    if count != 1:
        print(f"[FAIL] Expected one Copilot esbuild argument anchor in {RELATIVE_PATH}; found {count}.", file=sys.stderr)
        return 1
    target.write_text(source.replace(ORIGINAL, REPLACEMENT, 1), encoding="utf-8")
    print(f"[PASS] Applied {MARKER}; local Copilot builds can bundle source-map-support and dotenv.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
