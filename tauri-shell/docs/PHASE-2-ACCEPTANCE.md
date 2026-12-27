## v0.0.79 — Close Folder storage-flush diagnosis — 2026-12-27

Operator's v0.0.78 run:

- `cargo test`: 53/53 PASS.
- Runtime trace reaches Rust native-menu token mapping, WebView event, MenuItemAction callback, upstream CloseWorkspaceAction, doOpenEmptyWindow and Tauri forceReuseWindow host route.
- Runtime does not reach the log after `await handleExpectedShutdown(ShutdownReason.LOAD)`.
- Source path proves this wait awaits BrowserLifecycleService.withExpectedShutdown(), which awaits IStorageService.flush(SHUTDOWN). AbstractStorageService.flush() waits on four IndexedDB-backed scopes; exact blocked scope remains unknown.
- The two native-menubar static failures are caused by the v0.0.78 tracing callback replacing the source contract `void action.run().catch(...)`; this revision restores that exact execution shape for all ordinary leaf actions while retaining Close Folder-specific tracing.

v0.0.79:
- [x] Restore the original ordinary MenuItemAction Promise/catch execution path.
- [x] Trace lifecycle shutdown-flush start, resolution and rejection.
- [x] Trace storage flush event dispatch before/after `onWillSaveState`.
- [x] Trace application, application-shared, profile and workspace flush start/completion/rejection.
- [x] Extend the isolated fixture and idempotence hashes to lifecycle and storage source files.
- [ ] Operator reruns the full overlay/native-menubar validator.
- [ ] Operator rebuilds/restages Web/REH and retests Close Folder.
- [ ] Identify the first storage scope that does not finish, then implement the narrow root-cause correction.
- [ ] Verify folder closes, UI state is preserved, and another folder opens without restarting in both windows.

No timeout or flush-bypass fallback is accepted before identifying the blocked storage scope.

---

## v0.0.78 Close Folder trace acceptance — 2026-12-27

Latest operator report: File → Close Folder does not work in either the primary or secondary Tauri window. This supersedes the earlier v0.0.77 report where the secondary window alone passed.

The source path has been traced from the native menu callback through MenuItemAction.run(), upstream CloseWorkspaceAction.run(), BrowserHostService.doOpenEmptyWindow(), expected-load state flush and the ew=true navigation. The previous direct host-route patch could not explain a no-op if the native click event never reaches it. v0.0.78 adds ordered logs at each handoff.

- [x] Trace source entrypoints and option propagation in both menu and host layers.
- [x] Add Rust native item/action-token and event-emission diagnostics.
- [x] Add Workbench native-menu callback and action-serialization diagnostics.
- [x] Add upstream CloseWorkspaceAction.run() and BrowserHostService route/flush/URL diagnostics.
- [x] Add fixture assertions for trace markers and patcher idempotence.
- [ ] Operator runs the updated static validator.
- [ ] Operator rebuilds/restages the Web/REH package and launches a fresh Tauri app.
- [ ] Capture the trace for Close Folder in both windows and identify the first missing stage.
- [ ] Implement the root-cause correction based on that evidence; rerun same-window acceptance.

No root cause, build result or runtime PASS is claimed yet.

---

## v0.0.77 primary/secondary Close Folder differential — 2026-12-27

Latest operator result:

- [x] File → New Window — PASS; second Tauri app window opens.
- [ ] File → Close Folder in the first-launched/primary window — FAIL.
- [x] File → Close Folder in the New Window/secondary app — PASS; that folder returns to an empty workspace.

The primary normally owns the shared REH server while the second process attaches to it. The JS host route is the same in both WebViews; this report alone does not prove a server-owner lifecycle fault. Before changing runtime ownership, close every existing Tauri process with Cmd+Q and repeat both cases against one fresh v0.0.77 Web/REH package, confirming both processes use the same REH origin/port. If the primary-only failure persists, gather the primary Workbench console and shared REH session logs and trace whether the native menu event reaches the upstream CloseWorkspaceAction and BrowserHostService route.

---
## v0.0.77 interactive runtime report and Close Folder correction — 2026-12-27

Operator-reported result:

- [x] File → New Window opens a second Tauri window successfully.
- [ ] File → Close Folder fails to transition to the empty workspace; this remains a runtime failure.
- [ ] Shared REH origin/process, independent folders, close-one/quit-last and orphan-recovery behavior are not implied by the New Window smoke result.

Corrective source path: the Tauri BrowserHostService now intercepts the upstream empty-window `forceReuseWindow` request, performs the expected `ShutdownReason.LOAD` transition, creates the token-preserving `ew=true` URL with `buildTauriWorkspaceNavigationUrl`, and navigates the current WKWebView directly. It preserves the Tauri New Window process-spawn branch and generic browser behavior.

- [x] Add the dedicated host-route patcher, build integration and static fixture coverage.
- [ ] Operator confirms the new fixture in `./tauri-shell/scripts/validate-overlay.sh`.
- [ ] Rebuild/restage the Web/REH runtime and relaunch Tauri.
- [ ] Confirm Close Folder from an initially empty app after a folder has been opened; then open another folder without restarting.
- [ ] Confirm Close Folder does not create another Tauri process or REH server.

Evidence boundary: no overlay-validator rerun, Web/REH build or macOS runtime retest has been supplied for the v0.0.77 correction.

---

## v0.0.76 shared-origin New Window and Close Folder acceptance — 2026-12-27

Source changes are implemented on `feat/tauri-shell-clean-start`. Operator-reported static and Rust unit-test evidence is now available; interactive macOS multi-window acceptance remains open.

- [x] Keep the upstream `workbench.action.newWindow` action and launch a separate Tauri process through a Tauri-only host bridge.
- [x] Share one REH server, persistent port/token and Workbench origin across application windows.
- [x] Add per-window leases and registry-guarded last-window shutdown.
- [x] Correct Close Folder's stale initial-workspace early return for Tauri empty-workspace transitions.
- [x] Operator ran `./tauri-shell/scripts/validate-overlay.sh`; complete static validation passed on 2026-12-27.
- [x] Operator ran `cargo test`; **53 passed, 0 failed, 0 ignored** on 2026-12-27. The staged package reported by the build was REH commit `9371a188d569b2781e36af5e4198c34323946884`, version `1.152.0`.
- [x] The two formatting-only differences reported by `cargo fmt --check` were corrected in commits [620db55](https://github.com/kadirnacar/vscode/commit/620db55c7acbb5cf73cdcb8e726c8df9af101500) and [01332ed](https://github.com/kadirnacar/vscode/commit/01332ed6404807e106d5316b84ac0683f18ceec0).
- [ ] Operator reruns `cargo fmt --check` and confirms no diff.
- [ ] Rebuild/restage the Web/REH runtime after the Workbench adapters and launch `cargo tauri dev`.
- [ ] Verify two or more independent native Tauri windows while sharing settings, theme, extensions, authentication and Workbench UI storage.
- [ ] Verify each window can open/close different folders independently.
- [ ] Verify quitting one app process leaves the other connected; quitting the last one stops the shared REH process group.
- [ ] Verify Close Folder from a folder opened after an initially empty launch, then open a different folder without restarting.

Detailed acceptance steps: `docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md`.

## Multi-instance New Window acceptance — v0.0.74 — 2026-12-27

Source implementation is present on `feat/tauri-multi-instance-new-window`; no local Cargo, Web/REH or macOS runtime result is claimed.

- [x] Tauri Workbench New Window is routed through the scoped Rust `open_new_window` command.
- [x] Every secondary application process receives a UUID and its own runtime lock, port, server-data, logs, token and managed REH process group.
- [x] The primary instance retains the existing app-data layout.
- [x] Durable user-data, installed extensions and Keychain-backed secrets remain shared app-wide.
- [x] Sibling orphan recovery uses the existing verified process identity contract and skips active instance locks.
- [ ] Verify two or more independent Tauri application windows can remain open with different folders.
- [ ] Close either window and verify the other continues to operate; confirm the closed instance's REH process group exits.
- [ ] Verify settings, extension installation and Keychain authentication are available in both windows.
- [ ] Verify repeated New Window launches, Cmd+Q cleanup and controlled crash recovery.
- [ ] Verify File → Close Folder still clears the current Workbench and allows another folder to be opened without restarting.

The current shared-origin multi-window commands and acceptance matrix are in `docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md`.

## v0.0.72 Open VSX gallery acceptance — 2026-12-27

Target: macOS Apple Silicon / Tauri v2 / VS Code REH Web Workbench.

Operator-reported results:

- Generated REH package commit: `d22db4b3aa14dc079071a0b3847bfa55db737eb2`.
- Generated REH version: `1.152.0`.
- All four Open VSX gallery endpoints validated.
- Extensions list, search, extension details and extension installation all worked in the running Tauri application.

Still pending: verify that the installed extension is compatible with its intended browser/workspace host and that it activates successfully. The extension identifier and version were not supplied, so no broader compatibility claim is recorded.

# Phase 2 acceptance record

Date: 2026-12-24 (user-reported runtime output)
Target: macOS Apple Silicon / `aarch64`
Application: Code - OSS (Tauri) using the VS Code REH Web server

## Passed from the user's Tauri terminal

- Workspace working directory observed: `/Users/kadirnacar/Developer/vscode-tauri-smoke`.
- `uname -m`: `arm64`.
- Git: `2.50.1 (Apple Git-155)`.
- Node.js in the integrated terminal: `v22.16.0`.
- `node hello.js` executed successfully and printed platform `darwin`, architecture `arm64`, runtime version `v22.16.0`, and `PASS`.
- `touch terminal-write-test.txt` succeeded; `git status` reported the file as untracked in the initialized test repository.
- Extension Host log reported `Extension host started` and `Eager extensions activated`.
- The TypeScript activation failure stack points to `extensionHostWorkerMain.js` in the browser/Web Extension Host worker; it is not, by itself, evidence that the server-side Node Extension Host failed to start.
- Process inspection showed a running `code-server-oss`, a Node process with `--type=extensionHost`, and a Node process with `--type=ptyHost`.

## Failed / not yet accepted

- Native macOS menu: no File menu / no top-level menu entries were present in the running build. v0.0.6 adds a native menu and folder picker; the updated Rust source still requires compilation and runtime verification.
- `vscode.typescript-language-features` activation failed on `onLanguage:javascript`. The subsequent `diagnose-typescript-web-extension.sh` output established a package/build issue: the extension manifest declares `browser: ./dist/browser/extension`, but the packaged REH extension has no `dist/browser/extension.js` or TypeScript browser worker. The failure is not yet a TypeScript source/runtime defect; the web extension build step had not been run before packaging.
- Node Extension Host process presence is not proof that every Node extension activated successfully.
- The terminal reports Node.js `v22.16.0`, which appears to be the Node runtime bundled with the REH server package; the repository build shell uses the separately selected nvm Node.js `v24.23.0`.
- LSP/TypeScript IntelliSense, debugger, Copilot/auth, terminal I/O beyond basic shell commands, process cleanup after application exit, menu shortcuts and drag-and-drop are not yet accepted.

## TypeScript diagnostic procedure

From the VS Code repository root, after applying v0.0.7:

```bash
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
./tauri-shell/scripts/diagnose-typescript-web-extension.sh
```

Then in the Workbench:

1. Run `Developer: Show Logs...`.
2. Select `Extension Host (Web)` and/or the relevant Remote Extension Host log.
3. Capture the complete activation error, including the first exception line and any `Caused by` / module-resolution details.

The fork checkout at commit `1e006e43` declares both `main` and `browser` entries in `extensions/typescript-language-features/package.json`; the browser entry is `./dist/browser/extension`. Its browser bundle and web tsserver worker are created by the separate root Gulp task `compile-web`. The REH target task runs `compileNonNativeExtensionsBuildTask` and packages the extension, but does not invoke `compile-web` itself. Thus the correct sequence is `pnpm run compile-web` first, followed by `pnpm run gulp vscode-reh-web-darwin-arm64-min` to package the resulting `dist/browser` files. The overlay v0.0.7 automates and validates this order.

## Next acceptance criteria

- [ ] macOS menu bar shows Code - OSS, File, Edit, View and Window.
- [ ] File -> Open Folder opens the native macOS folder picker.
- [ ] Selecting a directory loads that directory as the Workbench workspace without losing the server token.
- [ ] View -> Reload Workbench reloads the active workspace.
- [x] Root cause identified: the TypeScript browser bundle build task was omitted before REH packaging.
- [ ] `pnpm run compile-web` produces the TypeScript browser entry and web tsserver worker.
- [ ] The rebuilt REH package contains both browser assets.
- [ ] Full TypeScript activation exception is captured and root-caused.
- [ ] JavaScript/TypeScript language features activate successfully.
- [ ] Application exit leaves no owned server, Extension Host or PTY Host processes behind.

## v0.0.9 supervisor follow-up — user-provided runtime evidence (2026-12-25)

The user supplied `main.rs` and process-group output. The source at that point:

- captured stdout through `stream_server_stdout`, but only parsed `Extension host agent listening on `;
- captured stderr only for logging and did not run readiness parsing against it;
- appended to shared `server-stdout.log` and `server-stderr.log`, mixing output from multiple launches;
- returned the channel-closed error without polling the launcher exit status;
- sent SIGTERM, slept 900 ms, sent SIGKILL, and waited for only the launcher child.

The user process listing showed `code-server-oss` as process group leader (`PID=PGID=59246`) and `server-main`, Agent Host, file watcher and Extension Host descendants in the same process group. This confirms that the intended process group was established, but does not prove that shutdown had completed.

v0.0.9 updates the Tauri-side supervisor accordingly. Acceptance remains pending until the user runs `cargo test`, starts Tauri, confirms Workbench navigation, quits the app, and confirms that no process from the launched server process group remains.

### Previously user-confirmed passing runtime capabilities

- Tauri v2 launches on macOS Apple Silicon and displays the VS Code Workbench in WKWebView.
- Local workspace filesystem access and integrated terminal commands succeeded.
- Git is available inside the integrated terminal.
- Node.js Extension Host and PTY Host processes were observed.
- After the separate `compile-web` plus REH packaging correction, TypeScript files work and IntelliSense is active.

### Still not accepted

- Reliable startup handshake under the v0.0.9 two-stream parser.
- Full server process-group shutdown after app quit.
- JavaScript/TypeScript debugger.
- Broader VSIX, Copilot/auth and third-party extension compatibility.
- Full native menu/shortcut and drag-and-drop acceptance.


## User-reported acceptance updates — 2026-12-25

The following items that were previously pending have since been explicitly confirmed by the user in later turns:

- JavaScript/TypeScript debugger test: PASS (user-confirmed).
- Third-party Node.js VSIX smoke extension: PASS; it activated on Node.js v24.23.0, darwin/arm64, registered a command, accessed the VS Code API and wrote a workspace file.
- Open VSX online extension discovery and extension installation: PASS (user-confirmed).
- Marketplace-installed ESLint extension: PASS (user-confirmed).
- A later `Cmd+Q` test showed the Tauri parent and the then-recorded server process group absent after shutdown: PASS for that run.

## v0.0.11 single-instance/crash-recovery acceptance — historical design

This was the original v0.0.11 policy: a second Tauri process was rejected so only one process could use the root user-data, server-data and extension paths. That acceptance record is retained as historical evidence for the original single-instance design; v0.0.74 briefly introduced per-process REH servers, and v0.0.76 supersedes that with separate Tauri application processes attached to one shared REH server and origin.


Historical acceptance criteria for v0.0.11: the second concurrent Tauri process was expected to exit, three sequential launch/quit cycles were expected to leave no process group behind, and a controlled Tauri-parent crash was expected to recover the one recorded server group. The second-instance rejection criterion is no longer current. v0.0.76 uses separate Tauri application processes with independent window leases but a shared REH process and Workbench origin. See `docs/MULTI-INSTANCE-RUNTIME-V0.0.76.md`.


## Phase 3 user-confirmed compatibility evidence — 2026-12-25

- JavaScript/TypeScript debugger test: PASS.
- Custom third-party Node.js VSIX: PASS; activation reported Node v24.23.0 on darwin/arm64, command registration succeeded, and the extension wrote a workspace file through the VS Code API.
- Open VSX online extension discovery and extension installation: PASS.
- Marketplace ESLint extension test: PASS (user-confirmed).

These are user-reported acceptance results. The specific extension versions and full ESLint output were not included in the chat record.
