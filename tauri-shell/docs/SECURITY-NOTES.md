# Security notes for the prototype

- Bind the REH web server to `127.0.0.1` only. Never silently switch to `0.0.0.0`.
- Keep a random per-launch token enabled. Do not use `--without-connection-token` for this desktop shell.
- Prefer `--connection-token-file` over a token argument. Create the token file inside an app-private directory and restrict Unix permissions.
- The token still appears in the local Workbench URL as `?tkn=...`, as required by the VS Code client protocol. Do not log the full URL or token.
- Keep user settings, extension storage and server data separate from another VS Code installation.
- Do not set Tauri CSP to `null` just to make the Workbench load. Test and scope the required localhost, WebSocket, blob worker and asset sources.
- Avoid broad shell-plugin permissions. The initial Rust backend directly launches one resolved executable from the packaged server resource directory.
- Do not enable remote network exposure, reverse proxying, tunnels or unauthenticated server mode without a separately reviewed threat model.
- Review server license acceptance, telemetry defaults, extension marketplace/auth providers and distribution notices before release.

## v0.0.59 macOS Keychain extension secret storage

- In the Tauri target, Workbench ISecretStorageProvider calls are sent to four dedicated Rust commands and stored in the user's macOS Keychain. Each extension secret is a separate Keychain generic-password item; the index contains secret-storage keys only, never secret values.
- Do not add a transparent/localStorage fallback for Tauri. Normal browsers and non-Tauri REH sessions retain the upstream provider-selection path.
- The custom allow-secret-storage permission is restricted to the main window and http://127.0.0.1:*; it grants no filesystem, shell, or general Keychain command access.
- Never log secret values, access tokens, or the Workbench tkn value. Rust command errors may identify the operation but must not include the supplied value.
- macOS Keychain items trust the application code identity that created them. Never use an allow-all ACL or a plaintext fallback to hide a repeated prompt.
- Tauri macOS development runs through the stable-signing runner described in `docs/KEYCHAIN-ACCESS-SETUP.md`. Keep one local code-signing identity and bundle identifier across rebuilds so the Keychain recognizes the application.
- Existing items created by a previous ad-hoc binary may require a one-time approval for the stable signer. Authorize only Code - OSS (Tauri) with Always Allow; do not authorize all applications. A changed signing identity may require approval again.

## v0.0.57 server-distro authentication activation

- Only the Web `server-distro` runtime changes the default-account provider activation request from Immediate to normal startup-ordered activation.
- Desktop remote and other environments keep the existing activation behavior. This does not bypass authentication, store tokens differently, widen Tauri permissions, or disable built-in Chat/Agents/Agent Host/MCP features.
- Keep the upstream AuthenticationService provider-registration timeout intact; diagnose extension activation failures rather than concealing them by waiting longer.

## v0.0.56 Tauri IPC Content Security Policy

- The Workbench HTML is served by the localhost REH HTTP server and receives its own CSP response header from `webClientServer.ts`. Do not assume that the CSP in `tauri.conf.json` replaces or extends this response header.
- The Tauri overlay adds only the Tauri IPC connect sources (`ipc:` and `http://ipc.localhost`) and only when the Rust-owned server process receives `VSCODE_TAURI_ENABLE_IPC_CSP=1`.
- Normal REH/browser launches must not receive this environment flag and must retain the upstream `connect-src` policy.
- Do not solve the IPC error with `connect-src *`, `default-src *`, CSP disabling, or broader Tauri plugin permissions.

## v0.0.13 native bridge

- The remote Dialog plugin capability is scoped to the `main` window and the app's `http://127.0.0.1:*` Workbench origin. It grants only the Dialog open/save/message commands, not `core:default`; do not broaden it to public origins.
- Expose only the Dialog plugin's open, save and message APIs to the Workbench; do not add a general filesystem or shell plugin.
- External URL dispatch is a narrow Rust command allowlisting HTTP, HTTPS and mailto. It rejects URL user-info and the active Workbench origin, and launches `/usr/bin/open` without invoking a shell.
- Keep the VS Code Workbench's external URL bridge restricted to HTTP/HTTPS and mailto. Other schemes must continue through their existing application protocol path or be rejected by the backend.
- Native dialog selections are converted into the Workbench's configured URI scheme and remote authority; do not return arbitrary `file://` URIs when the active server expects `vscode-remote://` resources.


## v0.0.13 — Native Workbench integration

- The localhost Workbench receives only the dialog plugin's open/save/message permissions plus the narrowly scoped `allow-open-external-url` application command permission.
- `open_external_url` validates schemes, rejects credentials, blocks the active Workbench origin, and invokes `/usr/bin/open` without a shell.
- No `core:default`, shell plugin, or broad filesystem permission is granted.


## v0.0.15 macOS integration

- Finder file associations are limited to declared document extensions, `.code-workspace`, and the `public.folder` Open With handler. Source formats are registered as alternate handlers; the app does not claim ownership of ordinary source-file defaults.
- Finder and drag/drop paths are canonicalized before use. Missing paths in mixed batches are ignored; a batch with no valid path is rejected. Files are opened through the fixed local Workbench origin using `vscode-remote` payload URIs, not by exposing a general filesystem API to the WebView.
- The notification plugin permission is scoped to the `main` window and the localhost Workbench origin. The plugin owns its injected Notification Web API adapter; do not replace `window.Notification`, because the plugin guest binding delegates to that global. No shell, arbitrary filesystem, or external network permissions are added.
- The standard Dock reopen behavior reuses the existing single Workbench/server instance. Closing the main window hides it; Cmd+Q remains the explicit exit path and invokes process-group cleanup.
