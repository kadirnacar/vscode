# Workbench workspace navigation and empty-window startup

**Status: INITIAL PRIMARY-WINDOW RUNTIME PASS after rebuild — repeat Close Folder/open-folder acceptance in the secondary Tauri process remains pending.**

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

A later operator follow-up (2026-12-27) supersedes the pre-rebuild failure above: after rebuilding and relaunching the app, File → Close Folder renders the empty Workbench and no longer leaves a white screen. The operator has not reported a separate storage-code change that caused the pass. The earlier trace in which `storage.applicationShared.cache.load` lacked completion was collected before this successful rebuild; it is not treated as a current IndexedDB failure. No cursor tracing, fallback or storage reset is added.

The initial primary-window behavior is therefore operator-verified PASS. The acceptance matrix still requires another folder open/close cycle and the same behavior in a secondary Tauri process. No successful multi-window repeat is claimed.

## v0.0.83 implementation

- Consolidate the older versioned workspace-route adapters into `apply-tauri-workbench-navigation.py`.
- Keep same-WebView empty-workspace navigation and separate-process New Window in the same host-navigation adapter.
- Remove Close Folder-only action/native-menu tracing; native menu leaves use the normal `MenuItemAction.run().catch(...)` behavior.
- Add Tauri-only stage timing to BrowserMain initialization. Each operation emits started/completed/failed and elapsed time; errors are rethrown unchanged.
- Add focused URL navigation and startup-stage helper tests.
- Keep ordinary browser sessions free of the diagnostic wrapper.

## Diagnostic interpretation

After rebuilding Web/REH, find the last `[Code - OSS Tauri][Workbench startup]` stage that reports `started` without a matching `completed` or `failed`. This identifies the pending asynchronous operation. The stages include DOM readiness, IndexedDB setup, profile resolution/binding, workspace and storage services, and user-data initialization.

A stage reporting `failed` must be diagnosed from its attached error. The v0.0.98 per-scope storage events remain useful only if the white screen recurs on a freshly rebuilt package. If it does, inspect the first stage without a matching completion/failure and preserve all user data; the prior `storage.applicationShared.cache.load` trace alone is not sufficient to justify clearing or changing IndexedDB.

## Automated tests and static validation

- `tauri-shell/workbench/tests/tauriWorkspaceNavigation.test.ts`: origin/token/unrelated query preservation, folder/workspace replacement and empty-route idempotence.
- `tauri-shell/workbench/tests/tauriWorkbenchStartup.test.ts`: no logging outside Tauri, successful elapsed-time reporting and failure propagation.
- `tauri-shell/scripts/validate-workbench-integration.py`: clean-checkout patcher fixtures and idempotence for navigation, BrowserMain startup and per-scope storage instrumentation.
- `tauri-shell/scripts/verify-native-menubar-contract.py`: canonical menu action wiring and separate-process New Window contract.

## macOS acceptance matrix

1. **PASS on primary window (operator-confirmed after rebuild):** with Folder A open, File → Close Folder navigates the same WKWebView to the empty route and the empty Workbench renders.
2. **PENDING:** open Folder B without restarting and close it again; then repeat both operations in the secondary Tauri process.
3. **Basic launch PASS; process contract pending:** the operator reports that File → New Window opens a second native Tauri window. Verify it is a distinct Tauri process/WKWebView while the originating process remains on its original folder.
4. Confirm application windows share the same REH server, localhost origin, connection-token path, user data and extension directory, while each process holds its own window lease.
5. Close one app process and verify the other continues to operate. Quit the last app process and verify the shared REH process group is stopped and reaped.
6. Repeat workspace emptying in both primary and secondary windows; confirm the selected REH package identity matches the Workbench source commit.

**Acceptance state:** initial primary-window File → Close Folder runtime PASS is user-confirmed after rebuild. Repeated folder navigation and secondary-window acceptance remain pending. v0.0.99 adds a read-only shared-origin runtime snapshot; no storage behavior workaround is included.
