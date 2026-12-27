#!/usr/bin/env python3
"""Static coverage gate for the Tauri native macOS menubar bridge."""
from __future__ import annotations

import re
import sys
from pathlib import Path


def main() -> int:
    if len(sys.argv) != 2:
        print("Usage: verify-native-menubar-contract.py <vscode-repository-root>", file=sys.stderr)
        return 2

    root = Path(sys.argv[1]).resolve()
    shell = root / "tauri-shell"
    workbench = (shell / "workbench/tauriNativeMenu.ts").read_text(encoding="utf-8")
    upstream_window_actions = (root / "src/vs/workbench/browser/actions/windowActions.ts").read_text(encoding="utf-8")
    browser_host = (root / "src/vs/workbench/services/host/browser/browserHostService.ts").read_text(encoding="utf-8")
    new_window_patcher = (shell / "scripts/apply-tauri-multi-instance-new-window.py").read_text(encoding="utf-8")
    native = (shell / "src-tauri/src/commands/native_menu.rs").read_text(encoding="utf-8")
    startup = (shell / "src-tauri/src/app/startup.rs").read_text(encoding="utf-8")
    lifecycle = (shell / "src-tauri/src/app/lifecycle.rs").read_text(encoding="utf-8")
    app = (shell / "src-tauri/src/app.rs").read_text(encoding="utf-8")
    commands = (shell / "src-tauri/src/commands.rs").read_text(encoding="utf-8")
    rust_tests = (shell / "src-tauri/src/tests.rs").read_text(encoding="utf-8")
    capability = (shell / "src-tauri/capabilities/default.json").read_text(encoding="utf-8")
    permission = (shell / "src-tauri/permissions/native-menubar.toml").read_text(encoding="utf-8")
    window_permission = (shell / "src-tauri/permissions/window-instance.toml").read_text(encoding="utf-8")

    failed = 0

    def check(name: str, condition: bool) -> None:
        nonlocal failed
        print(f"[{'PASS' if condition else 'FAIL'}] {name}")
        if not condition:
            failed += 1

    menu_block_match = re.search(
        r"const NATIVE_MENUS = \[(.*?)\] as const;",
        workbench,
        flags=re.DOTALL,
    )
    entries = []
    if menu_block_match:
        for line in menu_block_match.group(1).splitlines():
            match = re.search(
                r"\{\s*id: '([^']+)'.*?menuId: ([^,}]+)\s*\}",
                line,
            )
            if match:
                entries.append((match.group(1), match.group(2).strip()))

    expected_entries = [
        ("file", "MenuId.MenubarFileMenu"),
        ("edit", "MenuId.MenubarEditMenu"),
        ("selection", "MenuId.MenubarSelectionMenu"),
        ("view", "MenuId.MenubarViewMenu"),
        ("go", "MenuId.MenubarGoMenu"),
        ("run", "MenuId.MenubarDebugMenu"),
        ("terminal", "MenuId.MenubarTerminalMenu"),
        ("window", "undefined"),
        ("help", "MenuId.MenubarHelpMenu"),
    ]
    check(
        "all nine native top-level entries are present with exact Workbench MenuId mapping",
        entries == expected_entries,
    )
    check(
        "Preferences is sourced from MenubarPreferencesMenu",
        "MenuId.MenubarPreferencesMenu" in workbench
        and "createMenu(MenuId.MenubarPreferencesMenu" in workbench,
    )
    check(
        "context-aware resolved menus are created and observed",
        "this.menuService.createMenu(entry.menuId, this.contextKeyService" in workbench
        and "menu.onDidChange" in workbench
        and "MenuRegistry.onDidChangeMenu" in workbench
        and "onDidUpdateKeybindings" in workbench,
    )
    check(
        "nested submenus are recursively resolved from their real submenu MenuId",
        "action instanceof SubmenuItemAction" in workbench
        and "this.menuService.createMenu(action.item.submenu" in workbench
        and "this.serializeMenu(submenu, serialization, depth + 1)" in workbench,
    )
    check(
        "New Window menu remains the original VS Code workbench.action.newWindow command",
        "id: 'workbench.action.newWindow'" in upstream_window_actions
        and "return hostService.openWindow({ remoteAuthority: null });" in upstream_window_actions
        and "void action.run().catch" in workbench,
    )
    check(
        "Tauri translates the original New Window host request into a separate app process",
        "private async doOpenEmptyWindow(options?: IOpenEmptyWindowOptions)" in browser_host
        and "this.preservePayload(true /* empty window */, options)" in browser_host
        and "TAURI_MULTI_INSTANCE_NEW_WINDOW_V0_0_74" in new_window_patcher
        and "tauri?.core?.invoke && !options?.forceReuseWindow" in new_window_patcher
        and "tauri.core.invoke<void>('open_new_window'" in new_window_patcher
        and "return this.doOpen(undefined" in new_window_patcher,
    )
    check(
        "leaf actions preserve command execution, enablement, checked state and accelerators",
        "action instanceof MenuItemAction" in workbench
        and "void action.run().catch" in workbench
        and "enabled: action.enabled" in workbench
        and "typeof action.checked === 'boolean'" in workbench
        and "getElectronMenuAccelerator()" in workbench,
    )
    check(
        "File menu keeps one canonical Close Folder action and drops duplicate labels",
        "menuId === 'file'" in workbench
        and "canonicalCloseFolderPresent" in workbench
        and "action.id !== 'workbench.action.closeFolder'" in workbench
        and "closeFolderSerialized" in workbench,
    )
    check(
        "Tauri New Window launches a separate application process while Close Folder stays in the active WebView",
        "apply-tauri-multi-instance-new-window.py" in (shell / "scripts/build-web-runtime-macos-arm64.sh").read_text(encoding="utf-8")
        and "TAURI_MULTI_INSTANCE_NEW_WINDOW_V0_0_74" in (shell / "scripts/apply-tauri-multi-instance-new-window.py").read_text(encoding="utf-8")
        and "open_new_window" in (shell / "src-tauri/src/commands/window.rs").read_text(encoding="utf-8")
        and "TAURI_SINGLE_WEBVIEW_CLOSE_FOLDER_V0_0_59" in (shell / "scripts/apply-tauri-single-webview-close-folder.py").read_text(encoding="utf-8"),
    )
    check(
        "multi-stroke chords remain in Workbench and unsupported native accelerators fall back safely",
        "!resolvedKeybinding.hasMultipleChords()" in workbench
        and "Could not resolve native accelerator" in workbench
        and "builder.accelerator(value).build(manager).or_else" in native,
    )
    check(
        "menu snapshots are serialized and stale action tokens are retired only after replacement",
        "private syncInFlight = false" in workbench
        and "private syncPending = false" in workbench
        and "if (this.syncInFlight)" in workbench
        and "const activeTokens = new Set(callbacks.keys())" in workbench
        and "app.set_menu(menu)" in native
        and "*stored = command_map" in native
        and native.index("app.set_menu(menu)") < native.index("*stored = command_map"),
    )
    check(
        "Workbench and Tauri event sides are wired for action-token dispatch",
        "this.nativeApi.event.listen<string>(NATIVE_MENU_EVENT" in workbench
        and "this.callbacks.get(event.payload)" in workbench
        and 'emit("tauri-native-menu-command", action_token)' in native
        and "native_id.starts_with(\"vscode-native-menu-\")" in native,
    )
    check(
        "Rust rejects unknown menu item kinds and covers nested action token models",
        '#[serde(tag = "kind", rename_all = "camelCase")]' in native
        and "native_menu_model_rejects_unknown_item_kinds" in rust_tests
        and "native_menu_model_deserializes_nested_vs_code_actions" in rust_tests
        and "native_menu_model_preserves_action_state_and_snake_case_tokens" in rust_tests
        and "native_menu_model_rejects_actions_without_tokens" in rust_tests,
    )

    application_tokens = (
        'Submenu::new(&app, "Code - OSS", true)',
        "PredefinedMenuItem::about",
        '"test-system-notification"',
        'build_dynamic_submenu(\n        &app,\n        "Preferences"',
        "PredefinedMenuItem::services",
        "PredefinedMenuItem::hide(",
        "PredefinedMenuItem::hide_others",
        "PredefinedMenuItem::show_all",
        "PredefinedMenuItem::quit",
    )
    check(
        "Code - OSS application menu contains About, notifications, Preferences and native app roles",
        all(token in native for token in application_tokens),
    )
    check(
        "Window menu has native Minimize, Zoom, Full Screen and Bring All to Front roles",
        all(token in native for token in (
            'definition.id == "window"',
            "PredefinedMenuItem::minimize",
            "PredefinedMenuItem::zoom",
            "PredefinedMenuItem::fullscreen",
            "PredefinedMenuItem::bring_all_to_front",
        )),
    )
    check(
        "bootstrap File menu actions have native open-file, open-folder and workspace handlers",
        all(token in native for token in (
            '"open-file"', '"open-folder"', '"open-workspace"',
            ".pick_file(", ".pick_folder(", '.add_filter("VS Code Workspace"',
            "open_paths_or_queue(&handle, vec![path])",
        )),
    )
    check(
        "notification, reload and debug-inspector native items have explicit handlers",
        all(token in native for token in (
            "api.sendNotification",
            '"reload-workbench"',
            'window.eval("window.location.reload()")',
            '"toggle-developer-tools"',
            "window.open_devtools()",
            "window.close_devtools()",
        )),
    )
    check(
        "GitHub update and release menu commands open the external release pages",
        all(token in workbench for token in (
            "workbench.action.tauri.checkForUpdates",
            "workbench.action.tauri.downloadLatestVersion",
            "workbench.action.tauri.viewAllReleases",
            "GITHUB_LATEST_RELEASE",
            "GITHUB_ALL_RELEASES",
            "IOpenerService",
            "openExternal: true",
        )),
    )
    check(
        "Quit reaches the Tauri exit path that stops the managed REH process",
        "PredefinedMenuItem::quit" in native
        and "RunEvent::ExitRequested" in lifecycle
        and "shutdown_managed_server(app_handle)" in lifecycle
        and "shutdown_managed_server" in lifecycle
        and "pub(crate) fn shutdown_managed_server" in (shell / "src-tauri/src/server/runtime/lifecycle.rs").read_text(encoding="utf-8")
        and "stop_shared_server(app_handle, true)" in (shell / "src-tauri/src/server/runtime/lifecycle.rs").read_text(encoding="utf-8"),
    )
    check(
        "native menu invoke permission is limited to the main localhost Workbench",
        "allow-sync-native-menubar" in capability
        and "allow-open-new-window" in capability
        and '"main"' in capability
        and '"http://127.0.0.1:*"' in capability
        and 'commands.allow = ["sync_native_menubar"]' in permission
        and 'commands.allow = ["open_new_window"]' in window_permission
        and ".invoke_handler(tauri::generate_handler![" in app
        and "native_menu::sync_native_menubar" in app
        and "NativeMenuCommandState::default()" in app
        and "pub(crate) mod native_menu;" in commands,
    )
    check(
        "startup installs a safe native bootstrap menu before Workbench synchronization",
        "install_native_menu(app)?;" in startup,
    )

    if failed:
        print(f"[FAIL] Native menubar contract: {failed} check(s) failed.", file=sys.stderr)
        return 1
    print("[PASS] Native menubar structural coverage complete (runtime item clicks still require macOS acceptance).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
