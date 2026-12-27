#!/usr/bin/env python3
"""Instrument the Tauri Close Folder path from the native menu to WKWebView navigation."""
from __future__ import annotations
import sys
from pathlib import Path

ACTION_MARKER = "TAURI_CLOSE_FOLDER_ACTION_TRACE_V0_0_78"
HOST_ENTRY_MARKER = "TAURI_CLOSE_FOLDER_HOST_ENTRY_TRACE_V0_0_78"
HOST_ROUTE_MARKER = "TAURI_CLOSE_FOLDER_HOST_ROUTE_TRACE_V0_0_78"
ACTION_PATH = Path("src/vs/workbench/browser/actions/workspaceActions.ts")
HOST_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")

ACTION_ANCHOR = (
    "\t\tconst environmentService = accessor.get(IWorkbenchEnvironmentService);\n\n"
    "\t\treturn hostService.openWindow({ forceReuseWindow: true, remoteAuthority: environmentService.remoteAuthority });"
)
ACTION_REPLACEMENT = (
    "\t\tconst environmentService = accessor.get(IWorkbenchEnvironmentService);\n"
    f"\t\t// {ACTION_MARKER}\n"
    "\t\tif ((globalThis as typeof globalThis & { __TAURI__?: unknown }).__TAURI__) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][action] CloseWorkspaceAction.run entered');\n"
    "\t\t}\n"
    "\n"
    "\t\treturn hostService.openWindow({ forceReuseWindow: true, remoteAuthority: environmentService.remoteAuthority });"
)
HOST_ENTRY_ANCHOR = (
    "\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {"
)
HOST_ENTRY_REPLACEMENT = (
    "\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {\n"
    f"\t\t// {HOST_ENTRY_MARKER}\n"
    "\t\tif ((mainWindow as Window & { __TAURI__?: unknown }).__TAURI__) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host-entry] doOpenEmptyWindow entered', { forceReuseWindow: !!options?.forceReuseWindow });\n"
    "\t\t}\n"
)
HOST_ROUTE_ANCHOR = (
    "\t\tif (tauri?.core?.invoke && options?.forceReuseWindow) {\n"
    "\t\t\tawait this.handleExpectedShutdown(ShutdownReason.LOAD);\n"
    "\t\t\tconst targetUrl = buildTauriWorkspaceNavigationUrl(\n"
    "\t\t\t\tnew URL(mainWindow.location.href),\n"
    "\t\t\t\tundefined,\n"
    "\t\t\t\tthis.preservePayload(true /* empty window */, options)\n"
    "\t\t\t);\n"
    "\t\t\tmainWindow.location.href = targetUrl.toString();\n"
    "\t\t\treturn;\n"
    "\t\t}\n"
    "\t\tif (tauri?.core?.invoke && !options?.forceReuseWindow) {"
)
HOST_ROUTE_REPLACEMENT = (
    f"\t\t// {HOST_ROUTE_MARKER}\n"
    "\t\tif (options?.forceReuseWindow && (mainWindow as Window & { __TAURI__?: unknown }).__TAURI__ && !tauri?.core?.invoke) {\n"
    "\t\t\tconsole.error('[Code - OSS Tauri][Close Folder][host] Tauri core.invoke is unavailable');\n"
    "\t\t}\n"
    "\t\tif (tauri?.core?.invoke && options?.forceReuseWindow) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] forceReuseWindow route entered', { href: mainWindow.location.href });\n"
    "\t\t\ttry {\n"
    "\t\t\t\tawait this.handleExpectedShutdown(ShutdownReason.LOAD);\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] expected LOAD shutdown/state flush completed');\n"
    "\t\t\t\tconst targetUrl = buildTauriWorkspaceNavigationUrl(\n"
    "\t\t\t\t\tnew URL(mainWindow.location.href),\n"
    "\t\t\t\t\tundefined,\n"
    "\t\t\t\t\tthis.preservePayload(true /* empty window */, options)\n"
    "\t\t\t\t);\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][host] assigning empty-workspace URL', { href: targetUrl.toString() });\n"
    "\t\t\t\tmainWindow.location.href = targetUrl.toString();\n"
    "\t\t\t} catch (error) {\n"
    "\t\t\t\tconsole.error('[Code - OSS Tauri][Close Folder][host] route failed before navigation', error);\n"
    "\t\t\t\tthrow error;\n"
    "\t\t\t}\n"
    "\t\t\treturn;\n"
    "\t\t}\n"
    "\t\tif (tauri?.core?.invoke && !options?.forceReuseWindow) {"
)

def apply(root: Path, target: Path, marker: str, anchor: str, replacement: str,
          expected: tuple[str, ...]) -> None:
    path = root / target
    if not path.is_file():
        raise SystemExit(f"[FAIL] Trace source missing: {path}")
    source = path.read_text(encoding="utf-8")
    if marker in source:
        missing = [item for item in expected if item not in source]
        if missing:
            raise SystemExit(f"[FAIL] {marker} incomplete: " + "; ".join(missing))
        print(f"[SKIP] {marker}")
        return
    count = source.count(anchor)
    if count != 1:
        raise SystemExit(f"[FAIL] Expected one {marker} anchor; found {count}: {path}")
    path.write_text(source.replace(anchor, replacement, 1), encoding="utf-8")
    print(f"[PASS] Applied {marker}.")

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-close-folder-tracing.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    if not (root / "src/vs/workbench").is_dir():
        raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")
    apply(root, ACTION_PATH, ACTION_MARKER, ACTION_ANCHOR, ACTION_REPLACEMENT,
          ("CloseWorkspaceAction.run entered", "forceReuseWindow: true"))
    apply(root, HOST_PATH, HOST_ENTRY_MARKER, HOST_ENTRY_ANCHOR, HOST_ENTRY_REPLACEMENT,
          ("doOpenEmptyWindow entered", "forceReuseWindow: !!options?.forceReuseWindow"))
    apply(root, HOST_PATH, HOST_ROUTE_MARKER, HOST_ROUTE_ANCHOR, HOST_ROUTE_REPLACEMENT,
          ("forceReuseWindow route entered", "expected LOAD shutdown/state flush completed",
           "assigning empty-workspace URL", "route failed before navigation",
           "tauri.core.invoke<void>('open_new_window'"))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
