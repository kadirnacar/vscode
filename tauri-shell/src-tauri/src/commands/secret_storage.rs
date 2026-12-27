use std::sync::Mutex;

use tauri::State;

const MAX_SECRET_KEY_BYTES: usize = 512;

#[derive(Default)]
pub(crate) struct SecretStorageState {
    /// Serializes access to the native credential store and the shared secret-key index.
    operations: Mutex<()>,
}

fn validate_secret_key(key: &str) -> Result<(), String> {
    if key.is_empty() || key.len() > MAX_SECRET_KEY_BYTES || key.as_bytes().contains(&0) {
        return Err("Invalid secret-storage key.".to_string());
    }
    Ok(())
}

#[tauri::command]
pub(crate) fn secret_storage_get(
    state: State<'_, SecretStorageState>,
    key: String,
) -> Result<Option<String>, String> {
    let _guard = state
        .operations
        .lock()
        .map_err(|_| "Secret storage is unavailable.".to_string())?;
    validate_secret_key(&key)?;
    platform::get(&key)
}

#[tauri::command]
pub(crate) fn secret_storage_set(
    state: State<'_, SecretStorageState>,
    key: String,
    value: String,
) -> Result<(), String> {
    let _guard = state
        .operations
        .lock()
        .map_err(|_| "Secret storage is unavailable.".to_string())?;
    validate_secret_key(&key)?;
    platform::set(&key, &value)
}

#[tauri::command]
pub(crate) fn secret_storage_delete(
    state: State<'_, SecretStorageState>,
    key: String,
) -> Result<(), String> {
    let _guard = state
        .operations
        .lock()
        .map_err(|_| "Secret storage is unavailable.".to_string())?;
    validate_secret_key(&key)?;
    platform::delete(&key)
}

#[tauri::command]
pub(crate) fn secret_storage_keys(
    state: State<'_, SecretStorageState>,
) -> Result<Vec<String>, String> {
    let _guard = state
        .operations
        .lock()
        .map_err(|_| "Secret storage is unavailable.".to_string())?;
    platform::keys()
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
mod platform {
    use keyring::{Entry, Error as KeyringError};

    const SERVICE: &str = "com.kadirnacar.code-tauri.vscode-secrets";
    const INDEX_ACCOUNT: &str = "__vscode_secret_storage_index_v1__";
    const SECRET_ACCOUNT_PREFIX: &str = "secret:";

    fn entry(account: &str) -> Result<Entry, String> {
        Entry::new(SERVICE, account)
            .map_err(|error| format!("Could not access the native credential-store entry: {error}"))
    }

    fn secret_account(key: &str) -> String {
        format!("{SECRET_ACCOUNT_PREFIX}{key}")
    }

    fn read_index() -> Result<Vec<String>, String> {
        match entry(INDEX_ACCOUNT)?.get_password() {
            Ok(value) => {
                let keys: Vec<String> = serde_json::from_str(&value).map_err(|_| {
                    "The native credential-store secret index is invalid.".to_string()
                })?;
                for key in &keys {
                    super::validate_secret_key(key)?;
                }
                Ok(keys)
            }
            Err(KeyringError::NoEntry) => Ok(Vec::new()),
            Err(error) => Err(format!(
                "Could not read the native credential-store secret index: {error}"
            )),
        }
    }

    fn write_index(keys: &[String]) -> Result<(), String> {
        let value = serde_json::to_string(keys)
            .map_err(|error| format!("Could not serialize the secret index: {error}"))?;
        entry(INDEX_ACCOUNT)?.set_password(&value).map_err(|error| {
            format!("Could not update the native credential-store secret index: {error}")
        })
    }

    pub(super) fn get(key: &str) -> Result<Option<String>, String> {
        match entry(&secret_account(key))?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(KeyringError::NoEntry) => Ok(None),
            Err(error) => Err(format!(
                "Could not read an extension secret from the native credential store: {error}"
            )),
        }
    }

    pub(super) fn set(key: &str, value: &str) -> Result<(), String> {
        let mut keys = read_index()?;
        let is_new = !keys.iter().any(|existing| existing == key);
        let secret = entry(&secret_account(key))?;
        secret.set_password(value).map_err(|error| {
            format!("Could not save an extension secret in the native credential store: {error}")
        })?;

        if is_new {
            keys.push(key.to_string());
            if let Err(error) = write_index(&keys) {
                // Avoid leaving a newly-created, unenumerable secret if the index update fails.
                let _ = secret.delete_credential();
                return Err(error);
            }
        }
        Ok(())
    }

    pub(super) fn delete(key: &str) -> Result<(), String> {
        let secret = entry(&secret_account(key))?;
        match secret.delete_credential() {
            Ok(()) | Err(KeyringError::NoEntry) => {}
            Err(error) => {
                return Err(format!(
                    "Could not delete an extension secret from the native credential store: {error}"
                ));
            }
        }

        let mut keys = read_index()?;
        let original_len = keys.len();
        keys.retain(|existing| existing != key);
        if keys.len() != original_len {
            write_index(&keys)?;
        }
        Ok(())
    }

    pub(super) fn keys() -> Result<Vec<String>, String> {
        read_index()
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
mod platform {
    fn unsupported() -> String {
        "Native credential storage is not implemented for this operating system.".to_string()
    }

    pub(super) fn get(_key: &str) -> Result<Option<String>, String> {
        Err(unsupported())
    }

    pub(super) fn set(_key: &str, _value: &str) -> Result<(), String> {
        Err(unsupported())
    }

    pub(super) fn delete(_key: &str) -> Result<(), String> {
        Err(unsupported())
    }

    pub(super) fn keys() -> Result<Vec<String>, String> {
        Err(unsupported())
    }
}

#[cfg(test)]
mod tests {
    use super::validate_secret_key;

    #[test]
    fn secret_storage_rejects_empty_and_oversized_keys() {
        assert!(validate_secret_key("").is_err());
        assert!(validate_secret_key(&"x".repeat(513)).is_err());
    }

    #[test]
    fn secret_storage_accepts_normal_extension_keys() {
        assert!(validate_secret_key(
            r#"{"extensionId":"vscode.github-authentication","key":"github.auth"}"#
        )
        .is_ok());
    }
}
