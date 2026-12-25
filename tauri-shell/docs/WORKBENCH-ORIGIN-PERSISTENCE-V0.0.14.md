# Workbench origin persistence — v0.0.14

## Problem

The Tauri supervisor passed `--port 0` to the VS Code Web/REH server on every launch. The operating system therefore selected a new ephemeral listening port. The Workbench URL is `http://127.0.0.1:<port>/?tkn=...`; changing the port changes the browser origin even though the host and scheme remain the same.

Browser-managed Workbench state such as theme selection and extension enablement is origin-scoped. The persistent `user-data` and `extensions` directories do not, by themselves, make IndexedDB/Web Storage shared between different origins.

## Change

- On first launch, Tauri temporarily reserves an OS-assigned loopback port, records it in `<app_data_dir>/server-port`, applies private file permissions, and then starts the server on that port.
- Subsequent launches read and reuse the recorded port.
- If the saved port is invalid or already occupied, startup fails closed. It does not silently select a new port and create another Workbench origin.
- The current per-launch connection token remains in the URL query string. Query changes do not change the origin.
- Existing `user-data`, `extensions`, runtime lock, crash recovery, and server logs paths are unchanged.

## Operator recovery if the port is occupied

Inspect the saved port:

```bash
APP_DATA="$HOME/Library/Application Support/com.kadirnacar.code-tauri"
PORT="$(cat "$APP_DATA/server-port")"
echo "Workbench port: $PORT"
lsof -nP -iTCP:"$PORT" -sTCP:LISTEN
```

Stop only the unrelated process that owns the port. Do not delete `server-port` as a routine fix: changing it changes the Workbench origin and makes browser-side state appear to reset. Remove the file only when deliberately creating a new Workbench origin/profile.

## One-time migration note

The previous random-port launches may have created browser state under several old origins. A new stable port is a new origin, so theme/icon preferences may need to be selected once more after this update. After that first selection, subsequent launches should reuse the same origin and preserve those preferences. Installed extension files in the existing `extensions` directory are not deleted or reinstalled by this change.

## Acceptance

1. Launch Tauri and note `server-port` and the Workbench URL port.
2. Select a dark color theme and enable VSCode Icons.
3. Quit with Cmd+Q and launch again.
4. Verify `server-port` is unchanged and the Workbench restores both selections.
5. Repeat a second restart to ensure the state remains stable.
6. Confirm a port collision fails with a clear diagnostic instead of silently rotating the origin.

Rust unit tests cover one-time allocation/reuse, invalid port metadata, and occupied-port fail-closed behavior. The user must run `cargo test` and the macOS Workbench restart acceptance on the development Mac.
