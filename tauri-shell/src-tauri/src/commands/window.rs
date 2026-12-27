use std::env;
use std::process::{Command, Stdio};

use crate::server::{validate_initial_payload, INITIAL_PAYLOAD_ENV, INSTANCE_ID_ENV};

/// Launches a separate Tauri application process for the Workbench New Window
/// command. Each process owns an independent window lease and attaches to the
/// app-wide shared REH runtime instead of starting a per-window server.
#[tauri::command]
pub(crate) fn open_new_window(payload: Option<Vec<(String, String)>>) -> Result<(), String> {
    #[cfg(not(target_os = "macos"))]
    {
        let _ = payload;
        return Err(
            "New Window application instances are currently supported on macOS only.".to_string(),
        );
    }

    #[cfg(target_os = "macos")]
    {
        let payload = payload.unwrap_or_default();
        validate_initial_payload(&payload).map_err(|error| error.to_string())?;

        let executable = env::current_exe()
            .map_err(|error| format!("could not resolve the current Tauri executable: {error}"))?;
        let instance_id = uuid::Uuid::new_v4().simple().to_string();
        let mut command = Command::new(executable);
        command
            .env(INSTANCE_ID_ENV, &instance_id)
            .env_remove(INITIAL_PAYLOAD_ENV)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());

        if !payload.is_empty() {
            let serialized = serde_json::to_string(&payload)
                .map_err(|error| format!("could not serialize New Window metadata: {error}"))?;
            command.env(INITIAL_PAYLOAD_ENV, serialized);
        }

        let mut child = command.spawn().map_err(|error| {
            format!("could not launch a new Code - OSS (Tauri) instance: {error}")
        })?;

        // Reap the child if it exits while this app process remains alive.
        // Dropping Child without waiting can leave a zombie until its parent
        // exits; the wait thread does not own or terminate the child process.
        std::thread::spawn(move || {
            if let Err(error) = child.wait() {
                eprintln!("Could not reap a New Window Tauri application process: {error}");
            }
        });
        Ok(())
    }
}
