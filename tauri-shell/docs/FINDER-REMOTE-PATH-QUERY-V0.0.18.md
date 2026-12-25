# Finder remote path query correction — v0.0.18

## Root cause

The v0.0.17 Finder bridge serialized `folder` and `workspace` query values as `file:///...` URIs. That is incorrect for this application: the Workbench is connected to the locally hosted server through a `vscode-remote` authority. VS Code's browser `WorkspaceProvider` treats a query value beginning with `/` as a path on the configured remote authority. A `file://` URI does not enter that branch and is interpreted as a local file URI instead.

This caused Finder folder opens to reach the Explorer with the wrong resource scheme and could leave a blank Workbench when Finder used Open With for folders or `.code-workspace` documents. Files opened through the `payload` route also received an incorrect common-parent context.

## Correction

- `folder` receives the canonical absolute POSIX path, e.g. `/Users/name/Projects/example`.
- `workspace` receives the canonical absolute `.code-workspace` path.
- The optional common-parent `folder` for file payloads receives the same absolute path form.
- `query_pairs_mut().append_pair` performs URL query encoding; when parsed by the Workbench, spaces and Unicode characters are restored as path characters.
- File `payload` entries continue to use absolute `vscode-remote://<host>:<port>/...` URIs.

## Acceptance

1. Drag a folder from Finder onto the app window: the Explorer should show the folder as the workspace root.
2. Finder → Open With → Code - OSS (Tauri) for a folder: the existing Workbench should load that folder.
3. Finder → Open With → Code - OSS (Tauri) for a `.code-workspace` file: the workspace should load.
4. Open a source file through Finder: it should open in an editor and retain its parent folder context when supported.
5. Open multiple files from the same and different directories: every file should open; a common parent is passed only when all selected files share it.
6. Confirm the Workbench connection token and persistent server port remain unchanged.

Static tests assert that folder/workspace query values are absolute paths and are not `file://` URIs. Runtime behavior must still be verified on macOS.

## Open With cold-start note

The Rust shell queues Launch Services paths while the server is starting and applies the Workbench navigation after the server URL becomes available. The folder/workspace query values are now paths on that remote authority, which is the VS Code browser Workbench contract. If a cold-start Open With attempt still shows a blank window after this change, capture the current session `server-stdout.log`, `server-stderr.log`, the `runtime.lock` record (redact any token-like values), and verify the active target's query parameter names without sharing the connection token.
