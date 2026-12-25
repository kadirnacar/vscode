# macOS System Integration — v0.0.15

## 1. Finder file and folder opening

The macOS application bundle declares Launch Services associations via `bundle.fileAssociations`:

- `.code-workspace` is an owned custom document type (`com.kadirnacar.code-workspace`) and an Editor.
- Common source, configuration, markup, data, and text extensions are registered as alternate Editor handlers so they appear in Finder's Open With menu without claiming default ownership of ordinary source files.
- `public.folder` is registered as an alternate folder handler. Finder's normal double-click folder navigation remains unchanged; use Open With or drag a folder onto the app/Dock icon to open it in Code - OSS.

`RunEvent::Opened { urls }` handles Launch Services file/folder opens on macOS. The paths are queued if the Workbench server is still starting, then routed into the existing single WebView.

Folders use the Workbench `folder` query. `.code-workspace` files use `workspace`. Source files use the documented VS Code Web payload form: a `payload` JSON pair whose `openFile` value is a `vscode-remote://<host>:<port>/<absolute path>` URI. The URL is built with `serde_json` so Unicode, spaces, quotes, and backslashes are encoded safely. The persisted Workbench token and port are preserved.

A Finder batch containing only ordinary files sends one `openFile` payload entry per file, including files from different directories. When all selected files share a parent, that folder is also supplied as the workspace context. If a batch contains a workspace file, the workspace is preferred; otherwise, if it contains a folder, the first folder is preferred over mixed ordinary files.

## 2. File associations and registration

Tauri writes the bundle's `fileAssociations` into the macOS bundle metadata (`CFBundleDocumentTypes`, exported UTI metadata, and `LSItemContentTypes`). These declarations are present only in the generated `.app` bundle; `cargo tauri dev` does not register Finder associations.

After staging the matching Web/REH server bundle, build the installable app from the `tauri-shell` directory:

```bash
cd /Volumes/Veri/github/vscode-tauri-port/tauri-shell
cargo tauri build --bundles app
```

Copy the generated `Code - OSS (Tauri).app` from `src-tauri/target/release/bundle/macos/` into `/Applications` (replace the previous version). Then return to the repository root and register the installed bundle with Launch Services:

```bash
cd /Volumes/Veri/github/vscode-tauri-port
APP_PATH="/Applications/Code - OSS (Tauri).app"
./tauri-shell/scripts/register-macos-associations.sh "$APP_PATH"
```

For `.code-workspace`, rank `Owner` requests default ownership. Other code/text formats use `Alternate` so users retain their existing default editors. If Launch Services does not immediately refresh, log out/in or re-register the app; do not reset user data.

## 3. Finder drag-and-drop

The main window keeps Tauri's native drag/drop handler enabled. `WindowEvent::DragDrop(Drop { paths, .. })` routes files and folders through the same path selection and URL construction used by Finder `Opened` events. Dropped items are canonicalized before navigation; missing items are ignored in mixed batches and an all-invalid batch fails closed.

## 4. Dock, application menu, and lifecycle

- The existing `icon.icns` remains the macOS Dock/application icon.
- Clicking the Dock icon emits `RunEvent::Reopen`; the main WebView is unminimized, shown, and focused.
- Closing the last main window hides it instead of destroying the server. The Dock icon remains available; Cmd+Q still exits and uses the established process-group shutdown/runtime-lock path.
- The native app menu retains About, Services, Hide, Hide Others, Show All, and Quit.
- File menu includes Open File, Open Folder, and Open Workspace. Edit and Window menus retain native macOS items.

A custom contextual Dock menu is intentionally not included. Tauri 2 does not expose the Dock tile menu through its public menu API; adding an `NSApplication` delegate override would be a separate Objective-C/objc2 integration and risks conflicting with the event-loop delegate owned by Tauri.

## 5. System notifications

The Rust `tauri-plugin-notification` is registered and the narrow main capability adds `notification:default`. Its own page-load initialization injects the `Notification` Web API adapter into the Tauri WebView; the Workbench and extensions can use the normal browser `Notification` API without a second global override. The app menu contains a test notification item that checks permission and sends a native notification through the plugin.

Tauri's current notification plugin requires Rust 1.94 or newer, so the package MSRV is updated from 1.77.2 to 1.94.

## 6. Native keyboard shortcuts

| Menu command | macOS shortcut |
|---|---|
| File → Open File | Cmd+O |
| File → Open Folder | Cmd+Option+O |
| File → Open Workspace | Cmd+Option+Shift+O |
| View → Reload Workbench | Cmd+R |
| File → Close Window | Cmd+W |
| Application → Quit | Cmd+Q |

The Command Palette's standard VS Code shortcuts (such as Cmd+Shift+P) remain Workbench-owned.

## 7. Installed-app acceptance checklist

1. Install the built `.app` in `/Applications` and run the Launch Services registration helper above.
2. In Finder, use Open With on a `.ts` or `.py` file and select Code - OSS (Tauri). Use Get Info → Open With → Change All only if you explicitly want to make it the default editor for that extension.
3. Double-click a `.code-workspace` file after registration; verify the existing app receives the workspace-open request. Folder association is alternate, so use Finder Open With or drag a folder onto the app/Dock icon.
4. Drag one file, multiple files from different folders, a folder, and a `.code-workspace` file onto the app window. Verify individual files open as editors, folder opens as a workspace, and workspace file opens as a workspace.
5. Close the main window with the red close control, click the Dock icon, and verify the same Workbench returns. Verify Cmd+Q still exits and releases the owned server process group.
6. Use Code - OSS → Send Test Notification… and allow macOS notification permission. Confirm a system notification arrives. Then trigger a Workbench browser `Notification` and verify it uses the native notification service.
7. Test Cmd+O, Cmd+Option+O, Cmd+Option+Shift+O, Cmd+R, Cmd+W, and Cmd+Q.

## Validation boundary

`validate-overlay.sh` checks the Rust source markers, config metadata, file associations, capability entries, the dialog/URL patch syntax, and patch idempotence against a synthetic Workbench fixture. It does not compile Rust or VS Code TypeScript and cannot test Launch Services, Finder, Dock, or macOS notification permission. These require operator acceptance on macOS.
