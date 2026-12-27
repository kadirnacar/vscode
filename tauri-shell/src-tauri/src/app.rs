mod lifecycle;
mod startup;

use crate::commands::{NativeMenuCommandState, SecretStorageState};

pub(crate) fn run() {
    let app = tauri::Builder::default()
        .manage(NativeMenuCommandState::default())
        .manage(SecretStorageState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            crate::commands::external_url::open_external_url,
            crate::commands::native_menu::sync_native_menubar,
            crate::commands::secret_storage::secret_storage_get,
            crate::commands::secret_storage::secret_storage_set,
            crate::commands::secret_storage::secret_storage_delete,
            crate::commands::secret_storage::secret_storage_keys,
            crate::commands::window::open_new_window
        ])
        .setup(|app| startup::initialize(app))
        .build(tauri::generate_context!())
        .expect("failed to build Tauri application");

    app.run(lifecycle::handle_event);
}
