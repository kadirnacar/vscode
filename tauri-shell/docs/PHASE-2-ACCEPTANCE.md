# Phase 2 acceptance record

The current empty-workspace navigation and blank Workbench startup acceptance is maintained in [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md). Superseded route patcher experiments and old contradictory workspace-navigation PASS/FAIL history have been removed from this acceptance file.

## Current status — v0.0.106 (2026-12-27)

- **Repeated File → Close Folder/open-folder navigation: USER-VERIFIED FULL PASS.** The operator confirms the empty Workbench renders and repeated folder open/close cycles work in both primary and secondary Tauri windows without restarting.
- **Native macOS menubar §2.16: USER-VERIFIED FULL PASS.** The operator explicitly confirms all native menu tests passed; the menu acceptance step is closed.
- **Reload Window §2.21: USER-VERIFIED FULL PASS.** Both Command Palette and extension API invocations reload the current project window, restore the workspace and reconnect to the same REH process/origin without a storage-flush timeout warning.
- **Shared-origin multi-instance process lifecycle: FULL PASS.** Two distinct Tauri application processes held independent window leases while sharing one REH server, one localhost origin/listener and one connection-token fingerprint.
- Secondary-first shutdown passed: the secondary lease was released while the primary and the same REH server/listener remained active.
- Owner-first shutdown passed: after the primary/REH-owning Tauri process exited, its lease and `runtime.lock` were released while the secondary lease remained active and the same REH PID/PGID/session, listener, origin and token fingerprint remained available.
- Final-window shutdown passed: all leases were released, REH reported `stopped`, `runtime.lock` was free, and no listener or Tauri/REH process remained.
- The v0.0.101 `validate-overlay.sh` run completed with `[PASS] Overlay static validation complete`. This is a static PASS and does not compile Rust or the VS Code TypeScript bundle.
- The operator reports the latest `validate-overlay.sh`, `cargo fmt --check` and `cargo test` all PASS (2026-12-27); no test count was supplied. A separate Web/REH build result is not inferred.
- **§2.17 stable macOS Keychain identity after Rust relink: USER-VERIFIED FULL PASS.** Stable Apple Development signing, subsequent signature reuse, strict codesign verification and GitHub session continuity without an application Keychain prompt were all confirmed.
- **§2.19 cross-window Workbench behavior: USER-VERIFIED FULL PASS.** New Window starts empty without disturbing the originating project; settings/theme/extensions/GitHub authentication are usable in both windows; separate folders can be opened/closed independently while the other window and shared REH remain usable.
- Still pending: exact current staged Web/REH build identity and other release/package traceability gates.

See [MULTI-INSTANCE-RUNTIME-V0.0.76.md](MULTI-INSTANCE-RUNTIME-V0.0.76.md) and [VALIDATION.md](VALIDATION.md) for the process evidence.


---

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
