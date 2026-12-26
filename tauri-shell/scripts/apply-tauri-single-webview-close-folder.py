#!/usr/bin/env python3
"""Keep empty-workspace and New Window transitions inside Tauri's single WKWebView."""
from __future__ import annotations

import sys
from pathlib import Path

WORKBENCH_MARKER = "TAURI_SINGLE_WEBVIEW_CLOSE_FOLDER_V0_0_59"
WORKBENCH_RELATIVE_PATH = Path("src/vs/code/browser/workbench/workbench.ts")
WORKBENCH_ORIGINAL = "\t\tif (targetHref) {\n\t\t\tif (options?.reuse) {"
WORKBENCH_REPLACEMENT = (
    "\t\tif (targetHref) {\n"
    f"\t\t\t// {WORKBENCH_MARKER}\n"
    "\t\t\t// Tauri owns one WKWebView. Empty-workspace transitions must\n"
    "\t\t\t// replace the active document instead of requesting a popup.\n"
    "\t\t\tif (!workspace && (mainWindow as Window & { __TAURI__?: unknown }).__TAURI__) {\n"
    "\t\t\t\tmainWindow.location.href = targetHref;\n"
    "\t\t\t\treturn true;\n"
    "\t\t\t}\n"
    "\t\t\tif (options?.reuse) {"
)

HOST_SERVICE_MARKER = "TAURI_SINGLE_WEBVIEW_EMPTY_WINDOW_V0_0_73"
HOST_SERVICE_RELATIVE_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")
HOST_SERVICE_ORIGINAL = (
    "\t\treturn this.doOpen(undefined, {\n"
    "\t\t\treuse: options?.forceReuseWindow,"
)
HOST_SERVICE_REPLACEMENT = (
    f"\t\t// {HOST_SERVICE_MARKER}\n"
    "\t\t// An empty Tauri window is represented by the current WKWebView. Mark\n"
    "\t\t// it as a reuse so BrowserHostService completes its expected shutdown\n"
    "\t\t// lifecycle before WorkspaceProvider navigates to ew=true.\n"
    "\t\treturn this.doOpen(undefined, {\n"
    "\t\t\treuse: !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__ || options?.forceReuseWindow,"
)


def patch_file(root: Path, relative: Path, marker: str, original: str, replacement: str,
               required: tuple[str, ...], label: str) -> None:
    target = root / relative
    if not target.is_file():
        raise SystemExit(f"[FAIL] {label} source not found: {target}")
    source = target.read_text(encoding="utf-8")
    if marker in source:
        print(f"[SKIP] {marker} is already applied.")
        return
    missing = [value for value in required if value not in source]
    if missing:
        raise SystemExit(f"[FAIL] {label} prerequisites changed: " + "; ".join(missing))
    occurrences = source.count(original)
    if occurrences != 1:
        raise SystemExit(f"[FAIL] Expected one {label} anchor; found {occurrences}: {target}")
    target.write_text(source.replace(original, replacement, 1), encoding="utf-8")
    print(f"[PASS] Applied {marker} to {relative}.")


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-single-webview-close-folder.py <vscode-checkout>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1]).resolve()
    if not (root / "src/vs/workbench").is_dir():
        raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")

    patch_file(
        root,
        WORKBENCH_RELATIVE_PATH,
        WORKBENCH_MARKER,
        WORKBENCH_ORIGINAL,
        WORKBENCH_REPLACEMENT,
        (
            "buildTauriWorkspaceNavigationUrl",
            "(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__",
            "private createTargetUrl(workspace: IWorkspace",
        ),
        "WorkspaceProvider single-WebView route",
    )
    patch_file(
        root,
        HOST_SERVICE_RELATIVE_PATH,
        HOST_SERVICE_MARKER,
        HOST_SERVICE_ORIGINAL,
        HOST_SERVICE_REPLACEMENT,
        (
            "private async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions)",
            "this.handleExpectedShutdown(ShutdownReason.LOAD)",
            "mainWindow, isAuxiliaryWindow",
        ),
        "BrowserHostService empty-window lifecycle",
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
