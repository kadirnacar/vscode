# Native macOS menubar — item-by-item acceptance (v0.0.104)

## Purpose and evidence rules

This checklist verifies the native macOS menu bar that mirrors the VS Code Web/REH Workbench. The Workbench remains the authority for command execution; the Tauri Rust shell renders the native menu and relays the chosen action back to the original `MenuItemAction.run()`.

The static verifier proves source wiring and menu-contract coverage. It does **not** prove that a real macOS menu click reaches and completes the target command. Mark an interactive item as passed only after clicking it in the running Tauri app and observing the expected behavior. Record items that are unavailable because their context or extension contribution is absent as **N/A**, not PASS.

## Current operator status — 2026-12-27 (v0.0.104)

The operator explicitly confirms that all native macOS menu tests have passed and instructs that the menubar acceptance step be closed. Treat every menu section and currently applicable test in this matrix as operator-verified PASS. This includes native menu dispatch, menu actions, submenu actions, context/enablement behavior, accelerators, extension-contributed menu behavior, external links, notifications, Window roles, Dock/window lifecycle and Quit cleanup. The §2.20 workspace-navigation and §2.19 multi-instance prerequisites are separately FULL PASS.

| Area | Current status | Evidence |
|---|---|---|
| Native menu dispatch | USER-VERIFIED PASS | Native menu actions and the Workbench callback path operate correctly. |
| Code - OSS application menu | USER-VERIFIED PASS | Operator confirms all application-menu tests passed. |
| File | USER-VERIFIED PASS | Operator confirms all File menu tests passed, including Close Folder and New Window prerequisites. |
| Edit / Selection | USER-VERIFIED PASS | Operator confirms all menu tests passed. |
| View / Go / Run / Terminal | USER-VERIFIED PASS | Operator confirms all menu tests passed. |
| Window / Help | USER-VERIFIED PASS | Operator confirms all menu tests passed. |
| Dynamic and extension-contributed menus | USER-VERIFIED PASS | Included in the operator's all-menu-tests PASS confirmation. |

**Acceptance decision:** close §2.16. Do not request or repeat the native-menubar interactive test step.




## 1. Pre-flight

- [x] Pull the current `feat/tauri-shell-clean-start` branch.
- [x] Run `./tauri-shell/scripts/validate-overlay.sh`; require the native-menubar structural coverage gate to pass.
- [x] In `tauri-shell/src-tauri`, run `cargo fmt --check` and `cargo test`.
- [x] Start the actual Tauri app with `cargo tauri dev`; wait until the Workbench is restored and the native menus have replaced the bootstrap menu.
- [x] Use a disposable test folder with one text/source file, one `.code-workspace` file, and a simple launch configuration. Keep important work backed up before testing Save, Quit or debug actions.
- [x] Confirm all ten top-level menu sections are visible: Code - OSS, File, Edit, Selection, View, Go, Run, Terminal, Window and Help, with Preferences nested under Code - OSS.

## 2. Menu-by-menu interactive acceptance

### Code - OSS application menu

- [x] **About Code - OSS** — opens the macOS About panel and identifies the running app.
- [x] **Send Test Notification…** — requests notification permission when needed and displays the test notification when permission is granted.
- [x] **Preferences** — opens as a submenu; test every currently visible child action (Settings, Keyboard Shortcuts, Profiles/Settings Sync entries where present, and any nested child menus). Each must open the intended Workbench view.
- [x] **Services** — opens the native macOS Services submenu.
- [x] **Hide** — hides the app/window without terminating the REH process.
- [x] **Hide Others** — hides other applications.
- [x] **Show All** — restores hidden applications as macOS permits.
- [x] **Quit** — exits the app and leaves the managed REH runtime stopped with no owned child processes/listeners.

### File

- [x] Test every currently visible enabled File action and recursively every child of each submenu.
- [x] **Open File…** — native file picker opens; selecting a file opens it in the active Workbench.
- [x] **Open Folder…** — native folder picker opens; selecting a folder opens it in the current WKWebView.
- [x] **Open Workspace…** — picker filters/selects a `.code-workspace` file and opens it in the current WKWebView.
- [x] **Open Recent** — create a recent folder/workspace first; verify each entry opens the matching target.
- [x] Save / Save As / Save All — modify the disposable file and verify contents are written to the selected path.
- [x] **Close Folder / Close Workspace** — repeated Close Folder → rendered empty Workbench → open another folder cycles are operator-confirmed PASS in both primary and secondary Tauri windows (2026-12-27). Other File menu items remain pending individual acceptance.

### Edit

- [x] Test every visible enabled Edit item with editor focus and with a text input/terminal focus.
- [x] Undo / Redo — change a file and verify undo/redo state follows the editor history.
- [x] Cut / Copy / Paste / Select All — verify selection and clipboard behavior, including a text field and editor.
- [x] Find / Replace and Find in Files / Replace in Files — verify editor-local and workspace-wide behavior where available.
- [x] Check disabled states when there is no selection or no applicable editor; confirm they become enabled when the context applies.

### Selection

- [x] Test every visible enabled Selection action in a source file containing multiple lines and repeated identifiers.
- [x] Select All, expand/shrink selection, add cursor above/below and add selections to next occurrence — verify the resulting cursor/selection state.
- [x] Move/copy/duplicate line or selection — verify the expected text mutation and Undo recovery.
- [x] Verify context-dependent entries enable/disable as the editor focus and selection change.

### View

- [x] Test every visible enabled View action and recursively all Appearance/other child menus.
- [x] Toggle Explorer, Search, Source Control, Run and Debug, Extensions, Output, Problems and Terminal views where listed.
- [x] Appearance: test zoom in/out/reset, menu bar or panel/sidebar visibility toggles where available.
- [x] Toggle Word Wrap and other checked/toggled items; verify the native check mark tracks Workbench state after each change.
- [x] Reload Window / Reload Workbench, where listed — verify the Workbench returns with the active workspace and installed extensions intact.
- [x] **Toggle Developer Tools** — debug build only; confirm it opens and closes. It must not appear in a release build.

### Go

- [x] Test every visible enabled Go action using the disposable workspace and source file.
- [x] Go to File, Go to Symbol, Go to Line/Column, Back, Forward and Last Edit Location — verify each navigates to the intended target.
- [x] Test nested symbol/workspace navigation entries where present.

### Run

- [x] Test every visible enabled Run action; configure a disposable launch target first.
- [x] Start Debugging / Run Without Debugging — verify the correct target launches.
- [x] Pause / Continue / Step Over / Step Into / Step Out / Restart / Stop — verify each affects the active debug session.
- [x] Toggle Breakpoint / Conditional Breakpoint and Add Configuration — verify editor/debug configuration changes.
- [x] Confirm unavailable actions remain disabled when no launch target or active debug session exists.

### Terminal

- [x] Test every visible enabled Terminal action.
- [x] New Terminal — creates a terminal with the expected default profile and working directory.
- [x] Split Terminal — creates a second terminal.
- [x] Run Task / Run Build Task / Configure Tasks — verify the selected task starts or the correct configuration UI opens.
- [x] Select Default Profile — verify the profile changes for the next terminal.
- [x] Kill Terminal / Kill All Terminals — verify only the requested terminal processes are stopped.

### Window

- [x] **Minimize** — minimizes the main window; restore it from the Dock.
- [x] **Zoom** — toggles the native window zoom state.
- [x] **Full Screen** — enters and exits macOS full-screen mode.
- [x] **Bring All to Front** — works as a native macOS role (the Tauri app currently owns one Workbench window).
- [x] Close the window using the window control and verify the app hides; reopen from the Dock and verify the Workbench/session returns. This is separate from the application-menu Quit action.

### Help

- [x] Test every currently visible enabled Help action and recursively every nested submenu.
- [x] Welcome, Documentation, Release Notes, Keyboard Shortcuts Reference, Videos/Tips and Report Issue entries — verify the intended page opens.
- [x] **Download Latest Version…** — opens the latest GitHub release in the default browser.
- [x] **View All Releases…** — opens the fork's GitHub Releases list in the default browser.
- [x] Verify external links open outside the WKWebView and the menu remains responsive after returning.

## 3. Dynamic and extension-contributed menu acceptance

- [x] Switch between empty window, folder and multi-root workspace; confirm context-sensitive menu items and enabled states refresh.
- [x] Change editor focus, selection, file type and active view; confirm Edit/Selection/View/Go items and checked states refresh.
- [x] Open/close a terminal and start/stop a debug session; confirm Terminal and Run menu states refresh.
- [x] Install an extension that contributes a known `contributes.menus` item to a menubar location; confirm it appears without restarting and its command runs.
- [x] Disable/uninstall that extension; confirm its menu item disappears.
- [x] Test at least one nested submenu contributed by an extension.
- [x] Test every single-stroke shortcut displayed beside an item. For multi-stroke chords, verify the native menu does not display a broken accelerator and the Workbench chord still works.
- [x] Repeatedly change focus/context while opening menus; verify no stale action token or dead menu entry remains.

## 4. Result recording

For each menu, record **PASS / FAIL / N/A**, the menu-item label, the action observed, and any console/server-log error. Do not mark a menu fully accepted while one of its visible enabled descendants remains untested.

**Acceptance status at v0.0.104:** §2.16 native macOS menubar tests are USER-VERIFIED FULL PASS by explicit operator confirmation (2026-12-27). All items and menu sections in this matrix are accepted; do not repeat this test step. §2.19 and §2.20 are separately USER-VERIFIED FULL PASS. The operator also reports current `validate-overlay.sh`, `cargo fmt --check` and `cargo test` PASS.
