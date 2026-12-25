# Technical review of the initial proposal

This document records corrections made while preparing the overlay.

| Initial assumption or snippet | Review result | Updated approach |
|---|---|---|
| Build `vscode-reh-web-darwin-arm64` | The current public VS Code build instructions show the `-min` Gulp target. | Use `vscode-reh-web-darwin-arm64-min`; verify output after the task. |
| Output is a sibling `vscode-reh-web-darwin-arm64` directory | Current official instructions run `./vscode-server-darwin-arm64-web/bin/code-server-oss`. | Use `vscode-server-darwin-arm64-web`. |
| Allocate a free port using `TcpListener::bind(127.0.0.1:0)`, drop it, then spawn | This introduces a time-of-check/time-of-use race. Another process can claim the port between release and server bind. | Pass `--port 0` to VS Code Server; parse the bound port from its documented startup output. |
| Treat a successful `TcpStream::connect` as proof that the VS Code server is ready | A different local process could be listening on that port. | Parse VS Code's explicit `Extension host agent listening on <port>` line. |
| Pass `--connection-token <secret>` on the command line | The secret can be visible in process argument listings. | Write a token file with restrictive permissions and pass `--connection-token-file`. |
| Use `Child::kill()` as the complete cleanup | The launched executable may spawn Node/runtime/PTY descendants. Killing only the direct process can orphan them. | Create a Unix process group, signal the group on app exit and reap the direct child. |
| Treat `code-server-oss` as a self-contained Tauri sidecar | The server launcher is part of a distribution folder and requires adjacent resources. | Bundle the complete folder as Tauri resources; launch the executable from that folder. |
| Set `csp: null` to make all WebView requests work | This disables CSP enforcement and is too broad as a default. | Use a restrictive CSP with localhost and WebSocket allowances; validate against real WKWebView behavior. |
| Assume the Web/REH build proves every extension works in WKWebView | A successful package build is not an acceptance test for every extension, debugger, terminal renderer or auth flow. | Validate these as separate acceptance areas. |

## Remaining review items before release

- Verify that Tauri's packaged resource layout is exactly `Contents/Resources/resources/vscode-server-web/` on macOS and adjust the resolver if needed.
- Confirm WKWebView accepts the final CSP while loading VS Code's workbench, workers, fonts, images and WebSockets.
- Test server startup failure, early child exit, app crash, force quit and repeated launch.
- Check that process-group termination also closes terminal PTYs and extension-host child processes.
- Add native menus and explicitly arbitrate `Cmd+W`, `Cmd+Q`, `Cmd+P`, `Cmd+Shift+P` and other Workbench shortcuts.
- Validate xterm.js Canvas fallback and WebGL behavior on the exact supported macOS/WKWebView versions.
- Decide how the app presents and records the applicable server license terms before public distribution.
- Confirm the final distribution's licensing, notices, telemetry defaults, update policy and extension marketplace/authentication behavior.
