#[cfg(target_os = "macos")]
use std::path::PathBuf;

use tauri::{AppHandle, DragDropEvent, Manager, RunEvent, WindowEvent};

use crate::server::shutdown_managed_server;
use crate::workspace::open_paths_or_queue;

/// Owns Tauri's operating-system and window lifecycle events.
///
/// Keeping this adapter separate from application composition prevents native
/// event routing from becoming coupled to server startup orchestration.
pub(super) fn handle_event(app_handle: &AppHandle, event: RunEvent) {
    match event {
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => {
            let paths: Vec<PathBuf> = urls
                .into_iter()
                .filter_map(|url| {
                    if url.scheme() == "file" {
                        url.to_file_path().ok()
                    } else {
                        None
                    }
                })
                .collect();

            if !paths.is_empty() {
                if let Err(error) = open_paths_or_queue(app_handle, paths) {
                    eprintln!("Could not open Finder-selected resources: {error}");
                }
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen { .. } => {
            if let Some(window) = app_handle.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.show();
                let _ = window.set_focus();
            }
        }
        RunEvent::WindowEvent { label, event, .. } if label == "main" => match event {
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                if let Err(error) = open_paths_or_queue(app_handle, paths) {
                    eprintln!("Could not open dropped resources: {error}");
                }
            }
            WindowEvent::CloseRequested { api, .. } if cfg!(target_os = "macos") => {
                // Match normal macOS document-app behavior: closing the last
                // window hides it; the Dock icon remains available to reopen it.
                api.prevent_close();
                if let Some(window) = app_handle.get_webview_window("main") {
                    let _ = window.hide();
                }
            }
            _ => {}
        },
        RunEvent::ExitRequested { .. } | RunEvent::Exit => {
            shutdown_managed_server(app_handle);
        }
        _ => {}
    }
}
