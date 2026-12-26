mod lifecycle;

use crate::commands::{install_native_menu, NativeMenuCommandState, SecretStorageState};
use crate::server::{
    load_or_create_server_port, prepare_private_directory, resolve_server_directory,
    restore_tauri_chat_features, set_file_permissions_private, stop_managed_server, stop_server,
    stream_server_output, wait_for_server_port, wait_for_tcp_listener, RuntimeLock, ServerProcess,
    HTTP_READY_TIMEOUT, RUNTIME_LOCK_FILE, SERVER_EXECUTABLE, STARTUP_TIMEOUT,
};
use crate::workspace::build_open_target_url;
use std::fs::{self, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use tauri::Manager;
use url::Url;

pub(crate) fn run() {
    let app = tauri::Builder::default()
        .manage(NativeMenuCommandState::default())
        .manage(SecretStorageState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            crate::commands::external_url::open_external_url,
            crate::commands::native_menu::sync_native_menubar,
            crate::commands::secret_storage::secret_storage_get,
            crate::commands::secret_storage::secret_storage_set,
            crate::commands::secret_storage::secret_storage_delete,
            crate::commands::secret_storage::secret_storage_keys
        ])
        .setup(|app| {
            install_native_menu(app)?;

            let window = app
                .get_webview_window("main")
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "main window not found"))?;

            let server_dir = match resolve_server_directory(app.handle()) {
                Ok(directory) => directory,
                Err(error) => {
                    eprintln!("VS Code server bundle is not staged: {error}");
                    #[cfg(debug_assertions)]
                    {
                        let _ = window.eval(
                            "document.getElementById('status').textContent = 'Sunucu paketi bulunamadı. Önce VS Code Web sunucusunu derleyip copy-server-bundle.sh komutunu çalıştırın.';",
                        );
                        return Ok(());
                    }
                    #[cfg(not(debug_assertions))]
                    {
                        return Err(error.into());
                    }
                }
            };

            let server_dir = fs::canonicalize(server_dir)?;
            eprintln!("Using VS Code server package: {}", server_dir.display());
            let executable = server_dir.join("bin").join(SERVER_EXECUTABLE);
            if !executable.is_file() {
                let error = io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("VS Code server executable not found: {}", executable.display()),
                );
                #[cfg(debug_assertions)]
                {
                    eprintln!("{error}");
                    let _ = window.eval(
                        "document.getElementById('status').textContent = 'Sunucu başlatıcısı bulunamadı. Önce server paketini kopyalayın.';",
                    );
                    return Ok(());
                }
                #[cfg(not(debug_assertions))]
                {
                    return Err(error.into());
                }
            }

            let executable = fs::canonicalize(executable)?;

            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|error| io::Error::other(error.to_string()))?;
            prepare_private_directory(&app_data_dir)?;

            // An OS advisory lock prevents a second Tauri instance from starting
            // another server against the same user-data/extensions directories.
            // flock is released by the kernel even after an unclean app crash.
            let runtime_lock_path = app_data_dir.join(RUNTIME_LOCK_FILE);
            let mut runtime_lock = match RuntimeLock::acquire(&runtime_lock_path) {
                Ok(lock) => lock,
                Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                    eprintln!("Another Code - OSS (Tauri) instance already owns this runtime profile.");
                    let _ = window.eval(
                        "document.getElementById('status').textContent = 'Code - OSS zaten bu kullanıcı profiliyle çalışıyor.';",
                    );
                    app.handle().exit(0);
                    return Ok(());
                }
                Err(error) => return Err(error.into()),
            };

            // Browser-side Workbench state (including theme and extension enablement)
            // is origin-scoped. Persist the first available loopback port so the
            // scheme/host/port tuple remains stable across app launches.
            let server_port = load_or_create_server_port(&app_data_dir)?;
            eprintln!("Using persistent VS Code Workbench origin: http://127.0.0.1:{server_port}/");

            let server_data_dir = app_data_dir.join("server-data");
            let user_data_dir = app_data_dir.join("user-data");
            let extensions_dir = app_data_dir.join("extensions");
            let logs_dir = app_data_dir.join("logs");
            for directory in [
                &server_data_dir,
                &user_data_dir,
                &extensions_dir,
                &logs_dir,
            ] {
                prepare_private_directory(directory)?;
            }
            restore_tauri_chat_features(&user_data_dir)?;
            eprintln!("Restored built-in Chat/Agents access in the Tauri profile (one-time migration).");

            // Each launch receives an isolated log directory. This prevents stale
            // ready markers from an earlier server run being mistaken for this run.
            let session_id = uuid::Uuid::new_v4().simple().to_string();
            runtime_lock.mark_starting(&session_id, &executable)?;
            let session_logs_dir = logs_dir.join("sessions").join(&session_id);
            prepare_private_directory(&session_logs_dir)?;
            fs::write(logs_dir.join("latest-session.txt"), session_id.as_bytes())?;

            let token = uuid::Uuid::new_v4().to_string().to_ascii_uppercase();
            let token_file = app_data_dir.join("connection-token");
            fs::write(&token_file, token.as_bytes())?;
            set_file_permissions_private(&token_file)?;

            let stdout_log = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(session_logs_dir.join("server-stdout.log"))?;
            let stderr_log = OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(session_logs_dir.join("server-stderr.log"))?;

            let mut command = Command::new(&executable);
            command
                .current_dir(&server_dir)
                .arg("--host")
                .arg("127.0.0.1")
                .arg("--port")
                .arg(server_port.to_string())
                .arg("--connection-token-file")
                .arg(&token_file)
                .arg("--server-data-dir")
                .arg(&server_data_dir)
                .arg("--user-data-dir")
                .arg(&user_data_dir)
                .arg("--extensions-dir")
                .arg(&extensions_dir)
                .arg("--logsPath")
                .arg(&session_logs_dir)
                .arg("--accept-server-license-terms")
                // Permit Tauri IPC only for this Tauri-managed REH server response.
                .env("VSCODE_TAURI_ENABLE_IPC_CSP", "1")
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());

            // The launcher and all descendants share a dedicated process group.
            // Shutdown targets this group, not only the wrapper shell process.
            #[cfg(unix)]
            unsafe
            {
                command.pre_exec(|| {
                    if libc::setpgid(0, 0) == -1 {
                        return Err(io::Error::last_os_error());
                    }
                    Ok(())
                });
            }

            let mut child = command.spawn()?;
            let child_pid = child.id();
            if let Err(error) = runtime_lock.mark_running(child_pid, &session_id, &executable) {
                let mut unregistered_child = Some(child);
                if stop_server(&mut unregistered_child) {
                    let _ = runtime_lock.mark_stopped();
                }
                return Err(error.into());
            }

            let stdout = child
                .stdout
                .take()
                .ok_or_else(|| io::Error::other("server stdout pipe unavailable"))?;
            let stderr = child
                .stderr
                .take()
                .ok_or_else(|| io::Error::other("server stderr pipe unavailable"))?;

            // Both streams can contain the ready marker depending on the launcher
            // and server version. Keep the sender alive until both readers finish.
            let (port_sender, port_receiver) = mpsc::channel::<u16>();
            let stdout_sender = port_sender.clone();
            thread::spawn(move || {
                stream_server_output("stdout", stdout, stdout_log, stdout_sender);
            });
            thread::spawn(move || {
                stream_server_output("stderr", stderr, stderr_log, port_sender);
            });

            app.manage(ServerProcess::new(child, runtime_lock));

            let app_handle = app.handle().clone();
            thread::spawn(move || {
                let startup = wait_for_server_port(&port_receiver, &app_handle, STARTUP_TIMEOUT)
                    .and_then(|port| {
                        wait_for_tcp_listener(port, HTTP_READY_TIMEOUT)?;
                        Ok(port)
                    });

                match startup {
                    Ok(port) => {
                        let target = format!("http://127.0.0.1:{port}/?tkn={token}");
                        match Url::parse(&target) {
                            Ok(url) => {
                                let pending_requests = if let Some(state) = app_handle.try_state::<ServerProcess>() {
                                    match state.publish_workbench_url(url.clone()) {
                                        Ok(pending) => pending,
                                        Err(error) => { eprintln!("Could not read pending Finder open requests: {error}"); Vec::new() }
                                    }
                                } else { Vec::new() };
                                let pending_paths: Vec<PathBuf> = pending_requests.into_iter().flatten().collect();
                                let target = if pending_paths.is_empty() {
                                    url
                                } else {
                                    match build_open_target_url(&url, &pending_paths) {
                                        Ok(target) => target,
                                        Err(error) => {
                                            eprintln!("Could not resolve pending Finder open request: {error}");
                                            url
                                        }
                                    }
                                };
                                if let Err(error) = window.navigate(target) {
                                    eprintln!("Could not navigate to VS Code workbench: {error}");
                                }
                            }
                            Err(error) => {
                                eprintln!("Could not parse VS Code server URL: {error}");
                                stop_managed_server(&app_handle);
                            }
                        }
                    }
                    Err(error) => {
                        eprintln!("VS Code server startup failed: {error}");
                        let _ = window.eval(
                            "document.getElementById('status').textContent = 'VS Code sunucusu başlatılamadı. Son oturum günlüklerini kontrol edin.';",
                        );
                        stop_managed_server(&app_handle);
                    }
                }
            });

            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to build Tauri application");

    app.run(lifecycle::handle_event);
}
