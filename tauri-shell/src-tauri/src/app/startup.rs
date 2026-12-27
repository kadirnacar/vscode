use crate::commands::install_native_menu;
use crate::server::{
    current_instance_id, has_live_other_instances, instance_data_directory, load_initial_payload,
    load_or_create_connection_token, load_or_create_server_port, prepare_private_directory,
    read_persisted_server_port, recover_inactive_instance_runtimes, resolve_server_directory,
    restore_tauri_chat_features, stop_managed_server, stop_server, verify_active_runtime_lock,
    wait_for_tcp_listener, InstanceLease, RuntimeAttachment, RuntimeLock, ServerBoundaryError,
    ServerBoundaryErrorKind, ServerProcess, RUNTIME_LOCK_FILE, SERVER_EXECUTABLE, STARTUP_TIMEOUT,
};
use crate::workspace::build_open_target_url;
use std::fs::{self, File, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};
use tauri::{App, Manager, WebviewWindow};
use url::Url;

type SetupResult<T> = Result<T, Box<dyn std::error::Error>>;

enum ServerMode {
    Owner {
        runtime_lock: RuntimeLock,
        session_id: String,
        session_logs_dir: PathBuf,
        stdout_log: File,
        stderr_log: File,
    },
    Attached {
        runtime_lock: Option<RuntimeLock>,
        runtime_attachment: RuntimeAttachment,
    },
}

enum StartupPreparation {
    Ready(Box<StartupContext>),
    Handled,
}

/// Owns one native application window while connecting it to the shared REH
/// server. New Window creates another Tauri process, but every process uses the
/// same authenticated origin and durable Workbench storage.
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
    server_mode: ServerMode,
    instance_lease: InstanceLease,
    initial_payload: Option<Vec<(String, String)>>,
    initial_open_paths: Vec<PathBuf>,
}

pub(super) fn initialize(app: &mut App) -> SetupResult<()> {
    install_native_menu(app)?;

    let window = app
        .get_webview_window("main")
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "main window not found"))?;

    match StartupContext::prepare(app, window)? {
        StartupPreparation::Ready(context) => (*context).launch(app),
        StartupPreparation::Handled => Ok(()),
    }
}

impl StartupContext {
    fn prepare(app: &mut App, window: WebviewWindow) -> SetupResult<StartupPreparation> {
        let server_dir = match resolve_server_directory(app.handle()) {
            Ok(directory) => directory,
            Err(error) => {
                error.report();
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

        let server_dir = fs::canonicalize(&server_dir).map_err(|source| {
            let error = ServerBoundaryError::from_io(
                ServerBoundaryErrorKind::PackageResolution,
                "canonicalize_server_package",
                Some(&server_dir),
                source,
            );
            error.report();
            error
        })?;
        eprintln!("Using VS Code server package: {}", server_dir.display());
        let executable = server_dir.join("bin").join(SERVER_EXECUTABLE);
        if !executable.is_file() {
            let error = ServerBoundaryError::from_io(
                ServerBoundaryErrorKind::PackageValidation,
                "verify_server_executable",
                Some(&executable),
                io::Error::new(
                    io::ErrorKind::NotFound,
                    "VS Code server executable is missing",
                ),
            );
            error.report();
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

        let executable = fs::canonicalize(&executable).map_err(|source| {
            let error = ServerBoundaryError::from_io(
                ServerBoundaryErrorKind::PackageValidation,
                "canonicalize_server_executable",
                Some(&executable),
                source,
            );
            error.report();
            error
        })?;
        let app_data_dir = app
            .path()
            .app_data_dir()
            .map_err(|error| io::Error::other(error.to_string()))?;
        prepare_private_directory(&app_data_dir)?;

        let instance_id = current_instance_id()?;
        let instance_data_dir = instance_data_directory(&app_data_dir, &instance_id);
        prepare_private_directory(&instance_data_dir)?;
        let instance_lease = match InstanceLease::acquire(&app_data_dir, &instance_id) {
            Ok(lease) => lease,
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                eprintln!("Tauri application instance '{instance_id}' is already running.");
                let _ = window.eval(
                    "document.getElementById('status').textContent = 'Bu uygulama örneği zaten çalışıyor.';",
                );
                app.handle().exit(0);
                return Ok(StartupPreparation::Handled);
            }
            Err(error) => return Err(error.into()),
        };
        eprintln!("Registered Tauri application window instance: {instance_id}");

        // Clean up legacy per-instance REH orphans from pre-v0.0.76 runs.
        // Active legacy owners retain their locks and are never terminated.
        if recover_inactive_instance_runtimes(&app_data_dir, &instance_data_dir)? {
            return Err(io::Error::new(
                io::ErrorKind::WouldBlock,
                "a legacy Tauri window still owns a private REH runtime; quit all older Code - OSS (Tauri) windows before launching the shared-origin version",
            ).into());
        }

        // All Tauri application processes intentionally share one REH server,
        // one loopback port, one connection token and one Workbench origin.
        let server_data_dir = app_data_dir.join("server-data");
        let user_data_dir = app_data_dir.join("user-data");
        let extensions_dir = app_data_dir.join("extensions");
        let logs_dir = app_data_dir.join("logs");
        for directory in [&server_data_dir, &user_data_dir, &extensions_dir, &logs_dir] {
            prepare_private_directory(directory)?;
        }
        restore_tauri_chat_features(&user_data_dir)?;
        eprintln!(
            "Restored built-in Chat/Agents access in the Tauri profile (one-time migration)."
        );

        let initial_payload = load_initial_payload()?;
        let initial_open_paths = collect_initial_open_paths();
        let token_file = app_data_dir.join("connection-token");

        // Every Tauri process first tries to own or attach to the one shared
        // REH runtime. Active secondary windows keep their own instance leases,
        // but never create a second Workbench origin.
        let (server_mode, server_port, token) = match RuntimeLock::acquire_without_recovery(
            &app_data_dir.join(RUNTIME_LOCK_FILE),
        ) {
            Ok(mut runtime_lock) => {
                let endpoint = if runtime_lock.has_active_session()? {
                    wait_for_shared_server(&app_data_dir, STARTUP_TIMEOUT)?
                } else {
                    None
                };
                if let Some((port, token)) = endpoint {
                    eprintln!("Adopted shared VS Code Workbench origin: http://127.0.0.1:{port}/");
                    let runtime_attachment =
                        RuntimeAttachment::open(&app_data_dir.join(RUNTIME_LOCK_FILE))?;
                    (
                        ServerMode::Attached {
                            runtime_lock: Some(runtime_lock),
                            runtime_attachment,
                        },
                        port,
                        token,
                    )
                } else {
                    runtime_lock.recover_previous_session()?;
                    prepare_owned_server(&app_data_dir, &executable, runtime_lock)?
                }
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                // Only attach to a busy root runtime lock when it is owned
                // by another window using the new lease protocol. A legacy
                // pre-v0.0.76 owner could stop its server independently and
                // must be fully quit before this shared-origin model starts.
                if !has_live_other_instances(&app_data_dir, &instance_id)? {
                    return Err(io::Error::new(
                        io::ErrorKind::WouldBlock,
                        "the shared REH lock is held by a legacy Tauri process without a window lease; quit all existing Code - OSS (Tauri) windows, then relaunch",
                    ).into());
                }
                if let Some((port, token)) = wait_for_shared_server(&app_data_dir, STARTUP_TIMEOUT)?
                {
                    eprintln!(
                        "Attached to shared VS Code Workbench origin: http://127.0.0.1:{port}/"
                    );
                    let runtime_attachment =
                        RuntimeAttachment::open(&app_data_dir.join(RUNTIME_LOCK_FILE))?;
                    (
                        ServerMode::Attached {
                            runtime_lock: None,
                            runtime_attachment,
                        },
                        port,
                        token,
                    )
                } else {
                    // The former owner may have failed while starting. Recheck
                    // the lock and take over only after its process ownership
                    // record can be safely recovered.
                    let mut runtime_lock = RuntimeLock::acquire_without_recovery(
                        &app_data_dir.join(RUNTIME_LOCK_FILE),
                    )?;
                    runtime_lock.recover_previous_session()?;
                    prepare_owned_server(&app_data_dir, &executable, runtime_lock)?
                }
            }
            Err(error) => return Err(error.into()),
        };
        eprintln!("Using shared VS Code Workbench origin: http://127.0.0.1:{server_port}/");

        Ok(StartupPreparation::Ready(Box::new(Self {
            window,
            server_dir,
            executable,
            server_data_dir,
            user_data_dir,
            extensions_dir,
            server_port,
            token,
            token_file,
            server_mode,
            instance_lease,
            initial_payload,
            initial_open_paths,
        })))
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
            server_mode,
            instance_lease,
            initial_payload,
            initial_open_paths,
        } = self;

        // Keep this lease for the full lifetime of the native Tauri process.
        app.manage(instance_lease);

        match server_mode {
            ServerMode::Attached {
                runtime_lock,
                runtime_attachment,
            } => {
                let url = build_workbench_url(
                    server_port,
                    &token,
                    initial_payload.as_deref(),
                    &initial_open_paths,
                )?;
                let state = ServerProcess::attached(url.clone(), runtime_lock, runtime_attachment);
                let pending = state.publish_workbench_url(url.clone())?;
                app.manage(state);
                navigate_to_workbench(window, url, pending);
                Ok(())
            }
            ServerMode::Owner {
                mut runtime_lock,
                session_id,
                session_logs_dir,
                stdout_log,
                stderr_log,
            } => {
                #[cfg(windows)]
                let mut command = {
                    // The packaged Windows launcher is a .cmd wrapper around
                    // node.exe. Invoke its exact Node entry point directly so
                    // paths/arguments never pass through cmd.exe quoting rules.
                    let mut command = Command::new(server_dir.join("node.exe"));
                    command.arg(server_dir.join("out").join("server-main.js"));
                    command
                };
                #[cfg(not(windows))]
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
                    // The REH process may outlive the Tauri process that first
                    // started it. Keep its output attached to durable files, not
                    // pipes whose readers disappear when that owner window exits.
                    .stdout(Stdio::from(stdout_log))
                    .stderr(Stdio::from(stderr_log));

                #[cfg(unix)]
                unsafe {
                    command.pre_exec(|| {
                        if libc::setpgid(0, 0) == -1 {
                            return Err(io::Error::last_os_error());
                        }
                        Ok(())
                    });
                }
                #[cfg(windows)]
                command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);

                let child = command.spawn().map_err(|source| {
                    let error = ServerBoundaryError::from_io(
                        ServerBoundaryErrorKind::ProcessSpawn,
                        "spawn_reh_process",
                        Some(&executable),
                        source,
                    );
                    error.report();
                    error
                })?;
                if let Err(error) = runtime_lock.adopt_spawned_child(&child) {
                    let mut unregistered_child = Some(child);
                    if stop_server(&mut unregistered_child) {
                        let _ = runtime_lock.mark_stopped();
                    }
                    let _ = runtime_lock.recover_previous_session();
                    return Err(error.into());
                }
                let child_pid = child.id();
                if let Err(error) = runtime_lock.mark_running(child_pid, &session_id, &executable) {
                    let mut unregistered_child = Some(child);
                    if stop_server(&mut unregistered_child) {
                        let _ = runtime_lock.mark_stopped();
                    }
                    return Err(error.into());
                }

                app.manage(ServerProcess::new(child, runtime_lock));

                let app_handle = app.handle().clone();
                thread::spawn(move || {
                    let startup =
                        wait_for_tcp_listener(server_port, STARTUP_TIMEOUT).map_err(|source| {
                            ServerBoundaryError::from_io(
                                ServerBoundaryErrorKind::ProcessReadiness,
                                "wait_for_reh_listener",
                                None,
                                source,
                            )
                        });

                    match startup {
                        Ok(()) => match build_workbench_url(
                            server_port,
                            &token,
                            initial_payload.as_deref(),
                            &initial_open_paths,
                        ) {
                            Ok(url) => {
                                let pending = if let Some(state) =
                                    app_handle.try_state::<ServerProcess>()
                                {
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
                                navigate_to_workbench(window, url, pending);
                            }
                            Err(error) => {
                                eprintln!("Could not build the shared Workbench URL: {error}");
                                stop_managed_server(&app_handle);
                            }
                        },
                        Err(error) => {
                            error.report();
                            let message = serde_json::to_string(error.user_message())
                                .unwrap_or_else(|_| {
                                    "\"VS Code sunucusu başlatılamadı.\"".to_string()
                                });
                            let _ = window.eval(&format!(
                                "document.getElementById('status').textContent = {message};"
                            ));
                            stop_managed_server(&app_handle);
                        }
                    }
                });

                Ok(())
            }
        }
    }
}

fn prepare_owned_server(
    app_data_dir: &Path,
    executable: &Path,
    mut runtime_lock: RuntimeLock,
) -> io::Result<(ServerMode, u16, String)> {
    let server_port = load_or_create_server_port(app_data_dir)?;
    let logs_dir = app_data_dir.join("logs");
    prepare_private_directory(&logs_dir)?;

    let session_id = uuid::Uuid::new_v4().simple().to_string();
    runtime_lock.mark_starting(&session_id, executable)?;
    let session_logs_dir = logs_dir.join("sessions").join(&session_id);
    prepare_private_directory(&session_logs_dir)?;
    fs::write(logs_dir.join("latest-session.txt"), session_id.as_bytes())?;

    // Keep the same token across REH restarts so already-open Workbench
    // windows can reconnect without a URL reload or profile reset.
    let token = load_or_create_connection_token(app_data_dir)?;

    let stdout_log = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(session_logs_dir.join("server-stdout.log"))?;
    let stderr_log = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(session_logs_dir.join("server-stderr.log"))?;

    Ok((
        ServerMode::Owner {
            runtime_lock,
            session_id,
            session_logs_dir,
            stdout_log,
            stderr_log,
        },
        server_port,
        token,
    ))
}

fn wait_for_shared_server(
    app_data_dir: &Path,
    timeout: Duration,
) -> io::Result<Option<(u16, String)>> {
    let started = Instant::now();
    loop {
        match read_persisted_server_port(app_data_dir) {
            Ok(port) => {
                let listener_ready =
                    wait_for_tcp_listener(port, Duration::from_millis(100)).is_ok();
                let ownership_verified = if listener_ready {
                    match verify_active_runtime_lock(&app_data_dir.join(RUNTIME_LOCK_FILE)) {
                        Ok(verified) => verified,
                        // The owner rewrites its small runtime record in place
                        // when moving from startup to running. Retry a transient
                        // partial read; malformed/stale records are never trusted.
                        Err(error) if error.kind() == io::ErrorKind::InvalidData => false,
                        Err(error) => return Err(error),
                    }
                } else {
                    false
                };
                if listener_ready && ownership_verified {
                    let token_file = app_data_dir.join("connection-token");
                    match fs::read_to_string(&token_file) {
                        Ok(token) if !token.trim().is_empty() => {
                            return Ok(Some((port, token.trim().to_string())));
                        }
                        Ok(_) => {}
                        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                        Err(error) => return Err(error),
                    }
                }
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }

        if started.elapsed() >= timeout {
            return Ok(None);
        }
        thread::sleep(Duration::from_millis(100));
    }
}

/// Collects paths supplied by Linux desktop launchers and Windows file
/// association commands. macOS continues to use Launch Services RunEvent::Opened.
#[cfg(not(target_os = "macos"))]
fn collect_initial_open_paths() -> Vec<PathBuf> {
    collect_existing_open_paths(std::env::args_os().skip(1))
}

#[cfg(any(not(target_os = "macos"), test))]
fn collect_existing_open_paths<I>(arguments: I) -> Vec<PathBuf>
where
    I: IntoIterator<Item = std::ffi::OsString>,
{
    let mut paths = Vec::new();
    for argument in arguments {
        // Tauri and Chromium command-line switches are not filesystem paths.
        // Stop at the first switch so its following values are not mistaken
        // for documents to open.
        if argument.to_string_lossy().starts_with('-') {
            break;
        }
        let path = PathBuf::from(argument);
        if path.is_file() || path.is_dir() {
            paths.push(path);
        }
    }
    paths
}

#[cfg(target_os = "macos")]
fn collect_initial_open_paths() -> Vec<PathBuf> {
    Vec::new()
}

fn build_workbench_url(
    port: u16,
    token: &str,
    initial_payload: Option<&[(String, String)]>,
    initial_open_paths: &[PathBuf],
) -> io::Result<Url> {
    let target = format!("http://127.0.0.1:{port}/?tkn={token}");
    let mut url =
        Url::parse(&target).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;

    // New Tauri window/debug metadata and native OS file-open paths share the
    // Workbench's single payload query parameter. Merge entries rather than
    // appending duplicate payload parameters.
    let mut payload = initial_payload.unwrap_or_default().to_vec();
    if !initial_open_paths.is_empty() {
        let open_target = build_open_target_url(&url, initial_open_paths)?;
        for (key, value) in open_target.query_pairs() {
            match key.as_ref() {
                "folder" | "workspace" => {
                    url.query_pairs_mut()
                        .append_pair(key.as_ref(), value.as_ref());
                }
                "payload" => {
                    let open_payload: Vec<(String, String)> = serde_json::from_str(value.as_ref())
                        .map_err(|error| {
                            io::Error::new(
                                io::ErrorKind::InvalidData,
                                format!("invalid native file-open payload: {error}"),
                            )
                        })?;
                    payload.extend(open_payload);
                }
                _ => {}
            }
        }
    }

    if !payload.is_empty() {
        let serialized = serde_json::to_string(&payload)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        url.query_pairs_mut().append_pair("payload", &serialized);
    }
    Ok(url)
}

fn navigate_to_workbench(window: WebviewWindow, url: Url, pending_requests: Vec<Vec<PathBuf>>) {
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

#[cfg(test)]
mod startup_path_tests {
    use super::collect_existing_open_paths;
    use std::ffi::OsString;
    use std::fs;

    #[test]
    fn collects_existing_paths_and_stops_at_command_switches() {
        let root = std::env::temp_dir().join(format!(
            "tauri-startup-open-paths-{}",
            uuid::Uuid::new_v4().simple()
        ));
        fs::create_dir_all(&root).unwrap();
        let file = root.join("sample.code-workspace");
        fs::write(&file, "{}").unwrap();

        let paths = collect_existing_open_paths([
            OsString::from(file.as_os_str()),
            OsString::from("--profile"),
            OsString::from("not-a-path-to-open"),
        ]);
        assert_eq!(paths, vec![file]);

        let _ = fs::remove_dir_all(root);
    }
}
