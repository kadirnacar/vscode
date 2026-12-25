#!/usr/bin/env python3
"""Apply the Tauri-only IPC sources to the VS Code REH response CSP."""
from __future__ import annotations

from pathlib import Path
import sys

ROOT = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else Path.cwd()
SOURCE = ROOT / "src/vs/server/node/webClientServer.ts"
MARKER = "TAURI_IPC_CSP_BRIDGE_V0_0_56"
ANCHOR = "\t\t'connect-src \\'self\\' ws: wss: https:;',"
REPLACEMENT = (
    "\t\t/* TAURI_IPC_CSP_BRIDGE_V0_0_56 */\n"
    "\t\t`connect-src 'self' ws: wss: https:${"
    "process.env.VSCODE_TAURI_ENABLE_IPC_CSP === '1' "
    "? ' ipc: http://ipc.localhost' : ''};`,"
)


def main() -> None:
    if not SOURCE.is_file():
        raise SystemExit(f"[FAIL] Required REH server source not found: {SOURCE}")

    source = SOURCE.read_text(encoding="utf-8")
    if MARKER in source:
        print("[INFO] Tauri IPC CSP bridge already present; leaving webClientServer.ts unchanged.")
        return

    count = source.count(ANCHOR)
    if count != 1:
        raise SystemExit(
            f"[FAIL] Expected one Workbench connect-src CSP anchor in "
            f"{SOURCE.relative_to(ROOT)}, found {count}."
        )

    SOURCE.write_text(source.replace(ANCHOR, REPLACEMENT, 1), encoding="utf-8")
    print("[PASS] Added Tauri-only IPC endpoints to the REH Workbench CSP response.")
    print("[INFO] The additional sources are emitted only when VSCODE_TAURI_ENABLE_IPC_CSP=1.")


if __name__ == "__main__":
    main()
