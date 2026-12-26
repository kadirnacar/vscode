#!/usr/bin/env python3
"""Use the native macOS Keychain for Tauri Workbench extension secrets."""
from __future__ import annotations
import sys
from pathlib import Path

MARKER = "TAURI_MACOS_KEYCHAIN_SECRET_STORAGE_V0_0_59"
RELATIVE_PATH = Path("src/vs/code/browser/workbench/workbench.ts")
PROVIDER_INSERTION = "export class LocalStorageSecretStorageProvider implements ISecretStorageProvider {"
PROVIDER_SOURCE = """interface ITauriSecretStorageApi {
\tcore?: {
\t\tinvoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
\t};
}

/**
 * Stores Workbench extension secrets in the macOS Keychain through the narrow
 * Tauri command surface. Secret values never pass through localStorage or app data.
 */
class TauriKeychainSecretStorageProvider implements ISecretStorageProvider {
\ttype: 'persisted' = 'persisted';

\tconstructor(private readonly api: ITauriSecretStorageApi) { }

\tprivate invoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
\t\tconst core = this.api.core;
\t\tif (!core?.invoke) {
\t\t\treturn Promise.reject(new Error('Tauri Keychain secret storage is unavailable.'));
\t\t}
\t\treturn core.invoke<T>(command, args);
\t}

\tget(key: string): Promise<string | undefined> {
\t\treturn this.invoke<string | null>('secret_storage_get', { key }).then(value => value ?? undefined);
\t}

\tset(key: string, value: string): Promise<void> {
\t\treturn this.invoke<void>('secret_storage_set', { key, value });
\t}

\tdelete(key: string): Promise<void> {
\t\treturn this.invoke<void>('secret_storage_delete', { key });
\t}

\tkeys(): Promise<string[]> {
\t\treturn this.invoke<string[]>('secret_storage_keys');
\t}
}

""" + PROVIDER_INSERTION
BOOTSTRAP_ANCHOR = "\tconst secretStorageKeyPath = readCookie('vscode-secret-key-path');"
BOOTSTRAP_REPLACEMENT = (
    "\t/* " + MARKER + " */\n"
    "\tconst tauriSecretStorageApi = (globalThis as typeof globalThis & { __TAURI__?: ITauriSecretStorageApi }).__TAURI__;\n"
    "\tconst tauriSecretStorageProvider: ISecretStorageProvider | undefined = tauriSecretStorageApi?.core?.invoke\n"
    "\t\t? new TauriKeychainSecretStorageProvider(tauriSecretStorageApi)\n"
    "\t\t: undefined;\n"
    + BOOTSTRAP_ANCHOR
)
OLD_SELECTION = (
    "\t\tsecretStorageProvider: config.remoteAuthority && !secretStorageKeyPath\n"
    "\t\t\t? undefined /* with a remote without embedder-preferred storage, store on the remote */\n"
    "\t\t\t: new LocalStorageSecretStorageProvider(secretStorageCrypto),"
)
NEW_SELECTION = (
    "\t\tsecretStorageProvider: tauriSecretStorageProvider\n"
    "\t\t\t?? (config.remoteAuthority && !secretStorageKeyPath\n"
    "\t\t\t\t? undefined /* non-Tauri remote without embedder-preferred storage keeps upstream behavior */\n"
    "\t\t\t\t: new LocalStorageSecretStorageProvider(secretStorageCrypto)),"
)

def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: apply-tauri-keychain-secret-storage.py <vscode-checkout>", file=sys.stderr)
        return 2
    root = Path(sys.argv[1]).resolve()
    target = root / RELATIVE_PATH
    if not target.is_file():
        print(f"[FAIL] Tauri Workbench bootstrap source not found: {target}", file=sys.stderr)
        return 1
    source = target.read_text(encoding="utf-8")
    if MARKER in source:
        print(f"[SKIP] {MARKER} is already applied.")
        return 0
    if source.count(PROVIDER_INSERTION) != 1:
        print("[FAIL] Expected one LocalStorageSecretStorageProvider class anchor.", file=sys.stderr)
        return 1
    if source.count(BOOTSTRAP_ANCHOR) != 1:
        print("[FAIL] Expected one Workbench secret-storage bootstrap anchor.", file=sys.stderr)
        return 1
    if source.count(OLD_SELECTION) != 1:
        print("[FAIL] Expected one upstream secretStorageProvider selection.", file=sys.stderr)
        return 1
    if "ISecretStorageProvider" not in source or "vscode-secret-key-path" not in source:
        print("[FAIL] Workbench secret-storage prerequisites changed.", file=sys.stderr)
        return 1
    updated = source.replace(PROVIDER_INSERTION, PROVIDER_SOURCE, 1)
    updated = updated.replace(BOOTSTRAP_ANCHOR, BOOTSTRAP_REPLACEMENT, 1)
    updated = updated.replace(OLD_SELECTION, NEW_SELECTION, 1)
    target.write_text(updated, encoding="utf-8")
    print(f"[PASS] Applied {MARKER}; Tauri Workbench secrets now use macOS Keychain IPC.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
