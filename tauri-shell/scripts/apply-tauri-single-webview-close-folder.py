#!/usr/bin/env python3
"""Keep Close Folder in the active WKWebView; New Window launches another Tauri process."""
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
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
