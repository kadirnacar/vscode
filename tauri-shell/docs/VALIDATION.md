## v0.0.109 attribute-tolerant visibility assertions — 2026-12-28

The operator supplied the following current-source results on the v0.0.108 validator revision (remote branch tip at the time: `ef4295c5c89f234376f91a1b71b68c276c238e2c`):
- `validate-overlay.sh`: all checks passed except the bundle validation facade and runtime ownership facade visibility assertions.
- `cargo fmt --check`: PASS.
- `cargo test`: 55 passed, 0 failed.

The two static failures were false negatives. The crate-level `ServerBundleIdentity` and `RuntimeRecord` test adapters place a Rust derive attribute between `#[cfg(test)]` and `pub(crate) struct`; the old validator compared those lines as an exact adjacent literal. The Rust production visibility boundaries themselves were already scoped as intended.

v0.0.109 replaces those adjacent-string checks with a Rust-attribute-tolerant matcher. A fixture verifies that a derived `#[cfg(test)]` facade is accepted and an unguarded `pub(crate)` struct is rejected. No Rust runtime implementation or lifecycle behavior is changed.

**Validation required on the operator Mac for v0.0.109 (not yet supplied):**
```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
```

The previously supplied 55/55 Rust result applies to the v0.0.108 source, not this new static-validator revision. Do not mark the visibility slice accepted until the static validator passes on v0.0.109.

---

## v0.0.108 production/test visibility audit — implementation handoff

Implemented in the current source:
- Bundle identity and validation are now scoped to the server module; the existing crate-level bundle tests use a cfg(test) adapter.
- Initial-payload parsing is kept within server, with a test-only facade preserving its regression coverage.
- Runtime ownership record parsing, process identity matching and child-shutdown test helpers are no longer exposed as crate-wide production APIs. Test-only adapters preserve the current test call sites.
- The file-permission helper is limited to the server module and descendants; the Workbench URL observation accessor is test-only.
- validate-overlay.sh now checks these production/test visibility boundaries.

Parent-baseline operator evidence: the operator supplied PASS for validate-overlay.sh, cargo fmt --check and cargo test (55 passed, 0 failed) on commit 4c0754d02478e30fd12d7a04a1bc8a284ed99b2e, using staged REH commit 8dd63f6ccfeace3ad4f52d8003ead52878ac5c23 / version 1.152.0. This evidence predates v0.0.108 and does not validate the changes in this handoff.

Validation required on the operator Mac for this revision:
```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
```

Expected unit-test count remains 55 unless unrelated test configuration changes; the exact current-source result must be recorded after the commands run. Workbench/REH build and runtime acceptance are separate gates; this visibility-only change does not imply a Web build or runtime pass.

## v0.0.107 typed process/package boundary errors — implementation handoff

Implemented in the current source:
- Added `ServerBoundaryError` and categories for package resolution, package validation, process spawn and process readiness.
- Preserve the underlying source error and attach a stable operation name plus optional resource path.
- Emit structured diagnostics with `[Code - OSS Tauri][boundary]` fields for kind, operation, resource and cause.
- Keep user-facing status text sanitized; it does not contain internal filesystem paths or source-error details.
- Add focused unit tests for source/context preservation and sanitized user messages.

**Validation required on the operator Mac (not run by this source update):**
```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
```

Expected new unit tests: `typed_boundary_error_preserves_operation_resource_and_source` and `user_message_does_not_expose_internal_paths_or_source_details`.

The package identity, REH build and runtime launch gates remain separate. Do not mark this Phase 1 item accepted until the commands above pass on this source revision.

## v0.0.106 §2.19 and §2.21 runtime acceptance — 2026-12-27

**§2.19 — cross-window Workbench behavior: USER-VERIFIED FULL PASS.**

The operator confirms:
- File → New Window opens an empty Workbench and leaves the originating project window unchanged.
- Settings and theme are available and usable in both windows.
- Installed extensions are visible and usable in both windows.
- GitHub authentication is active and usable in both windows.
- Different folders can be opened and closed independently; closing one window does not disrupt the other window's workspace or shared REH connection.

**§2.21 — Reload Window: USER-VERIFIED FULL PASS.**

The operator confirms:
- Command Palette → Developer: Reload Window reloads the current project window and restores its workspace.
- An extension invoking `vscode.commands.executeCommand('workbench.action.reloadWindow')` triggers the same successful reload behavior.
- After reload, the Workbench reconnects to the same REH process and localhost origin.
- Normal storage flush/write behavior completes without a timeout warning.

These are operator-reported runtime acceptance results. No exact staged Web/REH package commit/version or new build identity was supplied, so package-specific identity and a new build result are not inferred.

**Next implementation focus:** Phase 1 typed domain errors and consistent structured diagnostics at process/package boundaries. The startup, bundle/profile/runtime module split and state-owning APIs are already present in the current source; see the updated Phase 1 module map and `docs/ARCHITECTURE-MODULAR-RUST.md`.

## v0.0.105 §2.17 stable macOS Keychain identity after Rust relink — 2026-12-27

The operator confirms the full test step passed:

- Forced a Rust source relink and launched with `./tauri-shell/scripts/run-macos-dev.sh`; the signing runner reported that it signed the rebuilt executable with the stable Apple Development identity.
- Launched again without another source relink; the runner printed `[PASS] Reusing the existing stable macOS app signature`.
- `codesign --verify --strict tauri-shell/src-tauri/target/debug/vscode-tauri-shell` passed.
- Signature details: identifier `com.kadirnacar.code-tauri`; Apple Development authority chain; CDHash `d06dd6bc4d1e7eac8552dcd6abe730d4e134cf85`.
- The operator confirms GitHub authentication remained active and no application Keychain permission/password dialog appeared.
- **§2.17 stable Keychain identity: USER-VERIFIED FULL PASS.** No broad Keychain ACL or change to the per-application secret-access boundary was made.

The next acceptance priority is §2.19 cross-window settings/theme/extensions/authentication visibility and independent folder workflows. This is a development-runtime acceptance result; no release signing, notarization or Web/REH package build is inferred.

# Validation record

This document contains the current operator validation procedure and current evidence only. Superseded workspace-navigation route experiments, contradictory historical PASS/FAIL reports and temporary Close Folder tracing procedures have been removed. The authoritative behavior contract is [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md).

## Latest operator runtime update — 2026-12-27

- **§2.20 repeated File → Close Folder/open-folder navigation: USER-VERIFIED PASS (2026-12-27).** The operator reports repeated empty-workspace and folder-open cycles work in both primary and secondary Tauri windows.
- **§2.16 native macOS menubar: USER-VERIFIED FULL PASS (2026-12-27).** The operator confirms every menu test passed and explicitly directs that this roadmap step be skipped/closed.
- Latest operator checks: `./tauri-shell/scripts/validate-overlay.sh`, `cargo fmt --check` and `cargo test` all PASS; no cargo test count was supplied.
- Reload Window works in the running Tauri app (operator-reported runtime PASS). The supplied result does not distinguish Command Palette and extension invocation paths.
- **Shared-origin multi-instance process lifecycle is now USER-VERIFIED PASS.** Read-only inspector snapshots confirmed two distinct Tauri processes and active primary/secondary leases sharing one REH process group, one listener on `127.0.0.1:59211`, one Workbench origin and a stable token-file fingerprint.
- Both shutdown directions passed: secondary-first exit preserved the primary and shared REH; owner/primary-first exit released the primary lease and `runtime.lock` while the same REH PID/PGID/session and listener remained usable by the active secondary window. Closing the final secondary released all leases, stopped REH and removed the listener.
- The earlier pre-rebuild trace stopped at `storage.applicationShared.cache.load`; the successful rebuild/retest means this is not a current failure. No root cause beyond the rebuild has been established, and no IndexedDB cursor change or data reset was made.
- The inspector is read-only: the supplied runs report no process signals and no file or lock modifications. It fingerprints the token file without printing the token value.
- Cross-window settings/theme/extension/authentication visibility and independent folder workflows were not established by these navigation/process acceptance results and remain pending.


## v0.0.104 §2.16 native macOS menubar and source validation — 2026-12-27

- The operator explicitly confirms that all native macOS menu tests passed; §2.16 is closed as USER-VERIFIED FULL PASS. All menu sections and test actions in `MENUBAR-ACCEPTANCE.md` are accepted. No additional menu test run is required.
- The operator reports `./tauri-shell/scripts/validate-overlay.sh` PASS.
- The operator reports `cargo fmt --check` PASS.
- The operator reports `cargo test` PASS. No test count or detailed runner summary was supplied.
- This records the operator's reported results; it does not imply a separate Web/REH compilation or release-package build.
- The previous operator-confirmed §2.20 repeated Close Folder/open-folder navigation and §2.19 shared-origin process lifecycle remain FULL PASS.

## v0.0.103 §2.20 repeated workspace navigation runtime acceptance — 2026-12-27

- Repository branch: `feat/tauri-shell-clean-start`; HEAD `b5a9eada7fe4240399ca17558a43b10b18f997f5`; overlay `0.0.102`.
- Staged REH package: `/Volumes/Veri/github/vscode-reh-web-darwin-arm64`; commit `8dd63f6ccfeace3ad4f52d8003ead52878ac5c23`; version `1.152.0`.
- Operator reports all §2.20 runtime acceptance tests PASS: Close Folder renders the empty Workbench, and repeated folder open/close cycles work in both primary and secondary Tauri windows without restarting.
- §2.19 shared-origin multi-instance lifecycle was separately accepted PASS in v0.0.102.
- This is user-reported runtime acceptance. The supplied identity output does not include fresh `cargo fmt --check`, `cargo test`, or a new static/Web build result; those gates are not inferred. Startup-stage log lines were not separately supplied.

## v0.0.101 operator validation results — 2026-12-27

- `./tauri-shell/scripts/validate-overlay.sh` completed successfully with `[PASS] Overlay static validation complete`.
- The static run covered shell syntax and permissions, Bash 3.2 diagnostics, startup diagnostic smoke tests, the two-window inspector fixture (active leases, common origin, token redaction and no state mutation), icons, browser extension assets, Rust-source structural contracts, native menu integration, workspace navigation, the Tauri reload timeout/failure fallback, and patcher idempotence.
- The operator reports Reload Window works in the running Tauri app (runtime PASS). The exact invocation source was not specified, so separate Command Palette and extension-call acceptance remains to be recorded.
- The validator itself explicitly does not compile Rust or the VS Code TypeScript bundle. No `cargo fmt --check`, `cargo test`, or exact staged Web/REH package identity was included in the supplied output.
- Shared-origin lifecycle acceptance was still pending when this v0.0.101 static validation was recorded; the subsequent operator runtime evidence is captured below.

## v0.0.102 multi-instance runtime lifecycle — 2026-12-27

The operator supplied four sequential read-only snapshots across two lifecycle runs:

1. **Both windows open:** primary and secondary UUID `42d94814a0a94fe88aee891ac6b2facc` were `ACTIVE`; separate Tauri app PIDs `66621` and `66807` were visible. One REH owner PID/PGID `57247`, one `server-main` listener PID `57253`, and shared origin `http://127.0.0.1:59211/` were present.
2. **Secondary exits first:** the secondary lease became `FREE` while primary stayed `ACTIVE`; the same REH owner/listener/origin/token fingerprint remained. This confirms a non-owner window can close without stopping the shared server.
3. **Primary/REH owner exits first in a second run:** primary and secondary UUID `90cb6831d3644d1caff7ed352275e07f` were initially `ACTIVE`; primary Tauri PID `68919`, secondary Tauri PID `69959`, REH PID/PGID `68977`, and `server-main` listener PID `68983` were observed on port `59211`. After primary exit, its lease was `FREE` and the secondary lease remained `ACTIVE`; the same REH PID/PGID/session `0dfbcffd6fce4654a7af9bcb2b9b1466`, listener, origin and token fingerprint survived. `runtime.lock` was `FREE`, consistent with the original owner detaching while the surviving window kept the server alive.
4. **Final secondary exits:** all leases became `FREE`, REH reported `stopped`, PID/PGID were `0`, `runtime.lock` was `FREE`, and no listener or REH/Tauri process remained.

Across the runs, `shared_origin` remained `http://127.0.0.1:59211/` and the connection-token SHA-256 fingerprint remained `b0180fd699c3b01ccac8a44e4b195c6c366885e0e8ac99056c7a08d11892ee06`. The token value was not displayed. Every inspector result stated that no process was signalled and no file or lock was modified.

**Accepted:** separate Tauri processes/leases, one shared REH/origin/listener/token identity, secondary-first shutdown, owner-first detachment with a surviving secondary, and final-window REH cleanup.

**Still pending:** cross-window settings/theme/extensions/authentication visibility; independent folder workflows; repeated Close Folder/open-folder navigation in both windows; current-source Cargo checks; and exact Web/REH package identity. This runtime result does not imply those separate gates.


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
