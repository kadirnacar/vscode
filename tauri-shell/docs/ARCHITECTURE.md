# Architecture

## Target shape

```text
┌──────────────────────────────────────────────────────────┐
│ macOS application                                         │
│                                                          │
│  ┌──────────────────── Tauri v2 / Rust ────────────────┐  │
│  │ window lifecycle · local server process supervisor  │  │
│  │ token/data-directory setup · startup/exit handling   │  │
│  └─────────────────────────────────────────────────────┘  │
│                           │                               │
│                           ▼                               │
│  ┌──────────────────── WKWebView ──────────────────────┐  │
│  │ VS Code Workbench · Monaco · panels · web extensions│  │
│  │ http://127.0.0.1:<ephemeral-port>                    │  │
│  └─────────────────────────────────────────────────────┘  │
│                           │ HTTP + WebSocket              │
│                           ▼                               │
│  ┌────────────── VS Code REH web distribution ─────────┐  │
│  │ code-server-oss · Node runtime · extension host     │  │
│  │ PTY/terminal · language/debug adapters · file access│  │
│  └─────────────────────────────────────────────────────┘  │
└──────────────────────────────────────────────────────────┘
```

## Responsibilities

- **Tauri shell:** native window, app lifecycle, process supervision, local data paths, later native menus/file dialogs/shortcuts.
- **WKWebView:** renders the unmodified VS Code Web Workbench served by the REH package.
- **VS Code server package:** owns the web server, extension host and server-side capabilities. Its directory layout must be preserved.

## Why the REH web package

The desktop Electron renderer is not simply a web page that can be moved into another WebView. A local web/remote server package supplies a supported browser workbench and the server-side extension host. The initial implementation therefore avoids deleting Electron code or rewriting the main VS Code application.

## Why not `externalBin` for `code-server-oss`

Tauri's `externalBin`/sidecar feature is a good fit for an individual executable. The VS Code server artifact is a complete directory tree: the launcher relies on sibling runtime and resource files. Bundling just `bin/code-server-oss` as a sidecar would not preserve that tree. The prototype instead includes the full tree under Tauri `bundle.resources` and starts the packaged executable from its resource path using Rust `std::process::Command`.

This decision does not reject `tauri-plugin-shell`. A future small, purpose-built launcher binary could be packaged as a sidecar if there is a concrete advantage, but it should still resolve and launch the entire server distribution as a resource.

## Lifecycle

1. Resolve an explicit `VSCODE_TAURI_SERVER_DIR` first in debug builds; otherwise prefer development packages in the same order as `copy-server-bundle.sh` (current adjacent Gulp output, CI-renamed sibling, checkout-local Gulp output, checkout-local renamed output). Release builds use only the bundled resource directory.
2. Create an app-private data directory (`0700` on Unix).
3. Write the randomly generated token to a `0600` file.
4. Start `code-server-oss` on `127.0.0.1` and request port `0`.
5. Parse the actual bound port from the stable startup line `Extension host agent listening on <port>`.
6. Navigate WKWebView to the localhost origin with the standard `tkn` query parameter.
7. On application exit, signal the server's process group and reap the direct child.

## Tauri IPC and Workbench response CSP

The REH server creates the Workbench document's `Content-Security-Policy` response header in `src/vs/server/node/webClientServer.ts`. That header governs the page navigated to by WKWebView at the loopback HTTP origin. The policy declared in `tauri.conf.json` belongs to the Tauri frontend asset context and must not be treated as an additive override of the REH server's HTTP response. A Tauri-only source adapter adds the Tauri IPC custom-protocol sources to `connect-src` when the Rust launcher sets `VSCODE_TAURI_ENABLE_IPC_CSP=1` on the managed REH child process. All ordinary non-Tauri REH launches keep the upstream CSP.

## Data ownership across application windows

All Tauri application processes attach to one app-wide REH server and one stable loopback origin. The shared `server-port`, `connection-token`, `server-data`, `logs`, `user-data` and `extensions` live under the Tauri app-data root. A single persistent origin is essential because browser-side IndexedDB/localStorage state is origin-scoped; assigning each New Window a different port would make each WKWebView appear to have a fresh profile. The REH connection token remains stable across server restarts so already-open WebViews can reconnect without an origin change.

Each native Tauri process has its own UUID and an independent window lease. The primary uses `window.lock` at the app-data root for backward compatibility; secondary processes use `instances/<uuid>/window.lock`. The root `runtime.lock` belongs to the shared REH server, not to an individual Tauri window. A short app-wide registry lock serializes lease acquisition with the last-window shutdown decision.

## Workspace navigation

File → Close Folder uses the upstream `workbench.action.closeFolder` command. In Tauri, an empty-workspace request navigates the existing WKWebView to the authenticated REH origin with `ew=true`. File → New Window remains a separate Tauri application process via the scoped `open_new_window` command. The authoritative behavior and runtime acceptance contract is [WORKBENCH-WORKSPACE-NAVIGATION.md](WORKBENCH-WORKSPACE-NAVIGATION.md).

The Tauri-only BrowserMain startup-stage wrapper measures DOM readiness, IndexedDB, profile, workspace, storage and user-data initialization. It emits start/completion/failure records only when `__TAURI__` is present; the original asynchronous operations and errors are preserved.

## Workbench Reload Window

The upstream `workbench.action.reloadWindow` command remains the Workbench authority and calls `BrowserHostService.reload()`. In Tauri only, the build patcher bounds the awaited storage shutdown flush to five seconds with `raceTimeout`; a rejected flush is logged, and a still-pending flush produces a timeout warning before the current WKWebView is reloaded. The ordinary browser branch retains upstream behavior and waits for the complete flush. If the Tauri timeout fallback is used, an in-flight storage write may not have completed before navigation; this is a liveness fallback, not a durability guarantee or a storage-layer fix.
