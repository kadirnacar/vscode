use std::fs;
use std::io;
use std::path::{Path,PathBuf};
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use tauri::Manager;

pub(crate) const SERVER_EXECUTABLE: &str = "code-server-oss";
const SERVER_DIRECTORY_NAME: &str = "vscode-server-web";

#[cfg(debug_assertions)]
fn resolve_development_server_directory() -> Option<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repository_root = manifest_dir.parent()?.parent()?;
    let mut development_candidates = vec![repository_root.join("vscode-server-darwin-arm64-web")];
    if let Some(build_root) = repository_root.parent() {
        development_candidates.push(build_root.join("vscode-reh-web-darwin-arm64"));
        development_candidates.push(build_root.join("vscode-server-darwin-arm64-web"));
    }

    development_candidates
        .into_iter()
        .find(|candidate| candidate.join("bin").join(SERVER_EXECUTABLE).is_file())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ServerBundleIdentity {
    pub(crate) commit: String,
    pub(crate) version: String,
}

const EXPECTED_SERVER_COMMIT: &str = env!("VSCODE_TAURI_EXPECTED_SERVER_COMMIT");
const EXPECTED_SERVER_VERSION: &str = env!("VSCODE_TAURI_EXPECTED_SERVER_VERSION");

fn require_server_executable(path: &Path) -> io::Result<()> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("server runtime component is not a regular file: {}", path.display()),
        ));
    }

    #[cfg(unix)]
    {
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("server runtime component is not executable: {}", path.display()),
            ));
        }
    }

    Ok(())
}

pub(crate) fn validate_server_bundle_directory(
    directory: &Path,
    expected_commit: &str,
    expected_version: &str,
) -> io::Result<ServerBundleIdentity> {
    let product_path = directory.join("product.json");
    let product_bytes = fs::read(&product_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("server product metadata is unavailable at {}: {error}", product_path.display()),
        )
    })?;
    let product: serde_json::Value = serde_json::from_slice(&product_bytes).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("server product metadata is invalid JSON at {}: {error}", product_path.display()),
        )
    })?;

    let read_identity = |field: &str| -> io::Result<String> {
        product
            .get(field)
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("server product metadata is missing non-empty '{field}': {}", product_path.display()),
                )
            })
    };

    let identity = ServerBundleIdentity {
        commit: read_identity("commit")?,
        version: read_identity("version")?,
    };

    if !expected_commit.is_empty() && identity.commit != expected_commit {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "server commit mismatch: staged build expects {}, package contains {}",
                expected_commit, identity.commit
            ),
        ));
    }
    if !expected_version.is_empty() && identity.version != expected_version {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "server version mismatch: staged build expects {}, package contains {}",
                expected_version, identity.version
            ),
        ));
    }

    require_server_executable(&directory.join("bin").join(SERVER_EXECUTABLE))?;
    require_server_executable(&directory.join("node"))?;

    for required in [
        directory.join("out").join("server-main.js"),
        directory.join("node_modules"),
        directory.join("extensions"),
    ] {
        if !required.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("required server package component is missing: {}", required.display()),
            ));
        }
    }

    if directory.join("extensions").join("copilot").exists() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "GitHub Copilot Chat is present in the default Tauri server package",
        ));
    }
    if product.get("defaultChatAgent").is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "server product.json unexpectedly declares defaultChatAgent",
        ));
    }
    let has_copilot_chat_auto_update = product
        .get("builtInExtensionsEnabledWithAutoUpdates")
        .and_then(serde_json::Value::as_array)
        .is_some_and(|extensions| extensions.iter().any(|extension| {
            extension.as_str().is_some_and(|id| id.eq_ignore_ascii_case("github.copilot-chat"))
        }));
    if has_copilot_chat_auto_update {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "server product.json still auto-updates the omitted GitHub.copilot-chat extension",
        ));
    }
    let has_copilot_chat_auth_grant = product
        .get("trustedExtensionAuthAccess")
        .and_then(serde_json::Value::as_object)
        .is_some_and(|providers| providers.values().any(|extensions| {
            extensions.as_array().is_some_and(|ids| ids.iter().any(|extension| {
                extension.as_str().is_some_and(|id| id.eq_ignore_ascii_case("github.copilot-chat"))
            }))
        }));
    if has_copilot_chat_auth_grant {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "server product.json still grants auth access to the omitted GitHub.copilot-chat extension",
        ));
    }

    Ok(identity)
}

fn validate_and_canonicalize_server_directory(directory: &Path) -> io::Result<PathBuf> {
    let canonical = fs::canonicalize(directory)?;
    let identity = validate_server_bundle_directory(
        &canonical,
        EXPECTED_SERVER_COMMIT,
        EXPECTED_SERVER_VERSION,
    )?;
    eprintln!(
        "Validated VS Code server package identity: commit={} version={}",
        identity.commit, identity.version
    );
    Ok(canonical)
}

pub(crate) fn resolve_server_directory(handle: &tauri::AppHandle) -> io::Result<PathBuf> {
    #[cfg(debug_assertions)]
    {
        if let Some(explicit) = std::env::var_os("VSCODE_TAURI_SERVER_DIR") {
            return validate_and_canonicalize_server_directory(&PathBuf::from(explicit));
        }
        if let Some(development) = resolve_development_server_directory() {
            return validate_and_canonicalize_server_directory(&development);
        }
    }

    #[cfg(not(debug_assertions))]
    if std::env::var_os("VSCODE_TAURI_SERVER_DIR").is_some() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "VSCODE_TAURI_SERVER_DIR is disabled in production; the app must use its bundled server resources",
        ));
    }

    let resource_dir = handle.path().resource_dir().map_err(|error| {
        io::Error::other(format!("could not resolve the Tauri application resource directory: {error}"))
    })?;
    let canonical_resource_dir = fs::canonicalize(&resource_dir).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("Tauri application resource directory is unavailable: {}: {error}", resource_dir.display()),
        )
    })?;
    let packaged = canonical_resource_dir.join("resources").join(SERVER_DIRECTORY_NAME);
    let canonical_packaged = fs::canonicalize(&packaged).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("packaged VS Code server directory is unavailable: {}: {error}", packaged.display()),
        )
    })?;

    if !canonical_packaged.starts_with(&canonical_resource_dir) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "packaged VS Code server directory resolves outside the application resource directory",
        ));
    }

    validate_and_canonicalize_server_directory(&canonical_packaged)
}

