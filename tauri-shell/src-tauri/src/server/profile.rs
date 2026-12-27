use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::net::TcpListener;
#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
#[cfg(windows)]
use std::process::Command;

use super::file_lock::lock_exclusive;
const SERVER_PORT_FILE: &str = "server-port";
const CONNECTION_TOKEN_FILE: &str = "connection-token";
const CHAT_FEATURES_RESTORED_MARKER: &str = "chat-features-restored-v1";
const CHAT_FEATURES_SETTING: &str = "chat.disableAIFeatures";

pub(crate) fn prepare_private_directory(path: &Path) -> io::Result<()> {
    fs::create_dir_all(path)?;
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
    #[cfg(windows)]
    set_windows_private_acl(path, true)?;
    Ok(())
}

/// Reads the persisted Workbench port without attempting to reserve it.
pub(crate) fn read_persisted_server_port(app_data_dir: &Path) -> io::Result<u16> {
    let path = app_data_dir.join(SERVER_PORT_FILE);
    let contents = fs::read_to_string(&path)?;
    let port = contents.trim().parse::<u16>().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("persisted Workbench port file is invalid: {error}"),
        )
    })?;
    if port == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "persisted Workbench port must be between 1 and 65535",
        ));
    }
    Ok(port)
}

/// Loads the stable Workbench HTTP port, allocating one only on first launch.
///
/// VS Code's browser Workbench stores some global UI state in origin-scoped
/// browser storage. Using `--port 0` on every launch changes the origin and makes
/// the app appear to forget themes and extension enablement. If a persisted port
/// is occupied, fail closed rather than silently selecting a new origin.
pub(crate) fn load_or_create_server_port(app_data_dir: &Path) -> io::Result<u16> {
    let port_path = app_data_dir.join(SERVER_PORT_FILE);

    match fs::read_to_string(&port_path) {
        Ok(contents) => {
            let port = contents.trim().parse::<u16>().map_err(|error| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("persisted Workbench port file is invalid: {error}"),
                )
            })?;
            if port == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "persisted Workbench port must be between 1 and 65535",
                ));
            }

            let probe = TcpListener::bind(("127.0.0.1", port)).map_err(|error| {
                io::Error::new(
                    error.kind(),
                    format!(
                        "persisted Workbench port {port} is unavailable; refusing to change the browser origin. Stop the process using 127.0.0.1:{port}, or deliberately remove {} to allocate a new origin: {error}",
                        port_path.display()
                    ),
                )
            })?;
            drop(probe);
            Ok(port)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            // Keep the socket reserved while recording the chosen port, reducing
            // the race between selecting the port and spawning the VS Code server.
            let probe = TcpListener::bind(("127.0.0.1", 0))?;
            let port = probe.local_addr()?.port();
            if port == 0 {
                return Err(io::Error::new(
                    io::ErrorKind::AddrNotAvailable,
                    "the operating system returned an invalid Workbench port",
                ));
            }

            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&port_path)?;
            writeln!(file, "{port}")?;
            file.sync_all()?;
            set_file_permissions_private(&port_path)?;
            drop(probe);
            Ok(port)
        }
        Err(error) => Err(error),
    }
}

/// Loads the stable REH connection token, generating it only on first launch.
/// Every Tauri application window shares this value and existing WebViews keep
/// reconnecting to it if the shared REH process is restarted.
pub(crate) fn load_or_create_connection_token(app_data_dir: &Path) -> io::Result<String> {
    prepare_private_directory(app_data_dir)?;
    let token_path = app_data_dir.join(CONNECTION_TOKEN_FILE);
    let token = match fs::read_to_string(&token_path) {
        Ok(contents) => {
            let token = contents.trim();
            if token.is_empty()
                || token.len() > 256
                || token.chars().any(|character| character.is_control())
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "persisted Workbench connection token is invalid",
                ));
            }
            token.to_string()
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let token = uuid::Uuid::new_v4().to_string().to_ascii_uppercase();
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&token_path)?;
            file.write_all(token.as_bytes())?;
            file.sync_all()?;
            token
        }
        Err(error) => return Err(error),
    };
    set_file_permissions_private(&token_path)?;
    Ok(token)
}

pub(super) fn set_file_permissions_private(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    #[cfg(windows)]
    set_windows_private_acl(path, fs::metadata(path)?.is_dir())?;
    Ok(())
}

#[cfg(windows)]
fn set_windows_private_acl(path: &Path, directory: bool) -> io::Result<()> {
    let identity = Command::new("whoami.exe")
        .args(["/user", "/fo", "csv", "/nh"])
        .output()?;
    if !identity.status.success() {
        return Err(io::Error::other(
            "could not resolve the current Windows user SID for private app-data permissions",
        ));
    }

    let output = String::from_utf8_lossy(&identity.stdout);
    let sid = output
        .lines()
        .find_map(|line| {
            line.split(',')
                .nth(1)
                .map(|value| value.trim().trim_matches('\"'))
                .filter(|value| value.starts_with("S-1-"))
        })
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                "whoami did not return a valid Windows user SID",
            )
        })?;

    let permission = if directory { "(OI)(CI)F" } else { "F" };
    let grant = format!("*{sid}:{permission}");
    let result = Command::new("icacls.exe")
        .arg(path)
        .arg("/inheritance:r")
        .arg("/grant:r")
        .arg(&grant)
        .output()?;
    if !result.status.success() {
        let detail = String::from_utf8_lossy(&result.stderr);
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!(
                "could not restrict app-data ACL to the current user: {}",
                detail.trim()
            ),
        ));
    }
    Ok(())
}

/// One-time migration for Tauri profiles created while built-in Chat/Agents were forcibly disabled.
/// It reverses only that setting, preserves unrelated JSONC content, and leaves future changes
/// under the user's control instead of reapplying a Tauri-specific opt-out on every launch.
pub(crate) fn restore_tauri_chat_features(user_data_dir: &Path) -> io::Result<()> {
    prepare_private_directory(user_data_dir)?;
    let migration_lock_path = user_data_dir.join(".tauri-profile-migration.lock");
    let migration_lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&migration_lock_path)?;
    set_file_permissions_private(&migration_lock_path)?;
    lock_exclusive(&migration_lock)?;
    let _migration_lock = migration_lock;

    let marker_path = user_data_dir.join(CHAT_FEATURES_RESTORED_MARKER);
    if marker_path.exists() {
        return Ok(());
    }

    let user_dir = user_data_dir.join("User");
    fs::create_dir_all(&user_dir)?;
    let settings_path = user_dir.join("settings.json");
    let current = match fs::read_to_string(&settings_path) {
        Ok(contents) => contents,
        Err(error) if error.kind() == io::ErrorKind::NotFound => "{}\n".to_string(),
        Err(error) => return Err(error),
    };
    let updated = set_jsonc_boolean_setting(&current, CHAT_FEATURES_SETTING, false)?;
    if updated != current {
        let temp = user_dir.join(format!(
            ".settings.json.tauri-chat-restore-{}.tmp",
            uuid::Uuid::new_v4().simple()
        ));
        fs::write(&temp, updated.as_bytes())?;
        set_file_permissions_private(&temp)?;
        fs::rename(&temp, &settings_path)?;
    }

    let mut marker = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&marker_path)?;
    marker.write_all(b"built-in Chat and Agents restored\n")?;
    marker.sync_all()?;
    set_file_permissions_private(&marker_path)?;
    Ok(())
}

fn set_jsonc_boolean_setting(contents: &str, key: &str, value: bool) -> io::Result<String> {
    let bytes = contents.as_bytes();
    let first = skip_jsonc_trivia(bytes, 0, bytes.len())?;
    if first >= bytes.len() || bytes[first] != b'{' {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "Tauri user settings must contain a top-level JSON object",
        ));
    }
    let close = find_jsonc_object_end(bytes, first)?;
    let mut cursor = first + 1;
    let mut saw_property = false;
    let mut trailing_comma = false;
    let mut ranges = Vec::new();
    loop {
        cursor = skip_jsonc_trivia(bytes, cursor, close)?;
        if cursor >= close {
            break;
        }
        if bytes[cursor] == b',' {
            trailing_comma = true;
            cursor += 1;
            continue;
        }
        if bytes[cursor] != b'"' {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unsupported top-level JSONC property",
            ));
        }
        let key_end = jsonc_string_end(bytes, cursor, close)?;
        let property: String = serde_json::from_str(&contents[cursor..key_end]).map_err(|e| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                format!("invalid settings key: {e}"),
            )
        })?;
        cursor = skip_jsonc_trivia(bytes, key_end, close)?;
        if cursor >= close || bytes[cursor] != b':' {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "settings property is missing ':'",
            ));
        }
        let start = skip_jsonc_trivia(bytes, cursor + 1, close)?;
        let end = scan_jsonc_value_end(bytes, start, close)?;
        if end <= start {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "settings property has no value",
            ));
        }
        if property == key {
            ranges.push((start, end));
        }
        saw_property = true;
        cursor = skip_jsonc_trivia(bytes, end, close)?;
        if cursor < close && bytes[cursor] == b',' {
            trailing_comma = true;
            cursor += 1;
        } else if cursor >= close {
            trailing_comma = false;
            break;
        } else {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid settings property separator",
            ));
        }
    }
    let mut output = contents.to_string();
    if !ranges.is_empty() {
        for (start, end) in ranges.into_iter().rev() {
            output.replace_range(start..end, if value { "true" } else { "false" });
        }
        return Ok(output);
    }
    let separator = if saw_property && !trailing_comma {
        ","
    } else {
        ""
    };
    output.insert_str(
        close,
        &format!(
            "{separator}\n  \"{key}\": {}\n",
            if value { "true" } else { "false" }
        ),
    );
    Ok(output)
}

fn skip_jsonc_trivia(bytes: &[u8], mut i: usize, end: usize) -> io::Result<usize> {
    loop {
        while i < end && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i + 1 >= end || bytes[i] != b'/' {
            return Ok(i);
        }
        match bytes[i + 1] {
            b'/' => {
                i += 2;
                while i < end && bytes[i] != b'\n' && bytes[i] != b'\r' {
                    i += 1;
                }
            }
            b'*' => {
                let close = bytes[i + 2..end]
                    .windows(2)
                    .position(|p| p == b"*/")
                    .ok_or_else(|| {
                        io::Error::new(io::ErrorKind::InvalidData, "unterminated JSONC comment")
                    })?;
                i += close + 4;
            }
            _ => return Ok(i),
        }
    }
}

fn jsonc_string_end(bytes: &[u8], start: usize, end: usize) -> io::Result<usize> {
    let mut i = start + 1;
    let mut escaped = false;
    while i < end {
        let b = bytes[i];
        if escaped {
            escaped = false;
        } else if b == b'\\' {
            escaped = true;
        } else if b == b'"' {
            return Ok(i + 1);
        }
        i += 1;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "unterminated JSONC string",
    ))
}

fn find_jsonc_object_end(bytes: &[u8], start: usize) -> io::Result<usize> {
    let mut i = start;
    let mut depth = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i = jsonc_string_end(bytes, i, bytes.len())?;
            continue;
        }
        if bytes[i] == b'/' {
            let next = skip_jsonc_trivia(bytes, i, bytes.len())?;
            if next != i {
                i = next;
                continue;
            }
        }
        match bytes[i] {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.checked_sub(1).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "unbalanced settings object")
                })?;
                if depth == 0 {
                    return Ok(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "settings object is not closed",
    ))
}

fn scan_jsonc_value_end(bytes: &[u8], start: usize, end: usize) -> io::Result<usize> {
    let mut i = start;
    let mut objects = 0usize;
    let mut arrays = 0usize;
    let mut last = start;
    while i < end {
        if bytes[i] == b'"' {
            i = jsonc_string_end(bytes, i, end)?;
            last = i;
            continue;
        }
        if bytes[i] == b'/' {
            let next = skip_jsonc_trivia(bytes, i, end)?;
            if next != i {
                i = next;
                continue;
            }
        }
        match bytes[i] {
            b'{' => {
                objects += 1;
                i += 1;
                last = i;
            }
            b'}' if objects > 0 => {
                objects -= 1;
                i += 1;
                last = i;
            }
            b'}' if objects == 0 && arrays == 0 => break,
            b'[' => {
                arrays += 1;
                i += 1;
                last = i;
            }
            b']' if arrays > 0 => {
                arrays -= 1;
                i += 1;
                last = i;
            }
            b',' if objects == 0 && arrays == 0 => break,
            b if b.is_ascii_whitespace() => i += 1,
            _ => {
                i += 1;
                last = i;
            }
        }
    }
    Ok(last)
}

#[cfg(test)]
mod policy_tests {
    use super::{restore_tauri_chat_features, set_jsonc_boolean_setting};

    #[test]
    fn restores_chat_setting_without_replacing_existing_settings() {
        let updated = set_jsonc_boolean_setting(
            "{\n  \"editor.fontSize\": 14\n}\n",
            "chat.disableAIFeatures",
            false,
        )
        .unwrap();
        let parsed: serde_json::Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(parsed["editor.fontSize"], 14);
        assert_eq!(parsed["chat.disableAIFeatures"], false);
    }

    #[test]
    fn overrides_previous_true_and_is_idempotent() {
        let first = set_jsonc_boolean_setting(
            "{\"chat.disableAIFeatures\": true}",
            "chat.disableAIFeatures",
            false,
        )
        .unwrap();
        let second = set_jsonc_boolean_setting(&first, "chat.disableAIFeatures", false).unwrap();
        assert_eq!(first, second);
        let parsed: serde_json::Value = serde_json::from_str(&second).unwrap();
        assert_eq!(parsed["chat.disableAIFeatures"], false);
    }

    #[test]
    fn preserves_comments_and_trailing_comma() {
        let updated = set_jsonc_boolean_setting(
            "{\n // retained comment\n \"editor.tabSize\": 2,\n}\n",
            "chat.disableAIFeatures",
            false,
        )
        .unwrap();
        assert!(updated.contains("// retained comment"));
        assert!(updated.contains("\"editor.tabSize\": 2"));
        assert!(updated.contains("\"chat.disableAIFeatures\": false"));
    }

    #[test]
    fn overrides_duplicate_setting_entries() {
        let updated = set_jsonc_boolean_setting(
            "{\"chat.disableAIFeatures\": true,\"chat.disableAIFeatures\": true}",
            "chat.disableAIFeatures",
            false,
        )
        .unwrap();
        assert_eq!(
            updated.matches("\"chat.disableAIFeatures\": false").count(),
            2
        );
        assert!(!updated.contains("\"chat.disableAIFeatures\": true"));
    }

    #[test]
    fn connection_token_is_stable_across_server_restarts() {
        let root =
            std::env::temp_dir().join(format!("tauri-connection-token-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&root).unwrap();

        let first = super::load_or_create_connection_token(&root).unwrap();
        let second = super::load_or_create_connection_token(&root).unwrap();
        assert_eq!(first, second);
        assert!(!first.is_empty());

        std::fs::write(root.join("connection-token"), "existing-session-token").unwrap();
        assert_eq!(
            super::load_or_create_connection_token(&root).unwrap(),
            "existing-session-token"
        );
        std::fs::write(root.join("connection-token"), "invalid\ntoken").unwrap();
        assert!(super::load_or_create_connection_token(&root).is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn restores_chat_once_then_leaves_later_user_changes_untouched() {
        let root =
            std::env::temp_dir().join(format!("tauri-chat-restore-{}", uuid::Uuid::new_v4()));
        let user = root.join("User");
        std::fs::create_dir_all(&user).unwrap();
        let settings = user.join("settings.json");
        std::fs::write(&settings, "{\"chat.disableAIFeatures\": true}").unwrap();

        restore_tauri_chat_features(&root).unwrap();
        let restored: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
        assert_eq!(restored["chat.disableAIFeatures"], false);

        std::fs::write(&settings, "{\"chat.disableAIFeatures\": true}").unwrap();
        restore_tauri_chat_features(&root).unwrap();
        let later: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&settings).unwrap()).unwrap();
        assert_eq!(later["chat.disableAIFeatures"], true);

        let _ = std::fs::remove_dir_all(root);
    }
}
