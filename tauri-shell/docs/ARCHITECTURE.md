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

## Data separation

The app uses isolated paths for `server-data`, `user-data`, `extensions`, `logs` and `connection-token`. Existing VS Code profiles are not reused or overwritten.

## Single-WebView workspace navigation

The REH browser bootstrap normally creates workspace URLs for browser windows and may replace the query string when opening an empty window, folder or workspace. The Tauri shell has one persistent WKWebView authenticated by the `tkn` query parameter. Its REH `WorkspaceProvider` therefore uses a Tauri-only URL adapter when `window.__TAURI__` is present: it replaces only the workspace route parameters (`folder`, `workspace`, `ew`, `payload`) and retains the authenticated origin, connection token and unrelated query state. Normal browser deployments continue to use the existing upstream URL behavior.

The Tauri layer owns native application lifecycle, server process supervision, IPC and macOS integrations. The product currently owns one native window and one WKWebView: a Workbench New Window request is translated to an empty-workspace navigation in that same window. The Tauri-only BrowserHostService adapter marks that operation as a reuse so the expected Workbench shutdown lifecycle completes before the URL change. The native File menu retains only the canonical `workbench.action.closeFolder` action when same-label duplicates are resolved. Upstream VS Code/Workbench/extension behavior is treated as an external runtime dependency; unrelated product bugs are not modified as part of the Rust/Tauri workstream.
