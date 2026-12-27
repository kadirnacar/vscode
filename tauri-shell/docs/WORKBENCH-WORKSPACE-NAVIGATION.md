# Workbench workspace navigation and empty-window startup

**Status: REPEATED PRIMARY- AND SECONDARY-WINDOW RUNTIME PASS (operator-confirmed 2026-12-27).**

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

The operator now confirms repeated Folder A → File → Close Folder → rendered empty Workbench → Folder B → File → Close Folder cycles pass in both primary and secondary Tauri windows without restarting the app. This closes the §2.20 runtime navigation matrix. The report is user-supplied; no additional startup-stage log transcript was included in the report, and no separate Cargo gate is inferred.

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

1. **PASS — primary window:** File → Close Folder renders the empty Workbench in the same WKWebView.
2. **PASS — repeated primary cycle:** open another folder without restarting and close it again; the empty Workbench renders.
3. **PASS — secondary window:** repeat folder open/close navigation in the secondary Tauri process.
4. **PASS — repeated secondary cycle:** open a second folder and close it again without restarting; the empty Workbench renders.
5. **PASS — shared runtime context:** §2.19 separately proves the windows use distinct Tauri processes/leases attached to one shared REH server/origin/token.
6. **PASS — final runtime identity:** operator reports the test session used REH package commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23` / version `1.152.0`; repository HEAD was `b5a9eada7fe4240399ca17558a43b10b18f997f5` and overlay was `0.0.102`.

**Acceptance state:** §2.20 repeated empty-workspace/open-folder runtime navigation is USER-VERIFIED PASS in both windows (2026-12-27). §2.19 multi-process lifecycle is separately USER-VERIFIED PASS. Current-source Cargo and fresh static/Web build results remain separate validation gates. No storage behavior workaround or profile reset was introduced.
