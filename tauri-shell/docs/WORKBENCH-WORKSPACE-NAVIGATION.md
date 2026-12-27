# Workbench workspace navigation and empty-window startup

**Status: IN PROGRESS — source consolidation and diagnostic tests added in overlay v0.0.83; operator validation and macOS runtime acceptance pending.**

## Behavior contract

- File → Close Folder uses the original VS Code `workbench.action.closeFolder` command.
- In Tauri, an empty-workspace request replaces the current WKWebView document. It does not open a browser popup or another Tauri process.
- Empty-workspace navigation keeps the current REH origin and unrelated query/fragment state, removes only workspace route fields (`folder`, `workspace`, `ew` and old `payload`), then sets `ew=true`.
- The REH server may promote the initial `tkn` query value to the `vscode-tkn` cookie and remove `tkn` from the visible URL. This is normal authentication behavior; subsequent navigation relies on the cookie.
- File → New Window remains a separate Tauri application process through the scoped `open_new_window` command.
- Non-Tauri browser popup/reuse behavior remains unchanged.

## Current failure evidence — 2026-12-27

The operator's runtime reached `http://127.0.0.1:61939/?ew=true` after File → Close Folder. Web Inspector reported:

- `document.readyState === "complete"`, empty title and empty body text.
- The `vscode-tkn` authentication cookie was present.
- The Workbench configuration element parsed successfully and `remoteAuthority` was `127.0.0.1:61939`.
- IndexedDB databases existed, including `vscode-web-db` and the shared/workspace state databases.
- Performance contained `code/didLoadWorkbenchMain`, but not `code/willStartWorkbench`.
- No `.monaco-workbench` element was created.
- The supplied REH sample showed Extension Host exits with code 0 following graceful management-connection disconnects; it did not reproduce the earlier code 55 mismatch.

This proves the empty route and initial Workbench module load occurred, but a new Workbench instance was not constructed. `BrowserMain.open()` waits for `initServices()` and DOM readiness before it creates `new Workbench(...)`. The evidence localizes the unresolved blank screen to the asynchronous BrowserMain bootstrap boundary, but does not identify the exact pending await. No timeout, storage reset or data-loss workaround is justified.

## v0.0.83 implementation

- Consolidate the older versioned workspace-route adapters into `apply-tauri-workbench-navigation.py`.
- Keep same-WebView empty-workspace navigation and separate-process New Window in the same host-navigation adapter.
- Remove Close Folder-only action/native-menu tracing; native menu leaves use the normal `MenuItemAction.run().catch(...)` behavior.
- Add Tauri-only stage timing to BrowserMain initialization. Each operation emits started/completed/failed and elapsed time; errors are rethrown unchanged.
- Add focused URL navigation and startup-stage helper tests.
- Keep ordinary browser sessions free of the diagnostic wrapper.

## Diagnostic interpretation

After rebuilding Web/REH, find the last `[Code - OSS Tauri][Workbench startup]` stage that reports `started` without a matching `completed` or `failed`. This identifies the pending asynchronous operation. The stages include DOM readiness, IndexedDB setup, profile resolution/binding, workspace and storage services, and user-data initialization.

A stage reporting `failed` must be diagnosed from its attached error. A stage reporting `started` but never completing requires a focused investigation of that operation. Do not clear IndexedDB, user-data, profile databases, Keychain items or shared server data as a diagnostic shortcut.

## Automated tests and static validation

- `tauri-shell/workbench/tests/tauriWorkspaceNavigation.test.ts`: origin/token/unrelated query preservation, folder/workspace replacement and empty-route idempotence.
- `tauri-shell/workbench/tests/tauriWorkbenchStartup.test.ts`: no logging outside Tauri, successful elapsed-time reporting and failure propagation.
- `tauri-shell/scripts/validate-workbench-integration.py`: clean-checkout patcher fixtures and idempotence for navigation and startup instrumentation.
- `tauri-shell/scripts/verify-native-menubar-contract.py`: canonical menu action wiring and separate-process New Window contract.

## macOS acceptance matrix

1. Start with Folder A open. File → Close Folder must navigate the same native WKWebView to the empty route and render the empty Workbench. A white page is a failure.
2. Open Folder B without restarting. Close Folder again; the empty Workbench must render.
3. Reopen a folder, then use File → New Window. A second native Tauri application process/window must appear while the originating process remains on its original folder.
4. Confirm application windows share the same REH server, localhost origin, connection-token path, user data and extension directory, while each process holds its own window lease.
5. Close one app process and verify the other continues to operate. Quit the last app process and verify the shared REH process group is stopped and reaped.
6. Repeat workspace emptying in both primary and secondary windows; confirm the selected REH package identity matches the Workbench source commit.

**Acceptance state:** route/source fixtures and startup-stage helper tests are authored in v0.0.83. They have not yet been run on the operator's checkout. Overlay validation, Web/REH rebuild, `cargo fmt --check`, `cargo test` and interactive macOS acceptance remain pending.
