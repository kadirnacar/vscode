#!/usr/bin/env python3
"""Route Tauri Close Folder/empty-workspace operations into the single WKWebView."""
from __future__ import annotations
import sys
from pathlib import Path

MARKER = "TAURI_SINGLE_WEBVIEW_CLOSE_FOLDER_V0_0_59"
RELATIVE_PATH = Path("src/vs/code/browser/workbench/workbench.ts")
ORIGINAL = "\t\tif (targetHref) {\n\t\t\tif (options?.reuse) {"
REPLACEMENT = (
    "\t\tif (targetHref) {\n"
    f"\t\t\t// {MARKER}\n"
    "\t\t\t// A Tauri shell has one WKWebView: an empty-workspace transition must\n"
    "\t\t\t// replace this document instead of asking WebKit to open a new window.\n"
    "\t\t\tif (!workspace && (mainWindow as Window & { __TAURI__?: unknown }).__TAURI__) {\n"
    "\t\t\t\tmainWindow.location.href = targetHref;\n"
    "\t\t\t\treturn true;\n"
    "\t\t\t}\n"
    "\t\t\tif (options?.reuse) {"
)

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-single-webview-close-folder.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    target = root / RELATIVE_PATH
    if not target.is_file():
        print(f"[FAIL] Tauri workspace provider source not found: {target}", file=sys.stderr)
        return 1
    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0
    required = (
        "buildTauriWorkspaceNavigationUrl",
        "(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__",
        "private createTargetUrl(workspace: IWorkspace",
    )
    missing = [value for value in required if value not in source]
    if missing:
        print("[FAIL] Tauri workspace source prerequisites changed: " + "; ".join(missing), file=sys.stderr)
        return 1
    occurrences = source.count(ORIGINAL)
    if occurrences != 1:
        print(f"[FAIL] Expected one WorkspaceProvider.open navigation anchor; found {occurrences}.", file=sys.stderr)
        return 1
    target.write_text(source.replace(ORIGINAL, REPLACEMENT, 1), encoding="utf-8")
    print(f"[PASS] Applied {MARKER} to WorkspaceProvider.open().")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
