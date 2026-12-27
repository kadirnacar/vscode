## v0.0.79 — runtime flush trace and native-menu validator correction — 2026-12-27

Operator evidence received for v0.0.78:

- `cargo test` — **53 passed, 0 failed, 0 ignored**.
- Staged REH package identity: commit `a514551332059c5344dfea8a5114ac7e18b19179`, version `1.152.0`.
- Tauri startup selected `/Volumes/Veri/github/vscode-reh-web-darwin-arm64`, registered the primary window, recovered inactive legacy instance records, and attached the shared Workbench origin `http://127.0.0.1:61939/`.
- Native Rust menu output resolved a selected `vscode-native-menu-...` item to action token `workbench-menu-action-1551`.
- Workbench console output confirmed the event reached the WebView, callback was invoked, `CloseWorkspaceAction.run()` entered, `doOpenEmptyWindow()` received `forceReuseWindow: true`, and the direct host route was entered.
- The next log, `expected LOAD shutdown/state flush completed`, did not appear. This localizes the current wait to `handleExpectedShutdown(LOAD)` / `BrowserLifecycleService.withExpectedShutdown()` / `IStorageService.flush(SHUTDOWN)`, not to native menu transport.

### Native menubar static failures

The two failing source-contract checks both required the exact historical callback spelling `void action.run().catch(...)`. The v0.0.78 diagnostic change wrapped every menu action with `then().catch()`, creating a validator regression even though the upstream New Window Action2 remained unchanged. v0.0.79 restores the original `void action.run().catch(...)` path for all non-Close-Folder actions and retains additional Promise-resolution logging only for Close Folder. Rerun `./tauri-shell/scripts/validate-overlay.sh`; do not treat the earlier 2 static failures as evidence that upstream New Window Action2 was replaced.

### Storage flush diagnostics in v0.0.79

- BrowserLifecycleService logs expected LOAD shutdown request and flush resolve/reject.
- AbstractStorageService logs flush entry and completion of the synchronous will-save-state event.
- Each of the four storage scopes logs start, completion with elapsed milliseconds, or rejection.
- No timeout, flush bypass or data-loss fallback is added; wait for the scope evidence before selecting a behavioral correction.

### Operator gate

1. Pull `feat/tauri-shell-clean-start` and run `./tauri-shell/scripts/validate-overlay.sh`. The New Window and leaf-action menubar checks must pass.
2. Rebuild/restage Web/REH using `./tauri-shell/scripts/build-web-runtime-macos-arm64.sh` and `./tauri-shell/scripts/copy-server-bundle.sh`.
3. Run `cargo tauri dev`, open a folder and click File → Close Folder once. Capture every `[Code - OSS Tauri][Close Folder][storage]` and `[...][lifecycle]` line.
4. Report which scope has a start log but no completion log. If all scopes complete, capture the following host `expected LOAD shutdown/state flush completed` line and navigation result.

No v0.0.79 static-validator or runtime PASS is claimed until operator output is supplied. The previous 53/53 Cargo result applies to v0.0.78; v0.0.79 does not modify Rust source.

---

## v0.0.78 — Close Folder end-to-end trace instrumentation — 2026-12-27

Latest operator result (supersedes the earlier v0.0.77 primary/secondary differential):

- [ ] File → Close Folder in the first-launched/primary Tauri window — **FAIL**.
- [ ] File → Close Folder in the New Window/secondary Tauri window — **FAIL**.
- [x] User confirms the action does not work in either window.
- The earlier secondary-window PASS is historical evidence only and is superseded by this report.

### Source path traced

1. tauriNativeMenu.ts serializes the canonical workbench.action.closeFolder MenuItemAction as a unique action token.
2. Rust commands/native_menu.rs maps the clicked native item ID to the action token and emits tauri-native-menu-command.
3. The WebView event listener resolves the callback, which invokes MenuItemAction.run().
4. Upstream CloseWorkspaceAction.run() calls IHostService.openWindow({ forceReuseWindow: true, remoteAuthority }).
5. BrowserHostService.openWindow() forwards the options to doOpenEmptyWindow(); its Tauri force-reuse route flushes expected ShutdownReason.LOAD state, builds the ew=true URL and assigns it to the current WKWebView.

The v0.0.77 correction changed only the last host-navigation stage and source-string fixture checks. It did not prove that the preceding native menu event, callback and upstream action execute in the actual app. Static inspection has not established one root cause.

### v0.0.78 diagnostics

- Rust terminal: native menu item ID, mapped Workbench action token and event-emission errors.
- Workbench DevTools: listener readiness; Close Folder action serialization and enabled state; native token reception; callback lookup and MenuItemAction.run() completion.
- Workbench DevTools: CloseWorkspaceAction.run() entry; BrowserHostService.doOpenEmptyWindow() entry and forceReuseWindow flag; route entry; expected LOAD flush completion; exact target URL; navigation assignment; pre-navigation exceptions.
- The new idempotent patcher runs after the existing Close Folder host-route patcher and is covered by validate-workbench-integration.py.

### Operator gate

1. Pull feat/tauri-shell-clean-start, run ./tauri-shell/scripts/validate-overlay.sh, then rebuild and restage Web/REH with ./tauri-shell/scripts/build-web-runtime-macos-arm64.sh and ./tauri-shell/scripts/copy-server-bundle.sh.
2. Run cargo fmt --check and cargo test under tauri-shell/src-tauri, then launch cargo tauri dev.
3. Open a folder in the primary window, click File → Close Folder once, and capture the [Code - OSS Tauri] DevTools console lines plus the Rust terminal lines. Repeat in the secondary window.
4. The first absent trace stage determines the next code correction. Do not modify shared REH ownership or shutdown semantics unless the logs show that the failure is there.

No build, static validation, Cargo test or runtime PASS is claimed for v0.0.78 until operator output is supplied.

---

## v0.0.77 — primary/secondary window Close Folder differential result — 2026-12-27

Operator follow-up after the v0.0.77 host-route change:

- [ ] File → Close Folder in the first-launched (primary) Tauri window — **FAIL**: the folder remains open.
- [x] File → Close Folder in the folder opened from File → New Window — **PASS**: the secondary Tauri window returns to its empty-workspace state.
- [x] File → New Window — **PASS**: the second Tauri window opens.

This is a differential runtime result, not evidence that all windows share the same live Workbench bundle or that the owner/attached lifecycle is faulty. In the current Rust startup path, the primary normally runs `ServerMode::Owner` and a later New Window normally runs `ServerMode::Attached`; both WebViews execute the same BrowserHostService adapter. The direct Close Folder adapter itself does not branch on this Rust mode.

**Next diagnostic gate before another behavioral patch:**
1. Fully quit every Tauri application process with Cmd+Q; the red close button only hides the macOS app.
2. Confirm the final app exit has stopped the old shared REH process, then launch only the current branch build.
3. Confirm the startup log shows exactly one shared REH owner and the subsequent new window attaches to the same origin/port.
4. Retest Close Folder in the primary while the secondary remains open, then in the secondary. Both windows must be served by the same package identity and same REH runtime.
5. If primary still fails after this cold start, capture the primary app's Workbench console and shared REH session logs; continue by tracing the native menu action-token callback vs the BrowserHostService route.

Do not change the shared runtime shutdown/ownership implementation solely from the current observation. The same-window navigation route is common to both modes, and changing owner shutdown behavior without evidence could stop the backend used by the secondary window.

---
## v0.0.77 — direct same-WebView Close Folder correction — 2026-12-27

Operator runtime report after the v0.0.76 rebuild:

- [x] File → New Window — **PASS**: the menu action successfully opens a second Tauri window.
- [ ] File → Close Folder — **FAIL**: the expected empty-workspace transition did not complete.
- [ ] The New Window observation does not yet prove that both windows share one REH process/origin, or that close-one/quit-last lease behavior is correct.

The earlier v0.0.76 implementation routed Close Folder through BrowserHostService `doOpenEmptyWindow` → `doOpen` → `WorkspaceProvider.open`. v0.0.77 adds a direct Tauri `forceReuseWindow` branch at the BrowserHostService boundary: after the expected `ShutdownReason.LOAD` transition it builds the existing token-preserving `ew=true` URL and navigates the active WKWebView. The normal New Window process-spawn branch and non-Tauri browser path are retained.

- [x] Add `apply-tauri-close-folder-host-route.py` as an idempotent Workbench patcher.
- [x] Add the patcher to the macOS Web/REH build sequence.
- [x] Extend the Workbench fixture validator to assert the direct Close Folder route, expected shutdown, helper usage, preserved New Window bridge and patcher idempotence.
- [ ] Operator runs `./tauri-shell/scripts/validate-overlay.sh` and confirms the new host-route fixture passes.
- [ ] Operator rebuilds/restages Web/REH and runs `cargo tauri dev`.
- [ ] Retest Close Folder from a folder opened after an initially empty launch; confirm Welcome appears and another folder can be opened without restarting.
- [ ] Verify Close Folder does not start a second Tauri process or REH server.

Evidence boundary: the corrective source and fixture are committed, but neither the new overlay fixture nor the rebuilt Workbench has been operator-validated yet. The prior v0.0.76 static and 53/53 Cargo results are not presented as validation of this v0.0.77 patch.

---

## v0.0.76 — Close Folder and upstream VS Code New Window parity — 2026-12-27

Source changes are prepared on `feat/tauri-shell-clean-start`. Operator evidence received on 2026-12-27:

- `./tauri-shell/scripts/validate-overlay.sh` — PASS; the complete static overlay validation finished successfully, including 20 browser entrypoints, native menubar contracts, multi-instance ownership checks and patcher idempotence.
- `cargo test` — **53 passed, 0 failed, 0 ignored**. The build reported staged REH package commit `9371a188d569b2781e36af5e4198c34323946884`, version `1.152.0`.
- `cargo fmt --check` initially reported two formatting-only differences in `app/startup.rs` and `server/runtime.rs`. They were corrected in [620db55](https://github.com/kadirnacar/vscode/commit/620db55c7acbb5cf73cdcb8e726c8df9af101500) and [01332ed](https://github.com/kadirnacar/vscode/commit/01332ed6404807e106d5316b84ac0683f18ceec0). A clean rerun is still required.

The Web/REH rebuild, Tauri relaunch and interactive macOS acceptance remain pending.

- [x] Root-cause and fix the Tauri Close Folder no-op: `WorkspaceProvider.workspace` represents the initial URL workspace, not later in-WebView folder changes. The Tauri empty-workspace request now bypasses only that stale early return.
- [x] Preserve the original `workbench.action.newWindow` Action2 and MenuRegistry callback. The Tauri host adapter translates the upstream host request to a scoped native command and launches another Tauri application process.
- [x] Give every Tauri application process an independent UUID window lease while sharing one REH process, stable localhost origin/port, connection token, server-data, logs, user-data and extensions.
- [x] Verify any existing shared server endpoint against the recorded process group, session identifier and canonical server executable before attaching a new window.
- [x] Keep the Workbench connection token stable across REH restarts so existing WebViews can reconnect at the same origin.
- [x] Redirect REH stdout/stderr to durable per-session files so the shared server can outlive the Tauri process that started it.
- [x] Coordinate lease acquisition, last-window detection and REH shutdown with an app-wide registry lock. Release a window lease only on committed app exit; startup failure cleanup leaves a still-open app's lease intact.
- [x] Keep the registry guard through the final shutdown decision and release the root runtime lock immediately after a successful stop.
- [x] Reap child Tauri processes launched by New Window.
- [x] Add Rust/static regression coverage for Close Folder's stale initial-workspace guard, the original VS Code New Window action, shared runtime/leases, persistent token, endpoint ownership validation and child-process reaping.
- [ ] Before first launch, fully quit all Tauri applications built from v0.0.74/v0.0.75. The shared-origin version reclaims verified inactive legacy secondary REH processes and fails closed if an older live private-runtime process remains.
- [x] Operator ran `./tauri-shell/scripts/validate-overlay.sh`; complete static validation passed (2026-12-27).
- [x] Operator ran `cargo test`; **53 passed, 0 failed, 0 ignored** (2026-12-27).
- [x] Correct the two formatting differences reported by `cargo fmt --check` in `app/startup.rs` and `server/runtime.rs`; fixes are committed as [620db55](https://github.com/kadirnacar/vscode/commit/620db55c7acbb5cf73cdcb8e726c8df9af101500) and [01332ed](https://github.com/kadirnacar/vscode/commit/01332ed6404807e106d5316b84ac0683f18ceec0).
- [ ] Operator reruns `cargo fmt --check` and confirms it emits no diff.
- [ ] Rebuild/restage the Web/REH package and launch `cargo tauri dev`.
- [ ] Verify File → Close Folder from a folder opened after the app initially launched empty; the same window must show the Welcome workbench and allow another folder to open without restart.
- [ ] Verify File → New Window uses the original VS Code action, opens an empty second Tauri process/window, and leaves the originating project untouched.
- [ ] Verify all windows report the same REH origin, port and connection token; verify there is only one shared REH process and both windows retain theme, settings, extensions, authentication and Workbench UI state.
- [ ] Verify different folders can be used independently in the two windows.
- [ ] Quit one app process and verify the other remains usable; quit the final app and verify the shared REH process group is stopped.
- [ ] Verify REH restart/orphan recovery reuses the stable token and origin where appropriate.

Evidence boundary: the supplied static-validator and Cargo test outputs are operator evidence for this source state. The formatting corrections were committed afterwards and still need a clean `cargo fmt --check` rerun. No Web/REH build or interactive macOS runtime acceptance is claimed for v0.0.76.

## Operator report — first v0.0.74 macOS build attempt and v0.0.75 correction — 2026-12-27

The operator reported the following on the first checkout of the multi-instance branch:

- [ ] `validate-overlay.sh` — FAIL because `build-web-runtime-macos-arm64.sh` was not executable in the Git tree.
- [ ] `cargo fmt --check` — reported formatting differences in `app/startup.rs`, `commands/window.rs`, `server/bundle.rs`, `server/instance.rs` and `tests.rs`.
- [ ] `cargo test` — 48/49 passed; `runtime_lock_is_exclusive_and_released_on_drop` failed when the third acquisition still observed `WouldBlock`.
- [x] `cargo tauri dev` — the Rust dev binary compiled and launched the primary instance, selected the staged REH package, and started the persistent Workbench origin at `http://127.0.0.1:61939/`. This is startup evidence only, not New Window / Close Folder acceptance.
- [ ] The unused `parse_initial_payload` production re-export warning must be cleared.

The v0.0.75 source correction explicitly unlocks the runtime lock in `Drop`, fixes the reported formatting, corrects the executable Git mode and narrows the payload parser re-export to tests. Re-run all failed checks after pulling v0.0.75; no PASS is claimed until the operator supplies the new results.

## New Window multi-instance implementation — v0.0.74 — 2026-12-27

Source changes prepared on `feat/tauri-multi-instance-new-window`:

- [x] Add the Tauri-only `BrowserHostService.doOpenEmptyWindow` adapter that invokes the native `open_new_window` command; ordinary browser behavior remains unchanged.
- [x] Add a scoped Rust command that starts the current Tauri executable with a fresh UUID instance ID and an allowlisted Workbench profile/debug payload.
- [x] Add per-instance runtime directories and locks. The original process retains the existing root layout; secondary processes use `instances/<uuid>/`.
- [x] Keep the REH port, server-data, log sessions and connection token private to each instance.
- [x] Keep durable user-data and installed extensions shared between app windows; Keychain secret storage remains under the stable Tauri app identity.
- [x] Add inactive-sibling recovery using the existing verified executable/session process-group contract.
- [x] Remove the v0.0.73 same-WKWebView BrowserHostService New Window reuse override. Retain the same-WKWebView WorkspaceProvider behavior for File → Close Folder.
- [x] Add Rust and Workbench fixture coverage for instance paths, independent locks, payload validation and patcher idempotence.
- [ ] Operator runs `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Operator runs `cargo fmt --check` and `cargo test` on macOS.
- [ ] Operator rebuilds/restages the Web/REH package and launches `cargo tauri dev`.
- [ ] Verify File → New Window creates a distinct Tauri process/window and REH session.
- [ ] Verify independent folder/workspace state, independent close and shutdown, shared settings/extensions, Keychain authentication and orphan recovery.
- [ ] Retest File → Close Folder followed by opening another folder without restarting.

Evidence boundary: source and static fixtures have been authored; no local Cargo, Web/REH build or macOS runtime command has been run in this environment.

## Native macOS menubar smoke report — 2026-12-27; v0.0.73 correction pending retest

Operator-reported results on the running Tauri application:

- [x] Edit menu actions: PASS; all tested items worked.
- [x] Selection menu: PASS; reported stable.
- [x] Other menu groups: PASS at smoke-test level, excluding the File/New Window failures listed below.
- [ ] File menu: FAIL — two entries appear with the label Close Folder. Clicking the upper entry closes the active file but leaves the folder view open; after this, opening another folder does not recover until the app is closed and relaunched.
- [ ] File → New Window: FAIL — the app's WebView becomes completely white/blank; closing and reopening the app restores it.
- [ ] After the v0.0.73 rebuild, verify one canonical Close Folder item, successful empty-workspace transition and folder-to-folder reopen without app restart.
- [ ] The v0.0.73 same-WebView New Window path is superseded by v0.0.74. Verify the separate Tauri process/window and independent REH runtime using the checklist above.

The Edit/Selection/other-menu results are operator smoke evidence, not completion of the detailed per-item matrix. The duplicate Close Folder defect remains subject to v0.0.73 operator retest; the New Window white-screen report is the pre-v0.0.74 failure observation and is superseded by the separate-process implementation, whose runtime acceptance remains pending.

## Open VSX gallery runtime acceptance — v0.0.72 — 2026-12-27

- [x] Generated Tauri REH package reports commit `d22db4b3aa14dc079071a0b3847bfa55db737eb2`.
- [x] REH package version reported as `1.152.0`.
- [x] All four Open VSX gallery endpoints validated in the package.
- [x] Live Tauri Workbench Extensions listing passed.
- [x] Live extension search passed.
- [x] Extension details page opened successfully.
- [x] Extension installation completed successfully.
- [ ] Verify the installed extension's target compatibility and actual activation in its intended browser/workspace host.

Evidence boundary: package identity and successful list/search/details/install are operator-reported. No extension identifier/version or post-install activation evidence was supplied.

## Operator validation — v0.0.70 — 2026-12-27

- [x] `./tauri-shell/scripts/validate-overlay.sh` completed successfully with `[PASS] Overlay static validation complete`.
- [x] The Open VSX gallery configuration, metadata-preservation and idempotence fixture passed.
- [x] The macOS Keychain signing-runner fixture passed, including runner argument forwarding and signature reuse.
- [x] Native menubar structural coverage completed with PASS; this is source/IPC structure evidence, not evidence that interactive menu clicks were tested.
- [x] `cargo fmt --check` completed without diagnostics after the operator applied `rustfmt --edition 2021 src/app/startup.rs`.
- [x] `cargo test` passed **43/43**, with 0 failed and 0 ignored.
- [x] The operator confirms GitHub authentication remained active after fully quitting and reopening the Tauri app; no Keychain access-authorization or password dialog appeared.
- [ ] Open VSX: rebuild the Web/REH package, stage it, verify the exact runtime-selected package's four gallery endpoints, then test list/search/details/install in the real Workbench.
- [ ] Native menubar: execute the item-by-item interactive matrix in `docs/MENUBAR-ACCEPTANCE.md`.
- [ ] Keychain: perform one more full restart after a Rust relink to close the extended stable-identity regression check.

Evidence boundary: the 43/43 Cargo result and successful format check apply to v0.0.70. v0.0.71 adds a debug resolver candidate-order regression test; that new test still needs an operator Cargo run.

## Full overlay static validation accepted — v0.0.61 — 2026-12-26

- [x] Operator pulled the latest `feat/tauri-shell-clean-start` branch; Git reported `Already up to date`.
- [x] `./tauri-shell/scripts/validate-overlay.sh` completed with `[PASS] Overlay static validation complete`.
- [x] Tauri resource validation passed against the staged REH package.
- [x] All **20 packaged browser extension entrypoints** passed, including GitHub Authentication; both required TypeScript browser assets passed.
- [x] Native dialog and external URL bridge fixtures passed; patch idempotence passed.
- [x] REH IPC CSP fixture and idempotence passed.
- [x] GitHub server-distro activation fixture passed.
- [x] Marketplace post-authentication inventory refresh fixture passed; second application was correctly identified as already applied.
- [x] Single-WebView Close Folder and macOS Keychain secret-storage fixtures passed; both patchers were idempotent.
- [x] Native MenuRegistry bridge, native-menu DTO/IPC, scoped permission and event-listener checks passed.
- [x] Rust source-boundary and release bundle source checks passed, including the macOS arm64 build gate, Node architecture, resource identity and containment checks.
- [x] Final validator marker: `[PASS] Overlay static validation complete`.
- [ ] Web/REH production build and server bundle restaging after the Tauri Workbench adapters.
- [ ] Fresh v0.0.62 Rust format/test output; the operator's immediately preceding run reported `cargo fmt --check` without diagnostics and **41 passed, 0 failed**. The v0.0.61 change after that Rust run only touched the Python validation fixture and docs.
- [ ] Runtime acceptance for same-window File → Close Folder and GitHub Keychain secret persistence after full app quit/relaunch.
- [ ] Production signing, notarization, clean-machine installation and release publication remain open.

This run validates static overlay integration and staged Web extension resources. It does not mean that the Web/REH TypeScript build or a production Tauri bundle was compiled during this command.

## Runtime acceptance: Close Folder and GitHub session persistence — v0.0.63 — 2026-12-26

- [x] Operator confirms File → Close Folder works in the active Tauri WKWebView.
- [x] Operator confirms the GitHub authenticated session remains available after fully quitting and reopening the Tauri application.
- [x] The full-restart result verifies that the Keychain-backed secret-storage path successfully persists and retrieves the GitHub session in the tested macOS development runtime.
- [ ] Rebuild and stage the Web/REH runtime after the Workbench patchers; record the package commit/version and selected server path.
- [ ] Run `cargo fmt --check` and `cargo test` on the current branch revision for version-matched native evidence.
- [ ] Production app signing, notarization, clean-machine installation and release publication remain pending.

Evidence qualification: the runtime result above is operator-reported. No exact REH package identity, selected runtime path, terminal log, or fresh current-revision Cargo output accompanied the confirmation. It is therefore a feature runtime acceptance for the tested development build, not a claim that the remaining build and release gates passed.

## Startup coordinator extraction — v0.0.64 — 2026-12-26

- [x] Extract Tauri setup orchestration from app.rs into app/startup.rs.
- [x] Add explicit StartupContext, StartupPreparation, prepare and launch boundaries without changing intended runtime policy.
- [x] Extend static validation to check the module boundary and keep app.rs as a thin composition root.
- [ ] Operator runs ./tauri-shell/scripts/validate-overlay.sh.
- [ ] Operator runs cargo fmt --check and cargo test against the pulled v0.0.64 source.
- [ ] Operator runs cargo tauri dev and confirms normal startup, empty-workspace Close Folder, GitHub restart persistence and Cmd+Q cleanup.

No local compile, test or runtime result is claimed in this record. This is an implementation commit awaiting target-Mac acceptance.

## Startup coordinator Wry type correction — v0.0.65 — 2026-12-26

Operator build/staging evidence before the Rust compile failure:

- [x] All 20 packaged browser extension entrypoints passed.
- [x] Both TypeScript browser assets passed.
- [x] The complete staged REH package was copied and identity-verified: `commit=dc94ba35ea0b6b5bf5f64b2e81232b381f2ef7e1`, `version=1.152.0`, **4,319 files**.
- [x] GitHub compare confirms that the source changes after that package commit and before the reported Cargo run touched only `tauri-shell/src-tauri/src/app/startup.rs` and `tauri-shell/scripts/validate-overlay.sh`; no Workbench or REH inputs changed.

Operator-reported failure:

- [ ] `cargo fmt --check` reported formatting differences in the new `app/startup.rs`.
- [ ] `cargo test` failed to compile with four E0308 mismatches: generic `AppHandle<R>` values were passed to existing functions expecting the default Wry `AppHandle`.
- [ ] `cargo tauri dev` retried compilation and failed with the same four E0308 errors; no runtime session started from this attempt.

Correction committed in v0.0.65:

- [x] Use Tauri's default Wry runtime types for `StartupContext`, `StartupPreparation`, `initialize`, `prepare` and `launch`.
- [x] Apply the reported rustfmt layout changes.
- [x] Add a static regression check requiring the default-Wry type contract.

- [ ] Operator reruns `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Operator reruns `cargo fmt --check` and `cargo test`; success is not claimed until output is supplied.
- [ ] On success, launch with `cargo tauri dev` and recheck the runtime regressions.


## Startup coordinator final Wry type fix — v0.0.66 — 2026-12-26

Operator-reported result after the v0.0.65 correction:

- [ ] `cargo test` did not compile: E0425 reported that type parameter `R` was not in scope at `src/app/startup.rs:30`, on the remaining `window: WebviewWindow<R>` field.
- [x] Correct `StartupContext.window` to use `WebviewWindow`, matching Tauri's default Wry runtime and the now non-generic `StartupContext`.
- [x] Extend the startup source contract to reject any remaining `WebviewWindow<R>`, `AppHandle<R>` or `<R: Runtime>` occurrence.
- [x] Keep the correction limited to `tauri-shell/src-tauri/src/app/startup.rs`, the static validator and documentation. No Web/REH build input or upstream VS Code source is changed; the staged REH package identity remains `dc94ba35ea0b6b5bf5f64b2e81232b381f2ef7e1 / 1.152.0`.

Pending operator acceptance:

- [ ] Pull the latest branch and run `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Run `cargo fmt --check` and `cargo test`; both must complete successfully before claiming Rust acceptance.
- [ ] Then run `cargo tauri dev` and recheck Workbench startup, Close Folder, GitHub authentication persistence and Cmd+Q process cleanup.

No successful compile, test or runtime result is claimed for v0.0.66 yet.

## Scope clarification and operator acceptance — 2026-12-26

- [x] User confirms GitHub Authentication succeeds and is remembered across full application restarts. This is accepted for the native Keychain-backed persistence path.
- [x] The v0.0.66 runtime session resolved its connection token, connected the Workbench management socket and Extension Host socket, and initialized/connected Remote Agent Host.
- [x] The v0.0.66 static overlay validator completed successfully and `cargo test` passed 41/41.
- [ ] v0.0.67 applies the one remaining `cargo fmt --check` correction; rerun formatting and tests against the current revision.
- [ ] Continue validation only for Rust/Tauri integration: Rust coordinator, process ownership, server lifecycle, Tauri IPC, native window/menu/dialog/Keychain features and package integrity.
- [ ] Duplicate TypeScript extension registration, Copilot `source-map-support`, Agent Host/Skills/MCP catalog messages, `vsda` resources and source-map 404s are not active tasks; they are upstream product behavior outside the chosen scope unless directly tied to a Rust/Tauri defect.



## Open VSX extension gallery — v0.0.68 — 2026-12-26

- [x] Configure the Tauri-generated REH package with the official Open VSX `serviceUrl`, `itemUrl`, `resourceUrlTemplate` and `extensionUrlTemplate`.
- [x] Keep the repository root `product.json` and non-Tauri builds unchanged.
- [x] Add a static fixture covering the exact endpoint values, preservation of other product/gallery metadata and idempotent application.
- [ ] Operator runs `./tauri-shell/scripts/validate-overlay.sh` and confirms the new Open VSX fixture passes.
- [ ] Operator rebuilds with `./tauri-shell/scripts/build-web-runtime-macos-arm64.sh`, stages with `./tauri-shell/scripts/copy-server-bundle.sh`, and verifies the runtime-selected server package has the configured `extensionsGallery`.
- [ ] In `cargo tauri dev`, verify Extensions list/search, extension details, download/install and target compatibility. A successful build alone does not accept the feature.



## Native macOS menubar coverage — v0.0.69 — 2026-12-27

- [x] Add an automated source-contract gate for all native top-level menu mappings, nested menu serialization, Workbench action callbacks, state and accelerator propagation, native application/Window roles and explicit special-item handlers.
- [x] Add Rust DTO tests for disabled/checked items, accelerators, snake_case action tokens and required callback tokens.
- [x] Add the item-by-item interactive matrix at `docs/MENUBAR-ACCEPTANCE.md`.
- [ ] Operator runs `./tauri-shell/scripts/validate-overlay.sh` and confirms `[PASS] Native menubar structural coverage complete`.
- [ ] Operator runs `cargo fmt --check` and `cargo test`; include the expanded native menu DTO tests in the passing count.
- [ ] Operator tests every visible enabled native menu item and nested submenu in the real macOS Tauri app; record PASS/FAIL/N/A in the acceptance matrix.
- [ ] Confirm context-sensitive updates, extension-contributed entries, shortcuts, Help external links, notification, Window roles, Dock reopen and Quit process cleanup.

No interactive menu click is marked as passed by this source update.


## Stable macOS Keychain application identity — v0.0.70 — 2026-12-27

- [x] Add a macOS-only Tauri runner config; non-macOS target configuration remains unchanged.
- [x] Route `cargo tauri dev` through a wrapper that installs Cargo's target runner only for `cargo run`; production `cargo build` remains a direct delegation.
- [x] Sign a rebuilt development executable with the stable `com.kadirnacar.code-tauri` identifier and the selected valid Keychain code-signing identity.
- [x] Verify the existing code signature and skip signing when the binary is already signed by the same identity, so ordinary app restarts do not re-access the signing private key.
- [x] Add fixture coverage for Cargo argument forwarding, target runner injection, release-build isolation and signing-once/reuse-on-restart behavior.
- [x] Document Apple Development / Developer ID selection, local self-signed identity setup, one-time authorization for legacy Keychain items and the prohibition on allow-all Keychain ACLs.
- [ ] Operator completes the one-time local signing identity setup in `docs/KEYCHAIN-ACCESS-SETUP.md` (or reuses an existing stable identity).
- [ ] Operator pulls the branch, runs `./tauri-shell/scripts/validate-overlay.sh`, `cargo fmt --check` and `cargo test`.
- [ ] On the first run after switching away from the old ad-hoc identity, authorize the existing Code - OSS (Tauri) Keychain items with Always Allow; do not allow every application.
- [ ] Restart the app twice without changing Rust source and confirm no Keychain password/access prompt reappears. Then rebuild Rust and confirm the same signing identity still avoids repeated prompts.

No target-Mac Keychain prompt acceptance is claimed until the operator supplies the restart result.
