use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::runtime::{RuntimeLock, RUNTIME_LOCK_FILE};

pub(crate) const INSTANCE_ID_ENV: &str = "VSCODE_TAURI_INSTANCE_ID";
pub(crate) const INITIAL_PAYLOAD_ENV: &str = "VSCODE_TAURI_INITIAL_PAYLOAD";
const PRIMARY_INSTANCE_ID: &str = "primary";
const MAX_INITIAL_PAYLOAD_ITEMS: usize = 8;
const MAX_INITIAL_PAYLOAD_VALUE_LENGTH: usize = 4096;

pub(crate) fn current_instance_id() -> io::Result<String> {
    let Some(value) = env::var_os(INSTANCE_ID_ENV) else {
        return Ok(PRIMARY_INSTANCE_ID.to_string());
    };
    let value = value.into_string().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Tauri instance ID is not valid UTF-8",
        )
    })?;
    let id = uuid::Uuid::parse_str(&value).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("invalid Tauri instance ID: {error}"),
        )
    })?;
    Ok(id.simple().to_string())
}

pub(crate) fn instance_data_directory(app_data_dir: &Path, instance_id: &str) -> PathBuf {
    if instance_id == PRIMARY_INSTANCE_ID {
        app_data_dir.to_path_buf()
    } else {
        app_data_dir.join("instances").join(instance_id)
    }
}

pub(crate) fn validate_initial_payload(payload: &[(String, String)]) -> io::Result<()> {
    if payload.len() > MAX_INITIAL_PAYLOAD_ITEMS {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "new-window Workbench payload contains too many items",
        ));
    }

    for (key, value) in payload {
        if !matches!(
            key.as_str(),
            "extensionDevelopmentPath" | "debugId" | "inspect-brk-extensions" | "profile"
        ) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unsupported new-window Workbench payload key: {key}"),
            ));
        }
        if value.len() > MAX_INITIAL_PAYLOAD_VALUE_LENGTH
            || value
                .chars()
                .any(|character| matches!(character, '\n' | '\r' | '\0'))
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "new-window Workbench payload value is invalid or too long",
            ));
        }
    }
    Ok(())
}

pub(crate) fn parse_initial_payload(contents: &str) -> io::Result<Vec<(String, String)>> {
    let payload: Vec<(String, String)> = serde_json::from_str(contents).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("invalid new-window Workbench payload: {error}"),
        )
    })?;
    validate_initial_payload(&payload)?;
    Ok(payload)
}

pub(crate) fn load_initial_payload() -> io::Result<Option<Vec<(String, String)>>> {
    let Some(value) = env::var_os(INITIAL_PAYLOAD_ENV) else {
        return Ok(None);
    };
    let value = value.into_string().map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "new-window Workbench payload is not valid UTF-8",
        )
    })?;
    parse_initial_payload(&value).map(Some)
}

/// Recover inactive instance runtimes without disturbing sibling app processes.
/// Each instance has its own kernel lock; a live sibling returns WouldBlock and
/// keeps its REH server untouched.
pub(crate) fn recover_inactive_instance_runtimes(
    app_data_dir: &Path,
    active_instance_dir: &Path,
) -> io::Result<()> {
    let mut candidates = vec![app_data_dir.to_path_buf()];
    let instances_dir = app_data_dir.join("instances");
    match fs::read_dir(&instances_dir) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    candidates.push(entry.path());
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    for directory in candidates {
        if directory == active_instance_dir {
            continue;
        }
        let lock_path = directory.join(RUNTIME_LOCK_FILE);
        if !lock_path.is_file() {
            continue;
        }

        match RuntimeLock::acquire(&lock_path) {
            Ok(lock) => {
                eprintln!(
                    "Checked inactive Tauri instance runtime: {}",
                    directory.display()
                );
                drop(lock);
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                // A sibling Tauri application still owns this instance.
            }
            Err(error) => {
                return Err(io::Error::new(
                    error.kind(),
                    format!(
                        "could not safely recover Tauri instance {}: {error}",
                        directory.display()
                    ),
                ));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{instance_data_directory, parse_initial_payload};
    use std::path::Path;

    #[test]
    fn primary_instance_preserves_the_legacy_app_data_layout() {
        assert_eq!(
            instance_data_directory(Path::new("/app-data"), "primary"),
            Path::new("/app-data")
        );
    }

    #[test]
    fn secondary_instance_uses_a_dedicated_runtime_directory() {
        assert_eq!(
            instance_data_directory(Path::new("/app-data"), "abc123"),
            Path::new("/app-data/instances/abc123")
        );
    }

    #[test]
    fn initial_payload_rejects_unknown_keys_and_control_characters() {
        assert!(parse_initial_payload(r#"[["unknown","value"]]"#).is_err());
        assert!(parse_initial_payload(r#"[["profile","bad\nvalue"]]"#).is_err());
    }
}
