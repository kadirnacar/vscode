# Multi-instance runtime ownership and crash recovery — v0.0.74

> **Historical implementation note — superseded by v0.0.76.** This document describes the brief per-Tauri-process REH design introduced by v0.0.74. The current design keeps separate Tauri application processes/window leases but shares one REH server and Workbench origin. Do not use the per-window server/port/connection-token layout below for current development. See [MULTI-INSTANCE-RUNTIME-V0.0.76.md](MULTI-INSTANCE-RUNTIME-V0.0.76.md).

## Goals

- Match desktop VS Code's File → New Window behavior by launching a separate Tauri application process.
- Give every Tauri process an independent REH server, process group, runtime lock, loopback port, connection-token file and per-session logs.
- Preserve the existing primary instance data layout so current installations do not require a destructive migration.
- Keep durable user settings and installed extensions available across application windows.
- Never stop a running sibling instance when another application process starts or exits.
- Recover orphaned REH process groups only after the corresponding instance lock becomes available and the existing executable/session identity checks pass.

## Instance identity and data layout

The original process has no `VSCODE_TAURI_INSTANCE_ID` environment variable and uses the existing Tauri app-data root as the primary runtime directory:

```text
~/Library/Application Support/com.kadirnacar.code-tauri/
├── runtime.lock
├── server-port
├── server-data/
├── logs/
├── connection-token
├── user-data/                 # shared durable VS Code settings/profile data
├── extensions/                # shared installed extension packages
└── instances/
    └── <uuid>/
        ├── runtime.lock
        ├── server-port
        ├── server-data/
        ├── logs/
        └── connection-token
```

The Tauri New Window command starts the current application executable with a fresh UUID in `VSCODE_TAURI_INSTANCE_ID`. The UUID is validated before it is used in a path. The primary layout remains unchanged; only additional application processes use `instances/<uuid>/`.

The shared `user-data` directory contains durable user settings and profiles. Installed extensions are read from the shared `extensions` directory. The macOS Keychain secret-storage integration retains the stable application identifier, so authentication secrets are not copied into per-instance runtime directories. Server-specific data, temporary connection tokens, stable Workbench ports and logs are never shared.

## Runtime lock ownership

Each instance acquires its own `flock(LOCK_EX | LOCK_NB)` on its own `runtime.lock`. The lock descriptor remains close-on-exec. A second launch of the same instance ID is rejected, while a New Window with a new UUID acquires an independent lock.

Each runtime record keeps the same `starting` / `running` / `stopped` state model, PID/PGID, session UUID and canonical server executable. Existing process-group matching and SIGTERM/SIGKILL escalation remain the recovery authority.

At startup, a new instance inspects the primary runtime directory and known secondary instance directories. It attempts to acquire each inactive sibling's lock:
- `WouldBlock` means the sibling process is active; leave its REH process group untouched.
- A successful lock acquisition invokes the existing verified recovery logic. An orphan is terminated only if its PID/PGID, session UUID, executable and process-table identity match.
- Malformed records or an unverified process group fail closed. Do not guess which process to terminate.

Each Tauri instance owns its `ServerProcess`. Quitting one app stops and reaps only that process's REH group. It must not release or rewrite another instance's lock.

## Workbench behavior

- File → New Window is intercepted in the Tauri-only BrowserHostService adapter and invokes the scoped `open_new_window` Rust command.
- The command accepts only the known Workbench profile/debug payload keys and starts a fresh Tauri process.
- File → Close Folder remains a same-WKWebView transition to an empty workspace. It preserves the current REH origin, connection token and unrelated query state.
- Normal browser builds retain their upstream popup/window behavior.

## Operator validation

From the VS Code repository root:

```bash
./tauri-shell/scripts/validate-overlay.sh
cd tauri-shell/src-tauri
cargo fmt --check
cargo test
cd ../..
./tauri-shell/scripts/build-web-runtime-macos-arm64.sh
./tauri-shell/scripts/copy-server-bundle.sh
cd tauri-shell
cargo tauri dev
```

Acceptance on macOS must cover:

1. Start the primary instance and open one folder.
2. Use File → New Window. Confirm that a second Tauri app process and native window appear, with a distinct instance UUID, REH port, token path, runtime lock and server process group.
3. Open a different folder in the second window. Confirm both Workbench sessions remain usable.
4. Change a user setting and install an extension in one window; verify availability from the other window.
5. Confirm GitHub authentication resolves through the existing Keychain integration in each window.
6. Quit the secondary window. Confirm only its REH process group stops and the primary window remains usable. Repeat in the opposite direction.
7. Repeat New Window more than once, then quit all windows and confirm no owned REH/Extension Host/PTY Host processes or listeners remain.
8. Terminate one Tauri parent process in a controlled test and verify that a later launch recovers only that instance's verified orphaned REH group.
9. Verify File → Close Folder empties the current window and another folder can be opened without restarting the app.

Do not use broad `pkill node` commands. Record instance UUID, runtime lock path, REH package commit/version, selected server package path, PID/PGID and exact command/test results.

## Known acceptance limits

The source implementation and regression fixtures are present in v0.0.74. No successful macOS build, Cargo test run or interactive runtime result is claimed until the operator supplies output from the commands above.

## Suggested Git commit

```text
feat(tauri): launch independent application instances for New Window

- route Workbench New Window to a scoped native Tauri command
- launch a fresh Tauri process with a validated instance UUID
- isolate per-instance REH runtime locks, ports, tokens, data and logs
- preserve shared durable user settings, extensions and Keychain secrets
- recover only inactive sibling runtimes using verified process ownership
- retain same-WebView Close Folder behavior and add regression fixtures
- update the roadmap and macOS multi-instance acceptance procedure
```
