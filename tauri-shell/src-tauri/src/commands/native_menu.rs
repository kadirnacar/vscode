use std::collections::HashMap;
use std::sync::Mutex;

use serde::Deserialize;
use tauri::menu::{
    CheckMenuItemBuilder, Menu, MenuBuilder, MenuItemBuilder, PredefinedMenuItem, Submenu,
    SubmenuBuilder,
};
use tauri::{Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

use crate::workspace::open_paths_or_queue;

#[derive(Default)]
pub(crate) struct NativeMenuCommandState {
    /// Maps generated native menu item IDs to Workbench action tokens.
    commands: Mutex<HashMap<String, String>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeMenuModel {
    pub(crate) menus: Vec<NativeMenuDefinition>,
    #[serde(default)]
    pub(crate) preferences: Vec<NativeMenuItem>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NativeMenuDefinition {
    pub(crate) id: String,
    pub(crate) title: String,
    #[serde(default)]
    pub(crate) items: Vec<NativeMenuItem>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub(crate) enum NativeMenuItem {
    Separator,
    Action {
        #[serde(rename = "actionToken", alias = "action_token")]
        action_token: String,
        title: String,
        enabled: bool,
        #[serde(default)]
        checked: Option<bool>,
        #[serde(default)]
        accelerator: Option<String>,
    },
    Submenu {
        title: String,
        #[serde(default)]
        items: Vec<NativeMenuItem>,
    },
}

/// Builds a native macOS menu tree from the menu actions resolved by VS Code's
/// IMenuService. The Web Workbench owns visibility, enablement, checked state,
/// extension contributions and command execution; Tauri only renders the tree.
pub(crate) fn install_native_menu<R: tauri::Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    #[cfg(target_os = "macos")]
    {
        return install_native_menu_macos(app);
    }
    #[cfg(not(target_os = "macos"))]
    {
        install_native_menu_desktop(app)
    }
}

#[cfg(not(target_os = "macos"))]
fn install_native_menu_desktop<R: tauri::Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    let test_notification =
        MenuItemBuilder::with_id("test-system-notification", "Send Test Notification…")
            .build(app)?;

    let open_file = MenuItemBuilder::with_id("open-file", "Open File…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let open_folder = MenuItemBuilder::with_id("open-folder", "Open Folder…")
        .accelerator("CmdOrCtrl+Alt+O")
        .build(app)?;
    let open_workspace = MenuItemBuilder::with_id("open-workspace", "Open Workspace…")
        .accelerator("CmdOrCtrl+Alt+Shift+O")
        .build(app)?;
    let close_window = MenuItemBuilder::with_id("close-window", "Close Window")
        .accelerator("CmdOrCtrl+W")
        .build(app)?;
    let quit_app = MenuItemBuilder::with_id("quit-app", "Quit Code - OSS")
        .accelerator("CmdOrCtrl+Q")
        .build(app)?;
    let file_menu = SubmenuBuilder::new(app, "File")
        .item(&open_file)
        .item(&open_folder)
        .item(&open_workspace)
        .separator()
        .item(&close_window)
        .item(&quit_app)
        .build()?;

    // Undo/Redo predefined menu roles are unsupported on Linux and Windows.
    // Workbench supplies its own dynamic Undo/Redo actions after startup.
    let edit_menu = SubmenuBuilder::new(app, "Edit")
        .cut()
        .copy()
        .paste()
        .separator()
        .select_all()
        .build()?;

    let reload = MenuItemBuilder::with_id("reload-workbench", "Reload Workbench")
        .accelerator("CmdOrCtrl+R")
        .build(app)?;
    let view_menu = Submenu::new(app, "View", true)?;
    view_menu.append(&reload)?;
    #[cfg(debug_assertions)]
    {
        let developer_tools =
            MenuItemBuilder::with_id("toggle-developer-tools", "Toggle Developer Tools")
                .accelerator("CmdOrCtrl+Alt+I")
                .build(app)?;
        view_menu.append(&developer_tools)?;
    }

    // Linux does not support Tauri's predefined Minimize/Maximize menu roles.
    // Window management remains available through native window controls.
    let window_menu = SubmenuBuilder::new(app, "Window").build()?;
    let help_menu = SubmenuBuilder::new(app, "Help")
        .item(&test_notification)
        .build()?;

    let menu = MenuBuilder::new(app)
        .item(&file_menu)
        .item(&edit_menu)
        .item(&view_menu)
        .item(&window_menu)
        .item(&help_menu)
        .build()?;
    app.set_menu(menu)?;

    app.on_menu_event(|app_handle, event| {
        match event.id().as_ref() {
            "open-file" => {
    let handle = app_handle.clone();
    app_handle.dialog().file().pick_file(move |selected| {
    if let Some(selected) = selected {
    match selected.into_path() {
    Ok(path) => {
    if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
    eprintln!("Could not open selected file: {error}");
    }
    }
    Err(error) => eprintln!("Could not convert selected file to a local path: {error}"),
    }
    }
    });
    }
            "open-folder" => {
    let handle = app_handle.clone();
    app_handle.dialog().file().pick_folder(move |selected| {
    if let Some(selected) = selected {
    match selected.into_path() {
    Ok(path) => {
    if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
    eprintln!("Could not open selected folder: {error}");
    }
    }
    Err(error) => eprintln!("Could not convert selected folder to a local path: {error}"),
    }
    }
    });
    }
            "open-workspace" => {
    let handle = app_handle.clone();
    app_handle.dialog().file()
    .add_filter("VS Code Workspace", &["code-workspace"])
    .pick_file(move |selected| {
    if let Some(selected) = selected {
    match selected.into_path() {
    Ok(path) => {
    if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
    eprintln!("Could not open selected workspace: {error}");
    }
    }
    Err(error) => eprintln!("Could not convert selected workspace to a local path: {error}"),
    }
    }
    });
    }
            "test-system-notification" => {
    if let Some(window) = app_handle.get_webview_window("main") {
    let script = r#"(async () => {
    const api = window.__TAURI__?.notification;
    if (!api) { console.error('[Code - OSS Tauri] Notification plugin is unavailable.'); return; }
    try {
    let granted = await api.isPermissionGranted();
    if (!granted) granted = (await api.requestPermission()) === 'granted';
    if (granted) await api.sendNotification({ title: 'Code - OSS (Tauri)', body: 'Desktop system notifications are working.' });
    } catch (error) { console.error('[Code - OSS Tauri] Native notification failed:', error); }
    })();"#;
    if let Err(error) = window.eval(script) {
    eprintln!("Could not request a test system notification: {error}");
    }
    }
    }
            "reload-workbench" => {
    if let Some(window) = app_handle.get_webview_window("main") {
    if let Err(error) = window.eval("window.location.reload()") {
    eprintln!("Could not reload VS Code workbench: {error}");
    }
    }
    }
            #[cfg(debug_assertions)]
            "toggle-developer-tools" => {
    if let Some(window) = app_handle.get_webview_window("main") {
    if window.is_devtools_open() {
    window.close_devtools();
    } else {
    window.open_devtools();
    }
    }
    }
            "close-window" => {
                if let Some(window) = app_handle.get_webview_window("main") {
                    if let Err(error) = window.close() {
                        eprintln!("Could not close the current Tauri window: {error}");
                    }
                }
            }
            "quit-app" => app_handle.exit(0),
            native_id if native_id.starts_with("vscode-native-menu-") => {
    let action_token = app_handle
    .state::<NativeMenuCommandState>()
    .commands
    .lock()
    .ok()
    .and_then(|commands| commands.get(native_id).cloned());
    match action_token {
    Some(action_token) => {
    eprintln!("[Code - OSS Tauri][native-menu] selected item '{native_id}' maps to Workbench token '{action_token}'");
    if let Err(error) = app_handle.emit("tauri-native-menu-command", action_token) {
    eprintln!("[Code - OSS Tauri][native-menu] event emission failed: {error}");
    }
    }
    None => {
    eprintln!("[Code - OSS Tauri][native-menu] selected item '{native_id}' has no registered Workbench token");
    }
    }
    }
            _ => {}
        }
    });

    Ok(())
}

#[cfg(not(target_os = "macos"))]
fn sync_native_menubar_desktop(
    app: tauri::AppHandle,
    model: NativeMenuModel,
) -> Result<(), String> {
    let generation = uuid::Uuid::new_v4().simple().to_string();
    let mut command_map = HashMap::new();
    let menu = Menu::new(&app).map_err(|error| error.to_string())?;

    for (menu_index, definition) in model.menus.iter().enumerate() {
        let submenu = build_dynamic_submenu(
            &app,
            &definition.title,
            &definition.items,
            &format!("menu-{menu_index}"),
            &generation,
            &mut command_map,
        )?;
        menu.append(&submenu).map_err(|error| error.to_string())?;
    }

    if !model.preferences.is_empty() {
        let preferences = build_dynamic_submenu(
            &app,
            "Preferences",
            &model.preferences,
            "preferences",
            &generation,
            &mut command_map,
        )?;
        menu.append(&preferences)
            .map_err(|error| error.to_string())?;
    }

    app.set_menu(menu)
        .map_err(|error| format!("could not install native VS Code menu: {error}"))?;

    let state = app.state::<NativeMenuCommandState>();
    let mut stored = state
        .commands
        .lock()
        .map_err(|_| "native menu command map is unavailable".to_string())?;
    *stored = command_map;
    Ok(())
}

#[tauri::command]
pub(crate) fn sync_native_menubar(
    app: tauri::AppHandle,
    model: NativeMenuModel,
) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    {
        return sync_native_menubar_macos(app, model);
    }
    #[cfg(not(target_os = "macos"))]
    {
        sync_native_menubar_desktop(app, model)
    }
}

#[cfg(target_os = "macos")]
pub(crate) fn sync_native_menubar_macos(
    app: tauri::AppHandle,
    model: NativeMenuModel,
) -> Result<(), String> {
    let generation = uuid::Uuid::new_v4().simple().to_string();
    let mut command_map = HashMap::new();

    // macOS requires the application menu to be the first top-level submenu.
    let application_menu = Submenu::new(&app, "Code - OSS", true)
        .map_err(|error| format!("could not create application menu: {error}"))?;
    let about = PredefinedMenuItem::about(&app, Some("About Code - OSS"), None)
        .map_err(|error| format!("could not create About menu item: {error}"))?;
    application_menu
        .append(&about)
        .map_err(|error| error.to_string())?;

    let test_notification =
        MenuItemBuilder::with_id("test-system-notification", "Send Test Notification…")
            .build(&app)
            .map_err(|error| error.to_string())?;
    application_menu
        .append(&test_notification)
        .map_err(|error| error.to_string())?;
    append_predefined(&application_menu, PredefinedMenuItem::separator(&app))?;

    let preferences = build_dynamic_submenu(
        &app,
        "Preferences",
        &model.preferences,
        "preferences",
        &generation,
        &mut command_map,
    )?;
    application_menu
        .append(&preferences)
        .map_err(|error| error.to_string())?;
    append_predefined(&application_menu, PredefinedMenuItem::separator(&app))?;
    append_predefined(&application_menu, PredefinedMenuItem::services(&app, None))?;
    append_predefined(&application_menu, PredefinedMenuItem::separator(&app))?;
    append_predefined(&application_menu, PredefinedMenuItem::hide(&app, None))?;
    append_predefined(
        &application_menu,
        PredefinedMenuItem::hide_others(&app, None),
    )?;
    append_predefined(&application_menu, PredefinedMenuItem::show_all(&app, None))?;
    append_predefined(&application_menu, PredefinedMenuItem::separator(&app))?;
    append_predefined(&application_menu, PredefinedMenuItem::quit(&app, None))?;

    let menu = Menu::new(&app).map_err(|error| format!("could not create native menu: {error}"))?;
    menu.append(&application_menu)
        .map_err(|error| error.to_string())?;

    for (menu_index, definition) in model.menus.iter().enumerate() {
        let submenu = if definition.id == "window" {
            let window = Submenu::new(&app, &definition.title, true)
                .map_err(|error| format!("could not create Window menu: {error}"))?;
            append_predefined(&window, PredefinedMenuItem::minimize(&app, None))?;
            append_predefined(&window, PredefinedMenuItem::zoom(&app, None))?;
            append_predefined(&window, PredefinedMenuItem::fullscreen(&app, None))?;
            append_predefined(&window, PredefinedMenuItem::separator(&app))?;
            append_predefined(&window, PredefinedMenuItem::bring_all_to_front(&app, None))?;
            window
        } else if definition.id == "help" {
            let help = Submenu::new(&app, &definition.title, true)
                .map_err(|error| format!("could not create Help menu: {error}"))?;
            append_dynamic_items(
                &app,
                &help,
                &definition.items,
                &format!("menu-{menu_index}"),
                &generation,
                &mut command_map,
            )?;
            help
        } else if definition.id == "view" {
            // Keep a native inspector entry after Workbench replaces the
            // bootstrap menu with its MenuRegistry-resolved contribution tree.
            let view = Submenu::new(&app, &definition.title, true)
                .map_err(|error| format!("could not create View menu: {error}"))?;
            append_dynamic_items(
                &app,
                &view,
                &definition.items,
                &format!("menu-{menu_index}"),
                &generation,
                &mut command_map,
            )?;
            #[cfg(debug_assertions)]
            {
                if !definition.items.is_empty() {
                    append_predefined(&view, PredefinedMenuItem::separator(&app))?;
                }
                let developer_tools =
                    MenuItemBuilder::with_id("toggle-developer-tools", "Toggle Developer Tools")
                        .accelerator("CmdOrCtrl+Alt+I")
                        .build(&app)
                        .map_err(|error| {
                            format!("could not create Developer Tools menu item: {error}")
                        })?;
                view.append(&developer_tools)
                    .map_err(|error| error.to_string())?;
            }
            view
        } else {
            build_dynamic_submenu(
                &app,
                &definition.title,
                &definition.items,
                &format!("menu-{menu_index}"),
                &generation,
                &mut command_map,
            )?
        };
        menu.append(&submenu).map_err(|error| error.to_string())?;
    }

    // Install the complete native tree first. If the native replacement fails,
    // retain the previous command map so the currently visible menu remains live.
    app.set_menu(menu)
        .map_err(|error| format!("could not install native VS Code menu: {error}"))?;

    let state = app.state::<NativeMenuCommandState>();
    let mut stored = state
        .commands
        .lock()
        .map_err(|_| "native menu command map is unavailable".to_string())?;
    *stored = command_map;
    Ok(())
}

fn append_predefined<R: tauri::Runtime>(
    submenu: &Submenu<R>,
    item: Result<PredefinedMenuItem<R>, tauri::Error>,
) -> Result<(), String> {
    let item = item.map_err(|error| error.to_string())?;
    submenu.append(&item).map_err(|error| error.to_string())
}

fn build_dynamic_submenu<R: tauri::Runtime, M: tauri::Manager<R>>(
    manager: &M,
    title: &str,
    items: &[NativeMenuItem],
    path: &str,
    generation: &str,
    command_map: &mut HashMap<String, String>,
) -> Result<Submenu<R>, String> {
    let submenu = Submenu::new(manager, title, true)
        .map_err(|error| format!("could not create '{title}' submenu: {error}"))?;
    append_dynamic_items(manager, &submenu, items, path, generation, command_map)?;
    Ok(submenu)
}

fn append_dynamic_items<R: tauri::Runtime, M: tauri::Manager<R>>(
    manager: &M,
    submenu: &Submenu<R>,
    items: &[NativeMenuItem],
    path: &str,
    generation: &str,
    command_map: &mut HashMap<String, String>,
) -> Result<(), String> {
    for (index, item) in items.iter().enumerate() {
        let item_path = format!("{path}-{index}");
        match item {
            NativeMenuItem::Separator => {
                let separator =
                    PredefinedMenuItem::separator(manager).map_err(|error| error.to_string())?;
                submenu
                    .append(&separator)
                    .map_err(|error| error.to_string())?;
            }
            NativeMenuItem::Action {
                action_token,
                title,
                enabled,
                checked,
                accelerator,
            } => {
                if title.trim().is_empty() {
                    continue;
                }
                let native_id = format!("vscode-native-menu-{generation}-{item_path}");
                if let Some(is_checked) = checked {
                    let builder = CheckMenuItemBuilder::with_id(native_id.clone(), title)
                        .enabled(*enabled)
                        .checked(*is_checked);
                    let item = match accelerator.as_deref() {
                        Some(value) if !value.is_empty() => {
                            builder.accelerator(value).build(manager).or_else(|_| {
                                CheckMenuItemBuilder::with_id(native_id.clone(), title)
                                    .enabled(*enabled)
                                    .checked(*is_checked)
                                    .build(manager)
                            })
                        }
                        _ => builder.build(manager),
                    }
                    .map_err(|error| format!("could not create menu action '{title}': {error}"))?;
                    submenu.append(&item).map_err(|error| error.to_string())?;
                } else {
                    let builder =
                        MenuItemBuilder::with_id(native_id.clone(), title).enabled(*enabled);
                    let item = match accelerator.as_deref() {
                        Some(value) if !value.is_empty() => {
                            builder.accelerator(value).build(manager).or_else(|_| {
                                MenuItemBuilder::with_id(native_id.clone(), title)
                                    .enabled(*enabled)
                                    .build(manager)
                            })
                        }
                        _ => builder.build(manager),
                    }
                    .map_err(|error| format!("could not create menu action '{title}': {error}"))?;
                    submenu.append(&item).map_err(|error| error.to_string())?;
                }
                command_map.insert(native_id, action_token.clone());
            }
            NativeMenuItem::Submenu { title, items } => {
                let child = build_dynamic_submenu(
                    manager,
                    title,
                    items,
                    &item_path,
                    generation,
                    command_map,
                )?;
                submenu.append(&child).map_err(|error| error.to_string())?;
            }
        }
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn install_native_menu_macos<R: tauri::Runtime>(app: &tauri::App<R>) -> tauri::Result<()> {
    // macOS interprets the first top-level submenu as the application menu.
    let test_notification =
        MenuItemBuilder::with_id("test-system-notification", "Send Test Notification…")
            .build(app)?;
    let app_menu = SubmenuBuilder::new(app, "Code - OSS")
        .about(None)
        .item(&test_notification)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        .quit()
        .build()?;

    let open_file = MenuItemBuilder::with_id("open-file", "Open File…")
        .accelerator("CmdOrCtrl+O")
        .build(app)?;
    let open_folder = MenuItemBuilder::with_id("open-folder", "Open Folder…")
        .accelerator("CmdOrCtrl+Alt+O")
        .build(app)?;
    let open_workspace = MenuItemBuilder::with_id("open-workspace", "Open Workspace…")
        .accelerator("CmdOrCtrl+Alt+Shift+O")
        .build(app)?;
    let file_menu = SubmenuBuilder::new(app, "File")
        .item(&open_file)
        .item(&open_folder)
        .item(&open_workspace)
        .separator()
        .close_window()
        .build()?;

    let edit_menu = SubmenuBuilder::new(app, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .separator()
        .select_all()
        .build()?;

    let reload = MenuItemBuilder::with_id("reload-workbench", "Reload Workbench")
        .accelerator("CmdOrCtrl+R")
        .build(app)?;
    let view_menu = Submenu::new(app, "View", true)?;
    view_menu.append(&reload)?;
    #[cfg(debug_assertions)]
    {
        let developer_tools =
            MenuItemBuilder::with_id("toggle-developer-tools", "Toggle Developer Tools")
                .accelerator("CmdOrCtrl+Alt+I")
                .build(app)?;
        view_menu.append(&developer_tools)?;
    }

    let window_menu = SubmenuBuilder::with_id(app, "window-menu-bootstrap", "Window")
        .minimize()
        .maximize()
        .separator()
        .bring_all_to_front()
        .build()?;

    let menu = MenuBuilder::new(app)
        .item(&app_menu)
        .item(&file_menu)
        .item(&edit_menu)
        .item(&view_menu)
        .item(&window_menu)
        .build()?;
    app.set_menu(menu)?;

    app.on_menu_event(|app_handle, event| {
        match event.id().as_ref() {
            "open-file" => {
                let handle = app_handle.clone();
                app_handle.dialog().file().pick_file(move |selected| {
                    if let Some(selected) = selected {
                        match selected.into_path() {
                            Ok(path) => {
                                if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
                                    eprintln!("Could not open selected file: {error}");
                                }
                            }
                            Err(error) => eprintln!("Could not convert selected file to a local path: {error}"),
                        }
                    }
                });
            }
            "open-folder" => {
                let handle = app_handle.clone();
                app_handle.dialog().file().pick_folder(move |selected| {
                    if let Some(selected) = selected {
                        match selected.into_path() {
                            Ok(path) => {
                                if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
                                    eprintln!("Could not open selected folder: {error}");
                                }
                            }
                            Err(error) => eprintln!("Could not convert selected folder to a local path: {error}"),
                        }
                    }
                });
            }
            "open-workspace" => {
                let handle = app_handle.clone();
                app_handle.dialog().file()
                    .add_filter("VS Code Workspace", &["code-workspace"])
                    .pick_file(move |selected| {
                        if let Some(selected) = selected {
                            match selected.into_path() {
                                Ok(path) => {
                                    if let Err(error) = open_paths_or_queue(&handle, vec![path]) {
                                        eprintln!("Could not open selected workspace: {error}");
                                    }
                                }
                                Err(error) => eprintln!("Could not convert selected workspace to a local path: {error}"),
                            }
                        }
                    });
            }
            "test-system-notification" => {
                if let Some(window) = app_handle.get_webview_window("main") {
                    let script = r#"(async () => {
                        const api = window.__TAURI__?.notification;
                        if (!api) { console.error('[Code - OSS Tauri] Notification plugin is unavailable.'); return; }
                        try {
                            let granted = await api.isPermissionGranted();
                            if (!granted) granted = (await api.requestPermission()) === 'granted';
                            if (granted) await api.sendNotification({ title: 'Code - OSS (Tauri)', body: 'macOS system notifications are working.' });
                        } catch (error) { console.error('[Code - OSS Tauri] Native notification failed:', error); }
                    })();"#;
                    if let Err(error) = window.eval(script) {
                        eprintln!("Could not request a test system notification: {error}");
                    }
                }
            }
            "reload-workbench" => {
                if let Some(window) = app_handle.get_webview_window("main") {
                    if let Err(error) = window.eval("window.location.reload()") {
                        eprintln!("Could not reload VS Code workbench: {error}");
                    }
                }
            }
            #[cfg(debug_assertions)]
            "toggle-developer-tools" => {
                if let Some(window) = app_handle.get_webview_window("main") {
                    if window.is_devtools_open() {
                        window.close_devtools();
                    } else {
                        window.open_devtools();
                    }
                }
            }
            native_id if native_id.starts_with("vscode-native-menu-") => {
                let action_token = app_handle
                    .state::<NativeMenuCommandState>()
                    .commands
                    .lock()
                    .ok()
                    .and_then(|commands| commands.get(native_id).cloned());
                match action_token {
                    Some(action_token) => {
                        eprintln!("[Code - OSS Tauri][native-menu] selected item '{native_id}' maps to Workbench token '{action_token}'");
                        if let Err(error) = app_handle.emit("tauri-native-menu-command", action_token) {
                            eprintln!("[Code - OSS Tauri][native-menu] event emission failed: {error}");
                        }
                    }
                    None => {
                        eprintln!("[Code - OSS Tauri][native-menu] selected item '{native_id}' has no registered Workbench token");
                    }
                }
            }
            _ => {}
        }
    });

    Ok(())
}
