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

File → Close Folder keeps the upstream `workbench.action.closeFolder` action. Its source path is CloseWorkspaceAction.run() → IHostService.openWindow({ forceReuseWindow: true }) → BrowserHostService.doOpenEmptyWindow() → direct same-WKWebView URL assignment to the token-preserving `ew=true` route. The Tauri force-reuse route deliberately does **not** await BrowserLifecycleService expected shutdown or the IndexedDB storage flush: the operator's trace showed that the shutdown flush could remain pending and prevent navigation, while the previously working Close Folder implementation navigated directly. URL parsing, payload preservation, URL construction and assignment are logged as separate stages so a future stop can be isolated precisely. The URL helper retains the existing REH origin, `tkn` connection token and unrelated query state. Generic browser behavior and non-Tauri server-distro sessions remain unchanged.

The native Tauri menu relays the MenuRegistry MenuItemAction callback through a Rust native-item-ID/action-token map and the `tauri-native-menu-command` event. The route patcher must verify the implementation behind its marker and migrate old marker-tagged code; the marker alone is not proof that the direct route is present. The host-route patcher verifies the navigation helper file exists and adds its BrowserHostService import; it must not require the helper call to pre-exist in that file. Its clean-checkout fixture follows the same order as the build pipeline: single-WebView navigation patch, independent-process New Window patch, then direct Close Folder host route. Local validation, rebuilt REH output inspection and macOS runtime acceptance are tracked in the current Close Folder roadmap gate.

## New Window and process ownership

The upstream `workbench.action.newWindow` Action2 and MenuRegistry callback remain the authority. The Tauri-only BrowserHostService adapter translates the original host request to the scoped Rust `open_new_window` command, which launches the current Tauri executable as a separate process with a fresh UUID window lease and allowlisted Workbench metadata. The new process attaches to the existing shared REH endpoint and opens its own WKWebView at the same authenticated origin with an empty workspace; it does not start a second REH server or alter the originating window.

On application exit, a Tauri process releases its own window lease before the registry-guarded sibling scan. If siblings remain, its `ServerProcess` detaches local Child/runtime-lock handles without terminating the shared server. The registry guard is retained through the last-window stop decision, so simultaneous exits cannot both leave an orphaned REH process. A successful stop releases the shared root runtime lock before the registry guard, allowing a new window to start immediately. Registry/lease uncertainty fails closed and preserves the backend. REH stdout/stderr use durable per-session log files rather than pipes owned by the first Tauri process, so the shared server can continue writing after its original window exits.

The native File menu retains only the canonical `workbench.action.closeFolder` action when same-label duplicates are resolved. Upstream VS Code/Workbench behavior remains the authority; only narrow Tauri host, navigation and lifecycle adapters are added.
