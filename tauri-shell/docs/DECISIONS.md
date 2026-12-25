# Architecture decision records

## ADR-001 — Keep upstream VS Code source intact

**Decision:** Add the desktop port as a top-level `tauri-shell/` project. Do not remove or replace Electron files, `cli/`, `copilot_shim/`, the existing build scripts or upstream package configuration.

**Reason:** This preserves upstream mergeability and permits comparison with official builds. It also reduces the risk of breaking unrelated desktop, web or CLI workflows.

## ADR-002 — Use the Web/REH server build as the first host

**Decision:** Build the current `vscode-reh-web-darwin-arm64-min` target. A local Gulp invocation writes `../vscode-reh-web-darwin-arm64/bin/code-server-oss`; the Azure pipeline subsequently renames that folder to `../vscode-server-darwin-arm64-web`. Local scripts must use the pre-rename path unless the rename was performed explicitly.

**Reason:** The official current build instructions identify this target and output layout. The Web/REH route preserves the existing Workbench and server-side extension architecture rather than attempting to embed Electron into WKWebView.

## ADR-003 — Package the full server distribution as a resource

**Decision:** Preserve the complete server directory under `src-tauri/resources/vscode-server-web/` and bundle it with Tauri `bundle.resources`.

**Reason:** The launcher depends on adjacent server/runtime files. Packaging only the launcher as a sidecar would not preserve the distribution layout.

## ADR-004 — Use an OS-selected port (`--port 0`)

**Decision:** Ask VS Code Server to bind port 0 and parse its actual port from stdout.

**Reason:** This avoids the race in the previous draft where Rust bound an ephemeral port, closed the listener, and only then started the server. It also avoids confusing a successful TCP connection to an unrelated process with server readiness.

## ADR-005 — Keep the connection token out of process arguments

**Decision:** Store the random token in a permission-restricted file and pass `--connection-token-file`; append it to the local Workbench URL using `?tkn=`.

**Reason:** VS Code documents the token-file option as a way to keep the secret out of process listings. The app-data parent is private on Unix.

## ADR-006 — Supervise the server from Rust

**Decision:** Start the packaged server from Rust and create a Unix process group for it. On app exit, terminate the group and wait for the child.

**Reason:** The Tauri process owns the server lifecycle. Killing only the direct wrapper process can leave Node or PTY descendants behind.

## ADR-007 — Do not disable CSP globally

**Decision:** Keep a restrictive CSP with explicit localhost and WebSocket allowances; do not set CSP to `null` as a shortcut.

**Reason:** A dynamically assigned local port needs a bounded port wildcard, but disabling CSP entirely would weaken the security boundary. The policy must be tested against actual WebView runtime behavior and tightened afterward.
