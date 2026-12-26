# MenuRegistry-driven native macOS menubar (v0.0.19)

## Design

The Tauri menubar is no longer a reduced static list. The Web Workbench creates one `IMenuService` menu for each VS Code native-menubar `MenuId`: File, Edit, Selection, View, Go, Debug/Run, Terminal and Help. It also resolves `MenubarPreferencesMenu` as the Preferences submenu of the macOS Code - OSS application menu. The Window menu uses Tauri/macOS native window roles.

The bridge uses `IMenuService.createMenu(..., { emitEventsForSubmenuChanges: true })`, not a raw copy of `MenuRegistry.getMenuItems()`. This preserves the Workbench's context-sensitive resolution: `when` clauses decide visibility, preconditions decide enabled state, toggled context expressions decide checked state, and nested submenu contributions are recursively resolved. `MenuRegistry.onDidChangeMenu` and each resolved menu's `onDidChange` schedule an update. This includes extension-contributed `contributes.menus` entries targeting the VS Code menubar IDs.

Each leaf action is assigned a short-lived action token. Tauri menu item IDs map to those tokens; the Web Workbench keeps the matching `MenuItemAction` callback and invokes `MenuItemAction.run()` when Tauri emits `tauri-native-menu-command`. This deliberately keeps command execution, command arguments and Workbench semantics in VS Code rather than duplicating command dispatch in Rust.

Native single-stroke accelerators are copied from `IKeybindingService.lookupKeybinding(...).getElectronMenuAccelerator()`. Multi-stroke key chords cannot be represented by a single native menu accelerator; the menu item remains invokable and the Workbench retains its normal keyboard-chord handling while focused. Unsupported native accelerator strings fall back to an item without an accelerator instead of preventing the menu from being installed.

## Menus mirrored

- Code - OSS application menu: About, test notification, Preferences, Services, Hide, Hide Others, Show All and Quit.
- File, Edit, Selection, View, Go, Run, Terminal and Help: resolved from VS Code `MenuRegistry`/`IMenuService`.
- Window: native Minimize, Zoom, Full Screen and Bring All to Front.
- Nested submenus such as Open Recent, Appearance and extension-contributed submenu items are recursively mirrored.
- GitHub update and download actions open the fork's Releases pages. They are manual release-page links, not a background updater.

## Update/download source

Repository: https://github.com/kadirnacar/vscode
Latest release: https://github.com/kadirnacar/vscode/releases/latest
All releases: https://github.com/kadirnacar/vscode/releases

## Boundaries

This bridge provides the complete native top-level menubar contribution surface that the VS Code Web/REH Workbench registers through these `MenuId`s. It does not imply that every Electron-only capability is available in Web/Tauri. Features that are not built into the selected Web/REH target, extension host capabilities, operating-system integrations, or Electron-only native services must be implemented and accepted separately. Context menus and in-workbench menus continue to be rendered by VS Code itself.

## Acceptance

1. Confirm all ten native top-level/application menu sections appear (Code - OSS, File, Edit, Selection, View, Go, Run, Terminal, Window, Help).
2. Switch workspace state (empty/folder/workspace) and verify context-sensitive menu entries update.
3. Change editor focus/selection and verify Edit/Selection enablement and checked states update.
4. Install an extension with a `contributes.menus` entry in a menubar location and verify it appears without restarting.
5. Click representative core, extension and nested submenu actions; verify the original Workbench command executes.
6. Verify single-stroke shortcuts appear and work, and multi-stroke chords remain handled by the Workbench.
7. Verify Preferences > Check for Updates and Help > Download Latest Version open the GitHub fork Releases pages in the default browser.
8. Verify menu changes do not affect runtime lock, Finder opening, stable server port, notifications, Dock lifecycle or existing user data.


## Menu coverage and boundaries

The native menu includes the Workbench MenuRegistry surfaces exposed by the Web/REH build: File, Edit, Selection, View, Go, Debug/Run, Terminal and Help. The macOS application menu hosts the `MenubarPreferencesMenu` contributions and standard application roles; the Window menu uses native macOS window actions because the Web Workbench does not expose an equivalent cross-platform top-level Window MenuId. Nested MenuRegistry submenus are resolved recursively.

The bridge mirrors registered menubar contributions, not every contextual UI surface. Editor context menus, Explorer context menus, title-bar actions, view toolbars, Command Palette entries and extension-specific views remain in the Workbench UI. Electron-only functionality not present in the Web/REH target is outside this bridge.

Menu synchronization is serialized. Each snapshot receives unique action tokens; old tokens remain valid until the replacement native menu is installed successfully, then stale callbacks are discarded. Failed synchronization removes only the callbacks created by that snapshot and keeps the previous native menu mapping.


## v0.0.69 item-by-item verification

The source contract is now checked by `scripts/verify-native-menubar-contract.py`, which is part of `validate-overlay.sh`. It checks the exact top-level Workbench MenuId mapping, Preferences, recursive submenus, command/token relay, enablement/checked state, accelerators, native application/Window roles, native file-dialog bootstrap handlers, notification, reload, debug inspector, external release links and Quit/server cleanup wiring.

Rust DTO tests additionally verify disabled/checked action state, accelerator preservation, the snake_case token alias and rejection of actions without callback tokens.

**Interactive acceptance is not yet complete.** Use `docs/MENUBAR-ACCEPTANCE.md` to click every currently visible enabled menu item and nested child in the real macOS app. The static verifier does not simulate a native NSMenu click and cannot replace this step.
