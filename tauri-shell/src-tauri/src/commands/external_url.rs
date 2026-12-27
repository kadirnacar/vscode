use crate::server::ServerProcess;
use tauri::Manager;
use tauri_plugin_opener::OpenerExt;
use url::Url;

/// Opens a validated external URL with the operating system's default application.
///
/// This command is intentionally narrow: only HTTP, HTTPS and mailto are
/// accepted. The active local Workbench origin is never handed to the OS.
#[tauri::command]
pub(crate) fn open_external_url(app: tauri::AppHandle, target: String) -> Result<(), String> {
    let url = Url::parse(&target).map_err(|error| format!("invalid external URL: {error}"))?;

    if !url.username().is_empty() || url.password().is_some() {
        return Err("external URLs containing user information are not allowed".to_string());
    }

    match url.scheme() {
        "http" | "https" if url.host_str().is_some() => {}
        "mailto" if !url.path().is_empty() => {}
        _ => return Err(format!("unsupported external URL scheme: {}", url.scheme())),
    }

    if matches!(url.scheme(), "http" | "https") {
        let server = app
            .try_state::<ServerProcess>()
            .ok_or_else(|| "VS Code server state is unavailable".to_string())?;
        let current = server
            .current_workbench_url()
            .map_err(|_| "Workbench URL state is unavailable".to_string())?;
        let current = current
            .as_ref()
            .ok_or_else(|| "Workbench URL is not ready".to_string())?;
        if current.origin() == url.origin() {
            return Err("refusing to open the active Workbench origin externally".to_string());
        }
    }

    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|error| format!("could not open external URL: {error}"))
}
