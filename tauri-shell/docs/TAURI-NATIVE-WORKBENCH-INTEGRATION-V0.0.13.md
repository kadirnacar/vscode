# Tauri Native Workbench Integration — v0.0.13

## Scope

This increment is based on `vscode-tauri-port-overlay-v0.0.12.zip` and addresses two desktop-shell gaps:

1. VS Code Workbench external links did not reach the macOS default browser/mail handler.
2. Browser Workbench file dialogs used Web File System Access or the simplified Quick Pick instead of native macOS panels.

The runtime supervisor, `runtime.lock`, crash recovery, server launch arguments, native menu structure, server bundle layout, Copilot product configuration, and extension runtime are intentionally unchanged.

## Tauri shell changes

- `withGlobalTauri` is enabled so the localhost Workbench can call the registered Dialog plugin API through `window.__TAURI__.dialog`.
- A narrow remote capability applies only to `http://127.0.0.1:*` and grants `dialog:allow-open`, `dialog:allow-save`, and `dialog:allow-message` (the latter covers the dialog plugin's Yes/No `ask` API), plus the app-defined `allow-open-external-url` permission. The custom permission explicitly exposes only `open_external_url`; no blanket `core:default` permission is granted.
- A Rust `open_external_url` command accepts only `http`, `https`, and `mailto` URLs, rejects credentials and malformed targets, and refuses to open the active Workbench origin externally. On macOS it invokes `/usr/bin/open` without a shell.
- No broad shell plugin or filesystem plugin permission is added.

## Workbench changes

Run `patches/apply-workbench-integration.py` from the VS Code checkout root (or pass the checkout path as its argument). It patches:

- `src/vs/workbench/services/dialogs/browser/fileDialogService.ts`
- `src/vs/workbench/services/dialogs/browser/abstractFileDialogService.ts`
- `src/vs/workbench/browser/window.ts`

The file dialog bridge uses the native dialog API only when the requested scheme is `file` or `vscodeRemote`; other schemes keep their existing behavior. Selected native paths are converted using the Workbench `pathService.defaultUriScheme` and the current remote authority, preserving the server-side filesystem URI contract. File/folder/workspace opens continue through the existing `hostService` and `editorService` flow.

Tauri's open dialog supports either files or directories per invocation. The combined “Open File or Folder” command therefore presents a native Yes/No choice first, then opens the corresponding native panel. Multi-file selection and save filters are passed through.

## Apply

Extract this overlay outside the checkout, then run:

```bash
cd /Volumes/Veri/github/vscode-tauri-port
/path/to/vscode-tauri-port-overlay-v0.0.13/apply-overlay.sh "$PWD"
```

Review the resulting diff before building:

```bash
git status --short
git diff --check
git diff --stat
```

The application script is idempotent for the Workbench TypeScript markers. It copies the overlay's `tauri-shell/` tree into the checkout and does not delete existing server resource files.

## Operator validation

Static overlay validation:

```bash
./tauri-shell/scripts/validate-overlay.sh
```

Rust and runtime validation (run by the operator on macOS):

```bash
cd tauri-shell/src-tauri
cargo test
cd ..
cargo tauri dev
```

Build the VS Code web bundle using the project's established macOS workflow after reviewing the TypeScript diff.

## Acceptance matrix

| Test | Expected result |
|---|---|
| Command Palette: Open File | macOS native file panel; selected file opens in Workbench |
| Command Palette: Open Folder | macOS native directory panel; selected workspace opens |
| Open Workspace from File | Native panel filters `.code-workspace`; selected workspace opens |
| Open File or Folder | Native Yes/No choice, then native file or directory panel |
| Open Multiple Files | macOS panel returns multiple files and Workbench opens them |
| Save As / Save Dialog | macOS native save panel; returned URI remains on configured filesystem scheme |
| File → Open Folder… | Existing native menu path remains functional |
| HTTPS link | Opens in macOS default browser |
| HTTP link | Opens in macOS default browser |
| mailto link | Opens in macOS default mail handler |
| Active Workbench localhost origin | Is not sent to external browser |
| Unsupported URL scheme | Rejected by Rust command |
| GitHub login and Copilot chat | Previously accepted behavior remains intact |
| Normal quit and crash recovery | Previously accepted supervisor behavior remains intact |

## Validation honesty

This archive was prepared from the v0.0.12 overlay in the packaging environment. The Workbench patch script was exercised against synthetic source fixtures to verify anchor matching and idempotent insertion. The actual VS Code TypeScript build, Rust compilation, Tauri runtime, and macOS panel/browser behavior have not been run here; they remain operator acceptance tests.
