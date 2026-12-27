use crate::commands::install_native_menu;
use crate::server::{
    load_or_create_server_port, prepare_private_directory, resolve_server_directory,
    restore_tauri_chat_features, set_file_permissions_private, stop_managed_server, stop_server,
    stream_server_output, wait_for_server_port, wait_for_tcp_listener, RuntimeLock, ServerProcess,
    current_instance_id, instance_data_directory, load_initial_payload,
    recover_inactive_instance_runtimes, HTTP_READY_TIMEOUT, RUNTIME_LOCK_FILE,
    SERVER_EXECUTABLE, STARTUP_TIMEOUT,
};
use crate::workspace::build_open_target_url;
use std::fs::{self, File, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use tauri::{App, Manager, WebviewWindow};
use url::Url;

type SetupResult<T> = Result<T, Box<dyn std::error::Error>>;

enum StartupPreparation {
    Ready(StartupContext),
    Handled,
}

/// Owns the ordered setup of the local REH server and Workbench navigation.
/// Preparation is explicit and completes before the server process is spawned.
struct StartupContext {
    window: WebviewWindow,
    server_dir: PathBuf,
    executable: PathBuf,
    server_data_dir: PathBuf,
    user_data_dir: PathBuf,
    extensions_dir: PathBuf,
    server_port: u16,
    token: String,
    token_file: PathBuf,
    session_id: String,
    session_logs_dir: PathBuf,
    stdout_log: File,
    stderr_log: File,
    runtime_lock: RuntimeLock,
    initial_payload: Option<Vec<(String, String)>>,
}

pub(super) fn initialize(app: &mut App) -> SetupResult<()> {
    install_native_menu(app)?;

    let window = app
        .get_webview_window("main")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "main window not found"))?;

    match StartupContext::prepare(app, window)? {
        StartupPreparation::Ready(context) => context.launch(app),
        StartupPreparation::Handled => Ok(()),
    }
}

impl StartupContext {
    fn prepare(app: &mut App, window: WebviewWindow) -> SetupResult<StartupPreparation> {
        let server_dir = match resolve_server_directory(app.handle()) {
            Ok(directory) => directory,
            Err(error) => {
                eprintln!("VS Code server bundle is not staged: {error}");
                #[cfg(debug_assertions)]
                {
                    let _ = window.eval(
                        "document.getElementById('status').textContent = 'Sunucu paketi bulunamadı. Önce VS Code Web sunucusunu derleyip copy-server-bundle.sh komutunu çalıştırın.';",
                    );
                    return Ok(StartupPreparation::Handled);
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
                format!(
                    "VS Code server executable not found: {}",
                    executable.display()
                ),
            );
            #[cfg(debug_assertions)]
            {
                eprintln!("{error}");
                let _ = window.eval(
                    "document.getElementById('status').textContent = 'Sunucu başlatıcısı bulunamadı. Önce server paketini kopyalayın.';",
                );
                return Ok(StartupPreparation::Handled);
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

        // Each New Window Tauri process owns its own server runtime while all
        // windows continue to share the durable VS Code user-data and extensions.
        let instance_id = current_instance_id()?;
        let instance_data_dir = instance_data_directory(&app_data_dir, &instance_id);
        prepare_private_directory(&instance_data_dir)?;
        eprintln!("Starting Tauri application instance: {instance_id}");

        let runtime_lock_path = instance_data_dir.join(RUNTIME_LOCK_FILE);
        let mut runtime_lock = match RuntimeLock::acquire(&runtime_lock_path) {
            Ok(lock) => lock,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                eprintln!("Tauri instance '{instance_id}' already owns its runtime.");
                let _ = window.eval(
                    "document.getElementById('status').textContent = 'Bu uygulama örneği zaten çalışıyor.';",
                );
                app.handle().exit(0);
                return Ok(StartupPreparation::Handled);
            }
            Err(error) => return Err(error.into()),
        };

        // Reap only orphaned runtimes whose instance lock is no longer held.
        // Active sibling New Window processes keep their independent locks.
        recover_inactive_instance_runtimes(&app_data_dir, &instance_data_dir)?;

        // Each Tauri process owns a stable Workbench origin of its own.
        let server_port = load_or_create_server_port(&instance_data_dir)?;
        eprintln!("Using persistent VS Code Workbench origin: http://127.0.0.1:{server_port}/");

        let server_data_dir = instance_data_dir.join("server-data");
        let user_data_dir = app_data_dir.join("user-data");
        let extensions_dir = app_data_dir.join("extensions");
        let logs_dir = instance_data_dir.join("logs");
        for directory in [&server_data_dir, &user_data_dir, &extensions_dir, &logs_dir] {
            prepare_private_directory(directory)?;
        }
        restore_tauri_chat_features(&user_data_dir)?;
        eprintln!(
            "Restored built-in Chat/Agents access in the Tauri profile (one-time migration)."
        );

        let session_id = uuid::Uuid::new_v4().simple().to_string();
        runtime_lock.mark_starting(&session_id, &executable)?;
        let session_logs_dir = logs_dir.join("sessions").join(&session_id);
        prepare_private_directory(&session_logs_dir)?;
        fs::write(logs_dir.join("latest-session.txt"), session_id.as_bytes())?;

        let token = uuid::Uuid::new_v4().to_string().to_ascii_uppercase();
        let token_file = instance_data_dir.join("connection-token");
        let initial_payload = load_initial_payload()?;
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

        Ok(StartupPreparation::Ready(Self {
            window,
            server_dir,
            executable,
            server_data_dir,
            user_data_dir,
            extensions_dir,
            server_port,
            token,
            token_file,
            session_id,
            session_logs_dir,
            stdout_log,
            stderr_log,
            runtime_lock,
            initial_payload,
        }))
    }

    fn launch(self, app: &mut App) -> SetupResult<()> {
        let Self {
            window,
            server_dir,
            executable,
            server_data_dir,
            user_data_dir,
            extensions_dir,
            server_port,
            token,
            token_file,
            session_id,
            session_logs_dir,
            stdout_log,
            stderr_log,
            mut runtime_lock,
            initial_payload,
        } = self;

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
            .env("VSCODE_TAURI_ENABLE_IPC_CSP", "1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(unix)]
        unsafe {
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
                        Ok(mut url) => {
                            if let Some(payload) = initial_payload.as_ref() {
                                match serde_json::to_string(payload) {
                                    Ok(payload) => {
                                        url.query_pairs_mut().append_pair("payload", &payload);
                                    }
                                    Err(error) => {
                                        eprintln!("Could not serialize new-window Workbench payload: {error}");
                                    }
                                }
                            }
                            let pending_requests =
                                if let Some(state) = app_handle.try_state::<ServerProcess>() {
                                    match state.publish_workbench_url(url.clone()) {
                                        Ok(pending) => pending,
                                        Err(error) => {
                                            eprintln!(
                                            "Could not read pending Finder open requests: {error}"
                                        );
                                            Vec::new()
                                        }
                                    }
                                } else {
                                    Vec::new()
                                };
                            let pending_paths: Vec<PathBuf> =
                                pending_requests.into_iter().flatten().collect();
                            let target = if pending_paths.is_empty() {
                                url
                            } else {
                                match build_open_target_url(&url, &pending_paths) {
                                    Ok(target) => target,
                                    Err(error) => {
                                        eprintln!(
                                            "Could not resolve pending Finder open request: {error}"
                                        );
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
    }
}
