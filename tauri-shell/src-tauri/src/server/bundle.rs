use std::fs;
use std::io;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use tauri::Manager;

use super::{ServerBoundaryError, ServerBoundaryErrorKind};

#[cfg(windows)]
pub(crate) const SERVER_EXECUTABLE: &str = "code-server-oss.cmd";
#[cfg(not(windows))]
pub(crate) const SERVER_EXECUTABLE: &str = "code-server-oss";

#[cfg(windows)]
const SERVER_NODE_EXECUTABLE: &str = "node.exe";
#[cfg(not(windows))]
const SERVER_NODE_EXECUTABLE: &str = "node";

const SERVER_DIRECTORY_NAME: &str = "vscode-server-web";

#[cfg(debug_assertions)]
fn development_server_candidates(repository_root: &Path) -> Vec<PathBuf> {
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    const TARGET: &str = "darwin-arm64";
    #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
    const TARGET: &str = "darwin-x64";
    #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
    const TARGET: &str = "linux-x64";
    #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
    const TARGET: &str = "linux-arm64";
    #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    const TARGET: &str = "win32-x64";
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    const TARGET: &str = "win32-arm64";

    let mut candidates = Vec::with_capacity(4);
    if let Some(build_root) = repository_root.parent() {
        candidates.push(build_root.join(format!("vscode-reh-web-{TARGET}")));
        candidates.push(build_root.join(format!("vscode-server-{TARGET}-web")));
    }
    candidates.push(repository_root.join(format!("vscode-reh-web-{TARGET}")));
    candidates.push(repository_root.join(format!("vscode-server-{TARGET}-web")));
    candidates
}

#[cfg(debug_assertions)]
fn resolve_development_server_directory() -> Option<PathBuf> {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repository_root = manifest_dir.parent()?.parent()?;

    development_server_candidates(repository_root)
        .into_iter()
        .find(|candidate| candidate.join("bin").join(SERVER_EXECUTABLE).is_file())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct ServerBundleIdentity {
    pub(super) commit: String,
    pub(super) version: String,
}

const EXPECTED_SERVER_COMMIT: &str = env!("VSCODE_TAURI_EXPECTED_SERVER_COMMIT");
const EXPECTED_SERVER_VERSION: &str = env!("VSCODE_TAURI_EXPECTED_SERVER_VERSION");

fn require_server_executable(path: &Path) -> io::Result<()> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "server runtime component is not a regular file: {}",
                path.display()
            ),
        ));
    }

    #[cfg(unix)]
    {
        if metadata.permissions().mode() & 0o111 == 0 {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!(
                    "server runtime component is not executable: {}",
                    path.display()
                ),
            ));
        }
    }

    Ok(())
}

pub(super) fn validate_server_bundle_directory(
    directory: &Path,
    expected_commit: &str,
    expected_version: &str,
) -> io::Result<ServerBundleIdentity> {
    let product_path = directory.join("product.json");
    let product_bytes = fs::read(&product_path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!(
                "server product metadata is unavailable at {}: {error}",
                product_path.display()
            ),
        )
    })?;
    let product: serde_json::Value = serde_json::from_slice(&product_bytes).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!(
                "server product metadata is invalid JSON at {}: {error}",
                product_path.display()
            ),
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
                    format!(
                        "server product metadata is missing non-empty '{field}': {}",
                        product_path.display()
                    ),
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
    require_server_executable(&directory.join(SERVER_NODE_EXECUTABLE))?;

    for required in [
        directory.join("out").join("server-main.js"),
        directory.join("node_modules"),
        directory.join("extensions"),
    ] {
        if !required.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!(
                    "required server package component is missing: {}",
                    required.display()
                ),
            ));
        }
    }

    Ok(identity)
}

fn validate_and_canonicalize_server_directory(
    directory: &Path,
) -> Result<PathBuf, ServerBoundaryError> {
    let canonical = fs::canonicalize(directory).map_err(|source| {
        ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageResolution,
            "canonicalize_server_directory",
            Some(directory),
            source,
        )
    })?;
    let identity = validate_server_bundle_directory(
        &canonical,
        EXPECTED_SERVER_COMMIT,
        EXPECTED_SERVER_VERSION,
    )
    .map_err(|source| {
        ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageValidation,
            "validate_server_bundle_directory",
            Some(&canonical),
            source,
        )
    })?;
    eprintln!(
        "Validated VS Code server package identity: commit={} version={}",
        identity.commit, identity.version
    );
    Ok(canonical)
}

pub(crate) fn resolve_server_directory(
    handle: &tauri::AppHandle,
) -> Result<PathBuf, ServerBoundaryError> {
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
        return Err(ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageResolution,
            "resolve_server_directory",
            None,
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "VSCODE_TAURI_SERVER_DIR is disabled in production; the app must use its bundled server resources",
            ),
        ));
    }

    let resource_dir = handle.path().resource_dir().map_err(|source| {
        ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageResolution,
            "resolve_tauri_resource_directory",
            None,
            io::Error::other(source.to_string()),
        )
    })?;
    let canonical_resource_dir = fs::canonicalize(&resource_dir).map_err(|source| {
        ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageResolution,
            "canonicalize_tauri_resource_directory",
            Some(&resource_dir),
            source,
        )
    })?;
    let packaged = canonical_resource_dir
        .join("resources")
        .join(SERVER_DIRECTORY_NAME);
    let canonical_packaged = fs::canonicalize(&packaged).map_err(|source| {
        ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageResolution,
            "canonicalize_packaged_server_directory",
            Some(&packaged),
            source,
        )
    })?;

    if !canonical_packaged.starts_with(&canonical_resource_dir) {
        return Err(ServerBoundaryError::from_io(
            ServerBoundaryErrorKind::PackageValidation,
            "verify_packaged_server_containment",
            Some(&canonical_packaged),
            io::Error::new(
                io::ErrorKind::PermissionDenied,
                "packaged VS Code server directory resolves outside the application resource directory",
            ),
        ));
    }

    validate_and_canonicalize_server_directory(&canonical_packaged)
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::development_server_candidates;
    use std::path::Path;

    #[test]
    fn development_server_candidates_match_target_staging_precedence() {
        let repository_root = Path::new("/workspace/vscode");
        let build_root = Path::new("/workspace");

        #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
        const TARGET: &str = "darwin-arm64";
        #[cfg(all(target_os = "macos", target_arch = "x86_64"))]
        const TARGET: &str = "darwin-x64";
        #[cfg(all(target_os = "linux", target_arch = "x86_64"))]
        const TARGET: &str = "linux-x64";
        #[cfg(all(target_os = "linux", target_arch = "aarch64"))]
        const TARGET: &str = "linux-arm64";
        #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
        const TARGET: &str = "win32-x64";
        #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
        const TARGET: &str = "win32-arm64";

        assert_eq!(
            development_server_candidates(repository_root),
            vec![
                build_root.join(format!("vscode-reh-web-{TARGET}")),
                build_root.join(format!("vscode-server-{TARGET}-web")),
                repository_root.join(format!("vscode-reh-web-{TARGET}")),
                repository_root.join(format!("vscode-server-{TARGET}-web")),
            ]
        );
    }
}
