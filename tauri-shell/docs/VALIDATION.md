# Validation record

This document contains the current operator validation procedure and current evidence only. Superseded workspace-navigation route experiments, contradictory historical PASS/FAIL reports and temporary Close Folder tracing procedures have been removed. The authoritative behavior contract is [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md).

## Latest operator runtime update — 2026-12-27

- The operator rebuilt and relaunched the app, then confirmed that File → Close Folder now renders the empty Workbench instead of a white screen. This is an initial primary-window runtime PASS; repeated navigation in the secondary window remains pending.
- The operator also reports that File → New Window opens a second native Tauri window. The distinct-process, shared REH/origin, one-owner, owner-exit and last-window shutdown checks remain pending.
- The earlier pre-rebuild trace stopped at `storage.applicationShared.cache.load`, but the successful rebuild/retest means this is not a current failure. No root cause beyond the rebuild has been established, and no IndexedDB cursor change or data reset was made.
- Use `./tauri-shell/scripts/inspect-multi-instance-runtime.sh` to capture read-only lease, shared runtime, listener, origin and token-fingerprint evidence while both windows are open and after each quit transition. The script never prints the token.
- The operator reports that Workbench Reload Window now works in the Tauri app (PASS, 2026-12-27). v0.0.100 adds a Tauri-only five-second bound around the storage shutdown flush, then reloads on timeout/rejection. The supplied result does not distinguish whether Command Palette and extension invocation were each tested separately.

## v0.0.101 operator validation results — 2026-12-27

- `./tauri-shell/scripts/validate-overlay.sh` completed successfully with `[PASS] Overlay static validation complete`.
- The static run covered shell syntax and permissions, Bash 3.2 diagnostics, startup diagnostic smoke tests, the two-window inspector fixture (active leases, common origin, token redaction and no state mutation), icons, browser extension assets, Rust-source structural contracts, native menu integration, workspace navigation, the Tauri reload timeout/failure fallback, and patcher idempotence.
- The operator reports Reload Window works in the running Tauri app (runtime PASS). The exact invocation source was not specified, so separate Command Palette and extension-call acceptance remains to be recorded.
- The validator itself explicitly does not compile Rust or the VS Code TypeScript bundle. No `cargo fmt --check`, `cargo test`, or exact staged Web/REH package identity was included in the supplied output.
- Shared-origin multi-window macOS process ownership, owner-detach and last-window shutdown acceptance remain pending.

## Historical pre-rebuild observations — 2026-12-27

The operator confirmed during the v0.0.83 investigation:

- The development REH package and staged REH package both reported commit `22d556478db0e7bffb6e04b508478bef155fbf59`, matching the local checkout at the time.
- `cargo tauri dev` launched the Tauri process and shared REH server; the server listened on `127.0.0.1:61939`.
- File → Close Folder navigated the existing WKWebView to `/?ew=true`.
- The route then remained white. Web Inspector showed valid configuration, a present `vscode-tkn` cookie, existing IndexedDB databases, `code/didLoadWorkbenchMain`, no `code/willStartWorkbench`, and no `.monaco-workbench`.
- The supplied current REH sample showed Extension Host exits with code 0 after graceful management-connection disconnects; it did not reproduce code 55.

This paragraph records the pre-rebuild failure only. It is superseded by the successful operator retest above.

The operator reran dependency installation with VSCODE_SEQUENTIAL_NATIVE_INSTALLS=1; the failure persisted when the remote install began. The standalone diagnostic also failed on the actual remote install, while direct Node invocation of remote/.pnpmfile.mjs and hooks.updateConfig({}) passed. The error remains ERR_PNPM_PNPMFILE_FAIL with Broken pipe (os error 32).

Source inspection of pnpm 12.26.0 shows that this HookError::Execution message can be created when writing a request to the NodeWorker's stdin fails. This points to an early worker exit, but does not yet identify why it exits. Overlay v0.0.97 adds minimal CommonJS, ESM, and real-TypeScript-import worker probes to the diagnostic script, and restores normal strict-runner postinstall scheduling because serialization did not help. The operator must share the expanded probe matrix before any worker bypass or source-level workaround is chosen.

The preceding STEP 18 corrections from v0.0.95 remain in the branch; its TypeScript typecheck has not yet been rerun successfully.

The preceding STEP 18 corrections from v0.0.95 remain in the branch; its TypeScript typecheck has not yet been rerun successfully.

## v0.0.100 Tauri Reload Window

The original Workbench `workbench.action.reloadWindow` action is still the entry point. The Tauri build patch modifies only `BrowserHostService.reload()`: it waits for the normal storage flush for up to 5000 ms, logs a rejection or timeout and proceeds with `mainWindow.location.reload()`. The non-Tauri browser branch retains the original full awaited flush.

After rebuilding Web/REH and relaunching the Tauri app, verify both call paths:

1. Open a project folder, invoke **Developer: Reload Window** from the Command Palette, and confirm that the page actually reloads and restores the project.
2. From an installed/test extension, call `vscode.commands.executeCommand('workbench.action.reloadWindow')` and confirm the same behavior.
3. Confirm the Workbench reconnects to the same localhost origin and REH process, and inspect the console for the `[Code - OSS Tauri] Storage flush did not complete within 5000ms` warning or `Storage flush failed before Reload Window` error.

A timeout deliberately permits reload before every pending storage write has necessarily reached IndexedDB; unsaved in-flight state may therefore be lost in that fallback case. A normal successful flush still completes before navigation. The timeout is not an IndexedDB repair and does not authorize clearing profiles, workspace databases, settings, extensions or Keychain data. The user must run the overlay integration validator and test the rebuilt app; no runtime PASS is claimed here.

## v0.0.99 multi-instance runtime inspector

- Add `inspect-multi-instance-runtime.sh` for primary/secondary window leases, shared runtime-lock state, persisted Workbench port, listener, REH process group and visible Tauri/REH processes.
- The script fingerprints the connection-token file but never outputs the token value.
- Extend `validate-overlay.sh` with an isolated two-window lease fixture that verifies lock reporting, shared origin, token redaction and no file mutation.
- Local assistant-side checks passed for Bash syntax and the two-lease fixture. The full overlay validator and interactive macOS lifecycle matrix remain operator-pending.

## v0.0.83 implementation

- Consolidated workspace routing into `apply-tauri-workbench-navigation.py`; removed the four superseded versioned route/tracing patchers.
- Added Tauri-only BrowserMain startup-stage timing for `initServices`, DOM readiness, IndexedDB, profile resolution/binding, workspace/storage services and user-data initialization.
- Replaced action-specific native-menu tracing with the normal Workbench `action.run().catch(...)` callback contract.
- Added dedicated route URL and startup-stage helper tests.
- Replaced contradictory historical workspace-navigation records with one current behavior/diagnostic contract.

No local validator, Web/REH build, Cargo test or runtime PASS is claimed by the remote source change.

## Required validation from the VS Code repository root

~~~bash
./tauri-shell/scripts/validate-overlay.sh
~~~

Then run the native Rust checks:

~~~bash
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
cd ../..
~~~

Rebuild and stage the Web/REH package:

~~~bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
~~~

Confirm package identity:

~~~bash
EXPECTED_COMMIT="$(git rev-parse HEAD)"
REH="../vscode-reh-web-darwin-arm64"
STAGED="tauri-shell/src-tauri/resources/vscode-server-web"
for FILE in "$REH/product.json" "$STAGED/product.json"; do
  ACTUAL="$(node -p "require('./$FILE').commit")"
  printf '%s expected=%s actual=%s\n' "$FILE" "$EXPECTED_COMMIT" "$ACTUAL"
  test "$ACTUAL" = "$EXPECTED_COMMIT"
done
~~~

Launch:

~~~bash
cd tauri-shell
cargo tauri dev
~~~

## Runtime acceptance

Follow the six-step matrix in [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md). Record the selected REH package path/commit/version, Tauri process PID and instance UUID, shared REH owner PID/PGID and session UUID, origin/port, token path and every `[Code - OSS Tauri][Workbench startup]` stage line after File → Close Folder.

A blank page fails acceptance even when the URL changes or the Tauri/REH processes remain alive. Do not clear IndexedDB, profile/user-data, extension data, Keychain items or runtime lock files. Do not claim the defect fixed until the empty Workbench renders and repeated open/close behavior passes in both primary and secondary windows.

## Evidence vocabulary

- **STATIC PASS:** validators and source fixtures passed.
- **RUST PASS:** `cargo fmt --check` and `cargo test` passed on the same source revision.
- **WEB/REH BUILD PASS:** package compilation, staging and identity checks passed.
- **RUNTIME PASS:** the complete macOS acceptance matrix passed on the identified package/runtime.
- A higher gate is not implied by a lower one.

## Strict no-skip validation and first-run reset

The two operator scripts and their behavior are documented in STRICT-MACOS-VALIDATION.md.

- scripts/validate-all-macos-no-skip.sh performs the full macOS Apple Silicon validation/build/test sequence. Cargo ignored tests are passed to the runner with --include-ignored; inherited VSCODE_SKIP_* flags are cleared; non-zero pending/skipped/ignored/todo summaries fail the corresponding test stage. The pipeline stops at the first failure and records all output in .build/tauri-full-validation/.
- scripts/reset-macos-first-run.sh defaults to a dry run. --execute plus an exact typed confirmation removes only com.kadirnacar.code-tauri app-owned files, caches, installed app bundles and indexed Keychain secrets. It refuses to clean while the Tauri shell or its managed REH process is active.

A test run is a complete PASS only when every listed stage succeeds and no test runner reports skipped/pending/ignored tests. The reset script is intentionally separate from validation and is never invoked automatically by the build/test pipeline.
