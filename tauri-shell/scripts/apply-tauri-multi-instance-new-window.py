#!/usr/bin/env python3
"""Route Tauri's empty New Window command to an independent Tauri application process."""
from __future__ import annotations

import sys
from pathlib import Path

MARKER = "TAURI_MULTI_INSTANCE_NEW_WINDOW_V0_0_74"
RELATIVE_PATH = Path("src/vs/workbench/services/host/browser/browserHostService.ts")
ORIGINAL = (
    "\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {\n"
    "\t\treturn this.doOpen(undefined, {"
)
REPLACEMENT = (
    f"\tprivate async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions): Promise<void> {{\n"
    f"\t\t// {MARKER}\n"
    "\t\t// Match desktop VS Code: an empty New Window is a distinct application\n"
    "\t\t// instance, not a route change in the current WKWebView.\n"
    "\t\tconst tauri = (mainWindow as Window & { __TAURI__?: { core?: { invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> } } }).__TAURI__;\n"
    "\t\tif (tauri?.core?.invoke && !options?.forceReuseWindow) {\n"
    "\t\t\tawait tauri.core.invoke<void>('open_new_window', { payload: this.preservePayload(true /* empty window */, options) });\n"
    "\t\t\treturn;\n"
    "\t\t}\n"
    "\t\treturn this.doOpen(undefined, {"
)

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-multi-instance-new-window.py <vscode-checkout>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1]).resolve()
    if not (root / "src/vs/workbench").is_dir():
        raise SystemExit(f"[FAIL] Not a VS Code checkout: {root}")

    target = root / RELATIVE_PATH
    if not target.is_file():
        raise SystemExit(f"[FAIL] BrowserHostService source not found: {target}")
    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0

    required = (
        "private async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions)",
        "this.preservePayload(true /* empty window */, options)",
        "private async doOpen(workspace: IWorkspace",
    )
    missing = [value for value in required if value not in source]
    if missing:
        raise SystemExit("[FAIL] BrowserHostService prerequisites changed: " + "; ".join(missing))
    occurrences = source.count(ORIGINAL)
    if occurrences != 1:
        raise SystemExit(f"[FAIL] Expected one empty New Window anchor; found {occurrences}: {target}")

    target.write_text(source.replace(ORIGINAL, REPLACEMENT, 1), encoding="utf-8")
    print(f"[PASS] Applied {MARKER} to {RELATIVE_PATH}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
