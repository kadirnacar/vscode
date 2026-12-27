use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use tauri::Manager;
use url::Url;

use crate::server::ServerProcess;

pub(crate) fn open_paths_or_queue<R: tauri::Runtime>(
    app_handle: &tauri::AppHandle<R>,
    paths: Vec<PathBuf>,
) -> io::Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let state = app_handle.try_state::<ServerProcess>().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotConnected,
            "VS Code server state is unavailable",
        )
    })?;
    let Some(base_url) = state.workbench_url_or_queue(&paths)? else {
        return Ok(());
    };

    let target_url = build_open_target_url(&base_url, &paths)?;
    let window = app_handle.get_webview_window("main").ok_or_else(|| {
        io::Error::new(io::ErrorKind::NotFound, "main Tauri window is unavailable")
    })?;
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    window
        .navigate(target_url)
        .map_err(|error| io::Error::other(error.to_string()))
}

pub(crate) fn build_open_target_url(base_url: &Url, paths: &[PathBuf]) -> io::Result<Url> {
    let valid_paths = canonicalize_open_paths(paths)?;

    // A workspace takes precedence over ordinary files and folders in a Finder batch.
    if let Some(workspace) = valid_paths.iter().find(|path| is_workspace_path(path)) {
        // The browser Workbench is connected to this server through a remote
        // authority. In that mode `workspace` must be an absolute filesystem
        // path (for example `/Users/name/project.code-workspace`), not a
        // `file://` URI. WorkspaceProvider turns leading-slash values into
        // `vscode-remote://<authority>/...` URIs.
        let workspace_path = remote_workspace_path(workspace);
        let mut target_url = base_url.clone();
        target_url
            .query_pairs_mut()
            .append_pair("workspace", &workspace_path);
        return Ok(target_url);
    }

    // A selected folder opens as a workspace folder. When a Finder batch mixes
    // folders with files, prefer the first folder rather than silently losing
    // the selected workspace context.
    if let Some(folder) = valid_paths.iter().find(|path| path.is_dir()) {
        // `folder` is a remote absolute path, not a file URI. The web
        // Workbench recognizes a leading-slash value as a resource on its
        // configured remote authority.
        let folder_path = remote_workspace_path(folder);
        let mut target_url = base_url.clone();
        target_url
            .query_pairs_mut()
            .append_pair("folder", &folder_path);
        return Ok(target_url);
    }

    let files: Vec<&PathBuf> = valid_paths.iter().filter(|path| path.is_file()).collect();
    if files.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "none of the opened paths are files, folders, or workspaces",
        ));
    }

    // Keep the folder context when all files share a parent. For files from
    // different directories, the Workbench payload opens each remote URI
    // independently and does not invent a single workspace root.
    let common_parent = files
        .first()
        .and_then(|path| path.parent())
        .filter(|parent| files.iter().all(|path| path.parent() == Some(*parent)));

    // Web/REH consumes a JSON array of ["openFile", "vscode-remote://..."]
    // pairs. Keep all files from a Finder batch instead of selecting just one.
    let mut payload_items = Vec::with_capacity(files.len());
    for file in &files {
        payload_items.push(("openFile", build_remote_file_uri(base_url, file.as_path())?));
    }
    let payload = serde_json::to_string(&payload_items).map_err(|error| {
        io::Error::other(format!("could not encode file-open payload: {error}"))
    })?;

    let mut target_url = base_url.clone();
    if let Some(parent) = common_parent {
        let parent_path = remote_workspace_path(parent);
        target_url
            .query_pairs_mut()
            .append_pair("folder", &parent_path);
    }
    target_url
        .query_pairs_mut()
        .append_pair("payload", &payload);
    Ok(target_url)
}

/// Converts a canonical local path into the simplified remote path format
/// understood by Workbench's WorkspaceProvider. Windows drive-letter paths
/// need a leading slash so they are interpreted as vscode-remote paths rather
/// than URI schemes (for example, /C:/Users/name/project).
fn remote_workspace_path(path: &Path) -> String {
    let value = path.to_string_lossy().replace('\\', "/");
    let bytes = value.as_bytes();
    if bytes.len() >= 3 && bytes[1] == b':' && bytes[2] == b'/' {
        format!("/{value}")
    } else {
        value
    }
}

fn canonicalize_open_paths(paths: &[PathBuf]) -> io::Result<Vec<PathBuf>> {
    if paths.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "no filesystem paths were supplied",
        ));
    }

    let mut valid = Vec::with_capacity(paths.len());
    for path in paths {
        match fs::canonicalize(path) {
            Ok(path) => valid.push(path),
            Err(error) if paths.len() == 1 => return Err(error),
            Err(error) => eprintln!(
                "Ignoring unavailable Finder/dropped path {}: {error}",
                path.display()
            ),
        }
    }
    if valid.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "none of the opened paths exist",
        ));
    }
    Ok(valid)
}

fn build_remote_file_uri(base_url: &Url, file_path: &Path) -> io::Result<String> {
    // `url` deliberately prevents changing a special URL scheme such as `file`
    // into a non-special scheme such as `vscode-remote`. Build the hierarchical
    // remote URI from the already percent-encoded file URL path instead.
    let file_url = Url::from_file_path(file_path).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!(
                "Could not convert selected file to a URI: {}",
                file_path.display()
            ),
        )
    })?;
    let host = base_url
        .host_str()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Workbench URL has no host"))?;
    // `host_str()` returns an unbracketed IPv6 literal; URL authorities require
    // brackets around IPv6 hosts. IPv4 addresses and DNS names need no change.
    let authority_host = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]")
    } else {
        host.to_string()
    };
    let authority = match base_url.port() {
        Some(port) => format!("{authority_host}:{port}"),
        None => authority_host,
    };
    let remote_uri = format!("vscode-remote://{authority}{}", file_url.path());
    let parsed = Url::parse(&remote_uri).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Could not construct VS Code remote file URI: {error}"),
        )
    })?;
    Ok(parsed.to_string())
}

fn is_workspace_path(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.eq_ignore_ascii_case("code-workspace"))
        .unwrap_or(false)
}

#[cfg(test)]
mod remote_path_tests {
    use super::remote_workspace_path;
    use std::path::Path;

    #[test]
    fn windows_drive_paths_become_remote_absolute_paths() {
        assert_eq!(
            remote_workspace_path(Path::new("C:\\Users\\Developer\\project")),
            "/C:/Users/Developer/project"
        );
    }

    #[test]
    fn unix_absolute_paths_remain_absolute() {
        assert_eq!(
            remote_workspace_path(Path::new("/home/developer/project")),
            "/home/developer/project"
        );
    }
}

