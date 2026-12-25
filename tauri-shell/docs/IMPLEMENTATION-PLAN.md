# Implementation plan and acceptance gates

## M0 — Repository and toolchain baseline

- [x] Fork checkout is running locally at `/Volumes/Veri/github/vscode-tauri-port` (user-reported).
- [ ] Record/confirm the dedicated `feat/tauri-shell` branch; user has not supplied branch output.
- [ ] Record `git rev-parse HEAD` and branch name for reproducible build evidence.
- [x] `nvm install && nvm use`; user reports Node v24.23.0 in build shell.
- [x] Corepack/pnpm selected the fork-pinned pnpm v12.26.0 (earlier user build output).
- [x] Dependency install reached Gulp build successfully in the later user run; earlier remote hook error was superseded by a successful Web build.
- [ ] Confirm no upstream files are deleted or rewritten by the shell overlay.

**Gate:** source tree and lockfile install are clean; build inputs are recorded.

## M1 — Server build

- [x] Gulp target `vscode-reh-web-darwin-arm64-min` completed on user Mac.
- [x] Launcher executed as part of the successful Tauri Workbench startup; local output is `../vscode-reh-web-darwin-arm64/bin/code-server-oss`.
- [ ] Run `--help` and verify the target supports host, port, token-file, user-data, server-data and extension directories.
- [ ] Start it manually with a local test token and `--port 0`.
- [ ] Verify startup output reports its actual bound port.
- [x] VS Code Workbench loads in the Tauri WKWebView (user-confirmed).

**Gate:** standalone REH web server works on the target Mac before Tauri is introduced.

## M2 — Tauri shell bootstrap

- [ ] Copy the complete server distribution with `scripts/copy-server-bundle.sh`.
- [ ] Generate Tauri icons.
- [x] `cargo tauri dev` launches successfully on user Mac (user-confirmed).
- [ ] Confirm the splash/loading screen appears before the server is ready.
- [x] Workbench is loaded using the local REH server. Confirm exact bind address from current process/server args when collecting security evidence.
- [ ] Confirm server logs and app data are under the app's isolated data directory.

**Gate:** Workbench loads in the Tauri window; no browser/external port is exposed.

## M3 — Process lifecycle and security

- [ ] Verify token file is mode `0600` and parent app-data directory is mode `0700`.
- [ ] Verify the server binds to `127.0.0.1`, not `0.0.0.0`.
- [ ] Verify port 0 selection works on repeated launches.
- [ ] Quit the app and confirm the process group and PTYs are gone.
- [ ] Simulate invalid server path, server startup timeout and early child exit.
- [ ] Inspect final WebView network requests and tighten CSP.

**Gate:** no orphaned process, no unauthenticated listener, useful failure diagnostics.

## M4 — Native macOS integration

- [x] Add initial native application, File, Edit, View and Window menus in overlay v0.0.6 (runtime verification pending).
- [x] Add native `File → Open Folder…` directory picker using `tauri-plugin-dialog` (runtime verification pending).
- [ ] Add Selection, Go, Run, Terminal and Help menu groups matching Workbench behavior.
- [ ] Preserve Workbench keyboard shortcuts and menu accelerators.
- [ ] Test `Cmd+W`, `Cmd+Q`, `Cmd+P`, `Cmd+Shift+P`, `Cmd+S`, `Cmd+F`, `Cmd+` and common editor combinations.
- [ ] Add native save/file dialogs and drag-and-drop forwarding.
- [ ] Add optional status/menu-bar item and window restore behavior.

**Gate:** native app behavior is coherent without stealing essential VS Code shortcuts.

## M5 — Feature compatibility

- [ ] Terminal creation, input, resize, colors, shell integration and process exit.
- [ ] xterm.js Canvas/WebGL renderer and high-DPI behavior on WKWebView.
- [ ] Local folder/workspace open, file watching and file permissions.
- [ ] Language servers (TypeScript, Python, C#, etc.) through extension host.
- [ ] Debugger launch/attach and debug adapter lifecycle.
- [ ] Extension install/update, built-in extensions, marketplace and auth.
- [ ] Copilot sign-in, inline completion, chat and tool-mediated operations where supported by the open-source build configuration.
- [ ] Settings Sync, Git, SCM authentication, credential storage and restart persistence.

**Gate:** publish a compatibility matrix. Do not describe support as 100% until each area has reproducible acceptance evidence.

## M6 — Packaging, update and release

- [ ] Build signed `.app`/DMG for arm64.
- [ ] Confirm resource path and executable permissions in the final `.app`.
- [ ] Add code signing/notarization and update mechanism.
- [ ] Audit third-party notices and license requirements.
- [ ] Define crash reporting/telemetry policy and privacy disclosures.
- [ ] Test clean install, upgrade, downgrade and removal without deleting user data unexpectedly.

**Gate:** release artifacts install on a clean supported macOS machine and pass smoke tests.
