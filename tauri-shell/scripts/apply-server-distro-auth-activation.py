#!/usr/bin/env python3
"""Apply the server-distro authentication activation-order correction idempotently."""
from __future__ import annotations

import sys
from pathlib import Path

MARKER = "TAURI_SERVER_DISTRO_AUTH_ACTIVATION_V0_0_57"
RELATIVE_PATH = Path("src/vs/workbench/services/accounts/browser/defaultAccount.ts")

ORIGINAL = (
    "\t\t\t\tif (this.environmentService.remoteAuthority) {\n"
    "\t\t\t\t\tvoid this.authenticationService.getSessions(provider.id, undefined, {}, true);\n"
    "\t\t\t\t}"
)

REPLACEMENT = (
    f"\t\t\t\t// {MARKER}\n"
    "\t\t\t\tif (this.environmentService.remoteAuthority) {\n"
    "\t\t\t\t\t// The web server-distro Remote Extension Host is not ready at the early startup point.\n"
    "\t\t\t\t\t// Normal activation dispatches after extension hosts are ready; desktop remote keeps Immediate.\n"
    "\t\t\t\t\tconst activateImmediately = !(isWeb && this.productService.embedderIdentifier === 'server-distro');\n"
    "\t\t\t\t\tvoid this.authenticationService.getSessions(provider.id, undefined, {}, activateImmediately);\n"
    "\t\t\t\t}"
)


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-server-distro-auth-activation.py <vscode-checkout>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1]).resolve()
    target = root / RELATIVE_PATH
    if not target.is_file():
        print(f"[FAIL] Authentication activation source not found: {target}", file=sys.stderr)
        return 1

    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0

    required_contracts = (
        "import { isWeb } from '../../../../base/common/platform.js';",
        "@IProductService private readonly productService: IProductService",
    )
    missing = [contract for contract in required_contracts if contract not in source]
    if missing:
        print("[FAIL] Server-distro auth patch prerequisites changed: " + "; ".join(missing), file=sys.stderr)
        return 1

    occurrences = source.count(ORIGINAL)
    if occurrences != 1:
        print(
            f"[FAIL] Expected exactly one remote-auth activation anchor in {RELATIVE_PATH}; found {occurrences}.",
            file=sys.stderr,
        )
        return 1

    target.write_text(source.replace(ORIGINAL, REPLACEMENT, 1), encoding="utf-8")
    print(f"[PASS] Applied {MARKER} to {RELATIVE_PATH}.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
