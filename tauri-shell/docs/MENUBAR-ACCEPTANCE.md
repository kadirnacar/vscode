# Native macOS menubar — item-by-item acceptance (v0.0.103)

## Purpose and evidence rules

This checklist verifies the native macOS menu bar that mirrors the VS Code Web/REH Workbench. The Workbench remains the authority for command execution; the Tauri Rust shell renders the native menu and relays the chosen action back to the original `MenuItemAction.run()`.

The static verifier proves source wiring and menu-contract coverage. It does **not** prove that a real macOS menu click reaches and completes the target command. Mark an interactive item as passed only after clicking it in the running Tauri app and observing the expected behavior. Record items that are unavailable because their context or extension contribution is absent as **N/A**, not PASS.

## Current operator status — 2026-12-27 (v0.0.103)

The shared native-menu action path remains the Workbench `MenuItemAction.run()` callback, relayed by Tauri action tokens. The §2.20 prerequisite now passes: File → Close Folder renders the empty Workbench, repeated folder open/close cycles work in both primary and secondary windows, and §2.19 confirms two Tauri processes share one REH runtime with correct owner/last-window lifecycle. These prerequisite passes do not replace the item-by-item native menu interaction matrix below.

| Area | Current status | Evidence |
|---|---|---|
| Native menu dispatch | Source contract PASS; macOS interaction matrix in progress | Action tokens resolve to Workbench callbacks; normal leaf actions call `MenuItemAction.run().catch(...)`. |
| File → Close Folder | Runtime PASS | Repeated primary- and secondary-window empty-workspace/open-folder cycles are operator-confirmed. |
| File → New Window | Shared process lifecycle PASS | Distinct Tauri processes/leases share one REH; both shutdown orders and final-window cleanup passed. |
| Edit / Selection | Earlier operator smoke PASS | Full item-by-item acceptance remains pending. |
| Other menu sections | Earlier operator smoke PASS | Full item-by-item acceptance remains pending. |

A menu section is not fully accepted until every visible enabled item and nested child is tested. Context-dependent unavailable actions must be recorded as N/A with a reason, not silently counted as PASS.

## 1. Pre-flight

- [ ] Pull the current `feat/tauri-shell-clean-start` branch.
- [ ] Run `./tauri-shell/scripts/validate-overlay.sh`; require the native-menubar structural coverage gate to pass.
- [ ] In `tauri-shell/src-tauri`, run `cargo fmt --check` and `cargo test`.
- [ ] Start the actual Tauri app with `cargo tauri dev`; wait until the Workbench is restored and the native menus have replaced the bootstrap menu.
- [ ] Use a disposable test folder with one text/source file, one `.code-workspace` file, and a simple launch configuration. Keep important work backed up before testing Save, Quit or debug actions.
- [ ] Confirm all ten top-level menu sections are visible: Code - OSS, File, Edit, Selection, View, Go, Run, Terminal, Window and Help, with Preferences nested under Code - OSS.

## 2. Menu-by-menu interactive acceptance

### Code - OSS application menu

- [ ] **About Code - OSS** — opens the macOS About panel and identifies the running app.
- [ ] **Send Test Notification…** — requests notification permission when needed and displays the test notification when permission is granted.
- [ ] **Preferences** — opens as a submenu; test every currently visible child action (Settings, Keyboard Shortcuts, Profiles/Settings Sync entries where present, and any nested child menus). Each must open the intended Workbench view.
- [ ] **Services** — opens the native macOS Services submenu.
- [ ] **Hide** — hides the app/window without terminating the REH process.
- [ ] **Hide Others** — hides other applications.
- [ ] **Show All** — restores hidden applications as macOS permits.
- [ ] **Quit** — exits the app and leaves the managed REH runtime stopped with no owned child processes/listeners.

### File

- [ ] Test every currently visible enabled File action and recursively every child of each submenu.
- [ ] **Open File…** — native file picker opens; selecting a file opens it in the active Workbench.
- [ ] **Open Folder…** — native folder picker opens; selecting a folder opens it in the current WKWebView.
- [ ] **Open Workspace…** — picker filters/selects a `.code-workspace` file and opens it in the current WKWebView.
- [ ] **Open Recent** — create a recent folder/workspace first; verify each entry opens the matching target.
- [ ] Save / Save As / Save All — modify the disposable file and verify contents are written to the selected path.
- [x] **Close Folder / Close Workspace** — repeated Close Folder → rendered empty Workbench → open another folder cycles are operator-confirmed PASS in both primary and secondary Tauri windows (2026-12-27). Other File menu items remain pending individual acceptance.

### Edit

- [ ] Test every visible enabled Edit item with editor focus and with a text input/terminal focus.
- [ ] Undo / Redo — change a file and verify undo/redo state follows the editor history.
- [ ] Cut / Copy / Paste / Select All — verify selection and clipboard behavior, including a text field and editor.
- [ ] Find / Replace and Find in Files / Replace in Files — verify editor-local and workspace-wide behavior where available.
- [ ] Check disabled states when there is no selection or no applicable editor; confirm they become enabled when the context applies.

### Selection

- [ ] Test every visible enabled Selection action in a source file containing multiple lines and repeated identifiers.
- [ ] Select All, expand/shrink selection, add cursor above/below and add selections to next occurrence — verify the resulting cursor/selection state.
- [ ] Move/copy/duplicate line or selection — verify the expected text mutation and Undo recovery.
- [ ] Verify context-dependent entries enable/disable as the editor focus and selection change.

### View

- [ ] Test every visible enabled View action and recursively all Appearance/other child menus.
- [ ] Toggle Explorer, Search, Source Control, Run and Debug, Extensions, Output, Problems and Terminal views where listed.
- [ ] Appearance: test zoom in/out/reset, menu bar or panel/sidebar visibility toggles where available.
- [ ] Toggle Word Wrap and other checked/toggled items; verify the native check mark tracks Workbench state after each change.
- [ ] Reload Window / Reload Workbench, where listed — verify the Workbench returns with the active workspace and installed extensions intact.
- [ ] **Toggle Developer Tools** — debug build only; confirm it opens and closes. It must not appear in a release build.

### Go

- [ ] Test every visible enabled Go action using the disposable workspace and source file.
- [ ] Go to File, Go to Symbol, Go to Line/Column, Back, Forward and Last Edit Location — verify each navigates to the intended target.
- [ ] Test nested symbol/workspace navigation entries where present.

### Run

- [ ] Test every visible enabled Run action; configure a disposable launch target first.
- [ ] Start Debugging / Run Without Debugging — verify the correct target launches.
- [ ] Pause / Continue / Step Over / Step Into / Step Out / Restart / Stop — verify each affects the active debug session.
- [ ] Toggle Breakpoint / Conditional Breakpoint and Add Configuration — verify editor/debug configuration changes.
- [ ] Confirm unavailable actions remain disabled when no launch target or active debug session exists.

### Terminal

- [ ] Test every visible enabled Terminal action.
- [ ] New Terminal — creates a terminal with the expected default profile and working directory.
- [ ] Split Terminal — creates a second terminal.
- [ ] Run Task / Run Build Task / Configure Tasks — verify the selected task starts or the correct configuration UI opens.
- [ ] Select Default Profile — verify the profile changes for the next terminal.
- [ ] Kill Terminal / Kill All Terminals — verify only the requested terminal processes are stopped.

### Window

- [ ] **Minimize** — minimizes the main window; restore it from the Dock.
- [ ] **Zoom** — toggles the native window zoom state.
- [ ] **Full Screen** — enters and exits macOS full-screen mode.
- [ ] **Bring All to Front** — works as a native macOS role (the Tauri app currently owns one Workbench window).
- [ ] Close the window using the window control and verify the app hides; reopen from the Dock and verify the Workbench/session returns. This is separate from the application-menu Quit action.

### Help

- [ ] Test every currently visible enabled Help action and recursively every nested submenu.
- [ ] Welcome, Documentation, Release Notes, Keyboard Shortcuts Reference, Videos/Tips and Report Issue entries — verify the intended page opens.
- [ ] **Download Latest Version…** — opens the latest GitHub release in the default browser.
- [ ] **View All Releases…** — opens the fork's GitHub Releases list in the default browser.
- [ ] Verify external links open outside the WKWebView and the menu remains responsive after returning.

## 3. Dynamic and extension-contributed menu acceptance

- [ ] Switch between empty window, folder and multi-root workspace; confirm context-sensitive menu items and enabled states refresh.
- [ ] Change editor focus, selection, file type and active view; confirm Edit/Selection/View/Go items and checked states refresh.
- [ ] Open/close a terminal and start/stop a debug session; confirm Terminal and Run menu states refresh.
- [ ] Install an extension that contributes a known `contributes.menus` item to a menubar location; confirm it appears without restarting and its command runs.
- [ ] Disable/uninstall that extension; confirm its menu item disappears.
- [ ] Test at least one nested submenu contributed by an extension.
- [ ] Test every single-stroke shortcut displayed beside an item. For multi-stroke chords, verify the native menu does not display a broken accelerator and the Workbench chord still works.
- [ ] Repeatedly change focus/context while opening menus; verify no stale action token or dead menu entry remains.

## 4. Result recording

For each menu, record **PASS / FAIL / N/A**, the menu-item label, the action observed, and any console/server-log error. Do not mark a menu fully accepted while one of its visible enabled descendants remains untested.

**Acceptance status at v0.0.103:** §2.19 shared-origin New Window process lifecycle and §2.20 repeated Close Folder/open-folder navigation are USER-VERIFIED PASS. Native menu structural validation is a separate source-contract gate; the full real-macOS item-by-item interaction matrix remains IN PROGRESS. Static validation is not runtime acceptance.
