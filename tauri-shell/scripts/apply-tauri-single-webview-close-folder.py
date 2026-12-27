#!/usr/bin/env python3
"""Keep Close Folder in the active WKWebView; New Window launches another Tauri process."""
from __future__ import annotations

import sys
from pathlib import Path

WORKBENCH_MARKER = "TAURI_SINGLE_WEBVIEW_CLOSE_FOLDER_V0_0_59"
STALE_WORKSPACE_GUARD_MARKER = "TAURI_CLOSE_FOLDER_STALE_INITIAL_WORKSPACE_GUARD_V0_0_76"
EARLY_RETURN_ORIGINAL = "\t\tif (options?.reuse && !options.payload && this.isSame(this.workspace, workspace)) {"
EARLY_RETURN_REPLACEMENT = (
    f"\t\t// {STALE_WORKSPACE_GUARD_MARKER}\n"
    "\t\t// WorkspaceProvider.workspace is the initial URL workspace. It does not\n"
    "\t\t// track later in-WebView folder changes, so it cannot short-circuit a\n"
    "\t\t// Tauri transition back to the empty workspace.\n"
    "\t\tconst isTauriWorkspaceNavigation = !!(mainWindow as Window & { __TAURI__?: unknown }).__TAURI__;\n"
    "\t\tif (options?.reuse && !options.payload && this.isSame(this.workspace, workspace) && (!isTauriWorkspaceNavigation || !!workspace)) {"
)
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
        expected = (
            "if (!workspace && (mainWindow as Window & { __TAURI__?: unknown }).__TAURI__)"
            if marker == WORKBENCH_MARKER else ""
        )
        if expected and expected not in source:
            raise SystemExit(f"[FAIL] {label} marker exists but its implementation is incomplete: {target}")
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

    target = root / WORKBENCH_RELATIVE_PATH
    source = target.read_text(encoding="utf-8")
    if STALE_WORKSPACE_GUARD_MARKER in source:
        if "(!isTauriWorkspaceNavigation || !!workspace)" not in source:
            raise SystemExit(f"[FAIL] {STALE_WORKSPACE_GUARD_MARKER} exists but the early-return guard is incomplete: {target}")
        print(f"[SKIP] {STALE_WORKSPACE_GUARD_MARKER} is already applied.")
    else:
        missing = [
            value for value in (
                "async open(workspace: IWorkspace",
                "this.isSame(this.workspace, workspace)",
                "this.createTargetUrl(workspace, options)",
            ) if value not in source
        ]
        if missing:
            raise SystemExit("[FAIL] Close Folder empty-workspace guard prerequisites changed: " + "; ".join(missing))
        occurrences = source.count(EARLY_RETURN_ORIGINAL)
        if occurrences != 1:
            raise SystemExit(f"[FAIL] Expected one stale initial-workspace early-return anchor; found {occurrences}: {target}")
        source = source.replace(EARLY_RETURN_ORIGINAL, EARLY_RETURN_REPLACEMENT, 1)
        target.write_text(source, encoding="utf-8")
        print(f"[PASS] Applied {STALE_WORKSPACE_GUARD_MARKER} to {WORKBENCH_RELATIVE_PATH}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
