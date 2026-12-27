#!/usr/bin/env python3
"""Trace the Tauri Close Folder action, host route and expected-shutdown storage flush."""
from __future__ import annotations
import sys
from pathlib import Path

ACTION_MARKER = "TAURI_CLOSE_FOLDER_ACTION_TRACE_V0_0_78"
HOST_ENTRY_MARKER = "TAURI_CLOSE_FOLDER_HOST_ENTRY_TRACE_V0_0_78"
HOST_ROUTE_MARKER = "TAURI_CLOSE_FOLDER_HOST_ROUTE_TRACE_V0_0_78"
LIFECYCLE_MARKER = "TAURI_CLOSE_FOLDER_LIFECYCLE_TRACE_V0_0_79"
STORAGE_EVENT_MARKER = "TAURI_CLOSE_FOLDER_STORAGE_EVENT_TRACE_V0_0_79"
STORAGE_SCOPE_MARKER = "TAURI_CLOSE_FOLDER_STORAGE_SCOPE_TRACE_V0_0_79"

ACTION_PATH = Path("src/vs/workbench/browser/actions/workspaceActions.ts")
HOST_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")
LIFECYCLE_PATH = Path("src/vs/workbench/services/lifecycle/browser/lifecycleService.ts")
STORAGE_PATH = Path("src/vs/platform/storage/common/storage.ts")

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

HOST_ENTRY_ANCHOR = "\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {"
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

LIFECYCLE_ANCHOR = "\t\t\treturn this.storageService.flush(WillSaveStateReason.SHUTDOWN);"
LIFECYCLE_REPLACEMENT = (
    "\t\t\t// " + LIFECYCLE_MARKER + "\n"
    "\t\t\tconst isTauriCloseFolderTrace = !!(globalThis as typeof globalThis & { __TAURI__?: unknown }).__TAURI__;\n"
    "\t\t\tif (isTauriCloseFolderTrace) {\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][lifecycle] expected shutdown requested; starting storage flush', { reason });\n"
    "\t\t\t}\n"
    "\t\t\tconst shutdownFlush = this.storageService.flush(WillSaveStateReason.SHUTDOWN);\n"
    "\t\t\tif (!isTauriCloseFolderTrace) {\n"
    "\t\t\t\treturn shutdownFlush;\n"
    "\t\t\t}\n"
    "\t\t\treturn shutdownFlush.then(() => {\n"
    "\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][lifecycle] storage flush resolved');\n"
    "\t\t\t}).catch(error => {\n"
    "\t\t\t\tconsole.error('[Code - OSS Tauri][Close Folder][lifecycle] storage flush rejected', error);\n"
    "\t\t\t\tthrow error;\n"
    "\t\t\t});"
)

STORAGE_EVENT_ANCHOR = (
    "\t\t// Signal event to collect changes\n"
    "\t\tthis._onWillSaveState.fire({ reason });"
)
STORAGE_EVENT_REPLACEMENT = (
    "\t\t// " + STORAGE_EVENT_MARKER + "\n"
    "\t\tconst isTauriCloseFolderTrace = !!(globalThis as typeof globalThis & { __TAURI__?: unknown }).__TAURI__;\n"
    "\t\tif (isTauriCloseFolderTrace) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][storage] flush entered', { reason });\n"
    "\t\t}\n"
    "\t\t// Signal event to collect changes\n"
    "\t\tthis._onWillSaveState.fire({ reason });\n"
    "\t\tif (isTauriCloseFolderTrace) {\n"
    "\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][storage] will-save-state event completed', { reason });\n"
    "\t\t}"
)

STORAGE_SCOPE_ANCHOR = (
    "\t\t\tcase WillSaveStateReason.SHUTDOWN:\n"
    "\t\t\t\tawait Promises.settled([\n"
    "\t\t\t\t\tapplicationStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\tapplicationSharedStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\tprofileStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\tworkspaceStorage?.flush(0) ?? Promise.resolve()\n"
    "\t\t\t\t]);\n"
    "\t\t\t\tbreak;"
)
STORAGE_SCOPE_REPLACEMENT = (
    "\t\t\tcase WillSaveStateReason.SHUTDOWN:\n"
    "\t\t\t\t// " + STORAGE_SCOPE_MARKER + "\n"
    "\t\t\t\tif (!isTauriCloseFolderTrace) {\n"
    "\t\t\t\t\tawait Promises.settled([\n"
    "\t\t\t\t\t\tapplicationStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\t\tapplicationSharedStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\t\tprofileStorage?.flush(0) ?? Promise.resolve(),\n"
    "\t\t\t\t\t\tworkspaceStorage?.flush(0) ?? Promise.resolve()\n"
    "\t\t\t\t\t]);\n"
    "\t\t\t\t} else {\n"
    "\t\t\t\t\tconst flushScope = (name: string, storage: IStorage | undefined): Promise<void> => {\n"
    "\t\t\t\t\t\tconst startedAt = Date.now();\n"
    "\t\t\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][storage] scope flush started', { scope: name });\n"
    "\t\t\t\t\t\treturn (storage?.flush(0) ?? Promise.resolve()).then(() => {\n"
    "\t\t\t\t\t\t\tconsole.info('[Code - OSS Tauri][Close Folder][storage] scope flush completed', { scope: name, elapsedMs: Date.now() - startedAt });\n"
    "\t\t\t\t\t\t}).catch(error => {\n"
    "\t\t\t\t\t\t\tconsole.error('[Code - OSS Tauri][Close Folder][storage] scope flush rejected', { scope: name, elapsedMs: Date.now() - startedAt, error });\n"
    "\t\t\t\t\t\t\tthrow error;\n"
    "\t\t\t\t\t\t});\n"
    "\t\t\t\t\t};\n"
    "\t\t\t\t\tawait Promises.settled([\n"
    "\t\t\t\t\t\tflushScope('application', applicationStorage),\n"
    "\t\t\t\t\t\tflushScope('application-shared', applicationSharedStorage),\n"
    "\t\t\t\t\t\tflushScope('profile', profileStorage),\n"
    "\t\t\t\t\t\tflushScope('workspace', workspaceStorage)\n"
    "\t\t\t\t\t]);\n"
    "\t\t\t\t}\n"
    "\t\t\t\tbreak;"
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
    apply(root, LIFECYCLE_PATH, LIFECYCLE_MARKER, LIFECYCLE_ANCHOR, LIFECYCLE_REPLACEMENT,
          ("expected shutdown requested; starting storage flush", "storage flush resolved",
           "storage flush rejected"))
    apply(root, STORAGE_PATH, STORAGE_EVENT_MARKER, STORAGE_EVENT_ANCHOR, STORAGE_EVENT_REPLACEMENT,
          ("storage] flush entered", "will-save-state event completed"))
    apply(root, STORAGE_PATH, STORAGE_SCOPE_MARKER, STORAGE_SCOPE_ANCHOR, STORAGE_SCOPE_REPLACEMENT,
          ("scope flush started", "scope flush completed", "scope flush rejected",
           "flushScope('application-shared'", "flushScope('workspace'"))
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
