#!/usr/bin/env python3
"""Route Tauri Close Folder directly to the active WKWebView's empty-workspace URL."""
from __future__ import annotations

import sys
from pathlib import Path

MARKER = "TAURI_CLOSE_FOLDER_DIRECT_HOST_ROUTE_V0_0_77"
NEW_WINDOW_MARKER = "TAURI_MULTI_INSTANCE_NEW_WINDOW_V0_0_74"
RELATIVE_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")
NAVIGATION_PATH = Path("src/vs/workbench/services/host/browser/tauriWorkspaceNavigation.ts")
IMPORT_STATEMENT = "import { buildTauriWorkspaceNavigationUrl } from './tauriWorkspaceNavigation.js';"
IMPORT_ANCHOR = "import { showBrowserToast } from './toasts.js';"
ROUTE_ANCHOR = "\t\tif (tauri?.core?.invoke && !options?.forceReuseWindow) {"
ROUTE_START = "\t\tif (tauri?.core?.invoke && options?.forceReuseWindow) {"
ROUTE_END = ROUTE_ANCHOR
DIRECT_ROUTE_BODY = (
    "\t\tif (tauri?.core?.invoke && options?.forceReuseWindow) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] forceReuseWindow route entered', { href: mainWindow.location.href });\n"
    "\t\t\ttry {\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] parsing current workspace URL');\n"
    "\t\t\t\tconst currentUrl = new URL(mainWindow.location.href);\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] preserving empty-window payload');\n"
    "\t\t\t\tconst payload = this.preservePayload(true /* empty window */, options);\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] building empty-workspace URL', { hasPayload: !!payload });\n"
    "\t\t\t\tconst targetUrl = buildTauriWorkspaceNavigationUrl(currentUrl, undefined, payload);\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] assigning empty-workspace URL', { href: targetUrl.toString() });\n"
    "\t\t\t\tmainWindow.location.href = targetUrl.toString();\n"
    "\t\t\t} catch (error) {\n"
    "\t\t\t\tconsole.error('[Code - OSS Tauri][Close Folder][host] direct navigation failed before URL assignment', error);\n"
    "\t\t\t\tthrow error;\n"
    "\t\t\t}\n"
    "\t\t\treturn;\n"
    "\t\t}\n"
)
ROUTE_REPLACEMENT = (
    f"\t\t// {MARKER}\n"
    "\t\t// TAURI_CLOSE_FOLDER_HOST_ROUTE_TRACE_V0_0_78\n"
    "\t\t// File -> Close Folder is the force-reuse empty-window request.\n"
    "\t\t// Replace the active WKWebView directly; do not await the shutdown storage flush.\n"
    "\t\t// The token-preserving URL helper retains the current REH origin and connection token.\n"
    + DIRECT_ROUTE_BODY
    + ROUTE_ANCHOR
)

REQUIRED = (
    NEW_WINDOW_MARKER,
    "private async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions)",
    "options?.forceReuseWindow",
    "buildTauriWorkspaceNavigationUrl(",
)


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-close-folder-host-route.py <vscode-checkout>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1]).resolve()
    if not (root / "src/vs/workbench").is_dir():
        raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")

    target = root / RELATIVE_PATH
    navigation = root / NAVIGATION_PATH
    if not target.is_file():
        raise SystemExit(f"[FAIL] BrowserHostService source not found: {target}")
    if not navigation.is_file():
        raise SystemExit(f"[FAIL] Tauri workspace navigation helper not found: {navigation}")

    source = target.read_text(encoding="utf-8")
    missing = [value for value in REQUIRED if value not in source]
    if missing:
        raise SystemExit("[FAIL] BrowserHostService prerequisites changed: " + "; ".join(missing))

    if MARKER in source:
        start_count = source.count(ROUTE_START)
        end_count = source.count(ROUTE_END)
        if start_count != 1 or end_count != 1:
            raise SystemExit(
                f"[FAIL] {MARKER} exists but the force-reuse route boundaries are ambiguous: "
                f"start={start_count}, end={end_count}"
            )
        route_start = source.index(ROUTE_START)
        route_end = source.index(ROUTE_END, route_start)
        if route_end <= route_start:
            raise SystemExit(f"[FAIL] {MARKER} has an invalid force-reuse route boundary.")

        existing_route = source[route_start:route_end]
        if "await this.handleExpectedShutdown(ShutdownReason.LOAD)" in existing_route:
            # Migrate old marker-tagged source. The marker alone is not proof that
            # the direct-navigation implementation is present.
            source = source[:route_start] + DIRECT_ROUTE_BODY + source[route_end:]
            source = source.replace(
                "\t\t// Complete the normal expected-load shutdown, then navigate this\n"
                "\t\t// WKWebView directly; do not depend on WorkspaceProvider's cached\n"
                "\t\t// initial URL workspace to decide whether the transition is needed.",
                "\t\t// Replace the active WKWebView directly; do not await the shutdown storage flush.\n"
                "\t\t// The token-preserving URL helper retains the current REH origin and connection token.",
                1,
            )
            target.write_text(source, encoding="utf-8")
            print(f"[PASS] Migrated legacy {MARKER} route; removed the awaited LOAD storage flush.")
        else:
            expected = (
                "console.info('[Code - OSS Tauri][Close Folder][host] parsing current workspace URL')",
                "console.info('[Code - OSS Tauri][Close Folder][host] preserving empty-window payload')",
                "buildTauriWorkspaceNavigationUrl(currentUrl, undefined, payload)",
                "mainWindow.location.href = targetUrl.toString();",
                "direct navigation failed before URL assignment",
            )
            absent = [value for value in expected if value not in existing_route]
            if absent:
                raise SystemExit(
                    f"[FAIL] {MARKER} exists but its direct-navigation implementation is incomplete: "
                    + "; ".join(absent)
                )
            print(f"[SKIP] {MARKER} direct-navigation implementation is already applied.")
        return 0

    if IMPORT_STATEMENT not in source:
        import_occurrences = source.count(IMPORT_ANCHOR)
        if import_occurrences != 1:
            raise SystemExit(f"[FAIL] Expected one BrowserHostService import anchor; found {import_occurrences}: {target}")
        source = source.replace(IMPORT_ANCHOR, IMPORT_ANCHOR + "\n" + IMPORT_STATEMENT, 1)

    occurrences = source.count(ROUTE_ANCHOR)
    if occurrences != 1:
        raise SystemExit(f"[FAIL] Expected one Tauri New Window route anchor; found {occurrences}: {target}")

    source = source.replace(ROUTE_ANCHOR, ROUTE_REPLACEMENT, 1)
    target.write_text(source, encoding="utf-8")
    print(f"[PASS] Applied {MARKER} to {RELATIVE_PATH}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
