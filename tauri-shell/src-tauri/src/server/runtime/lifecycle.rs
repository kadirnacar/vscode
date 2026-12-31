use std::io;
use std::process::Child;
#[cfg(unix)]
use std::thread;
#[cfg(unix)]
use std::time::{Duration, Instant};
use tauri::Manager;

#[cfg(unix)]
use super::ownership::terminate_owned_process_group;
use super::ownership::RuntimeLock;
use super::process::ServerProcess;
use crate::server::{
    acquire_if_last_live_instance, current_instance_id, InstanceLease, RUNTIME_LOCK_FILE,
};

/// Stops or detaches the shared backend after a startup failure. The app
/// remains open to display the error, so its native-window lease is retained.
pub(crate) fn stop_managed_server(app_handle: &tauri::AppHandle) {
    stop_shared_server(app_handle, false);
}

/// Releases this application's window lease and stops the shared REH only when
/// this is the last live Tauri process. Startup error cleanup uses the separate
/// non-releasing entry point above.
pub(crate) fn shutdown_managed_server(app_handle: &tauri::AppHandle) {
    stop_shared_server(app_handle, true);
}

fn stop_shared_server(app_handle: &tauri::AppHandle, release_window_lease: bool) {
    if release_window_lease {
        // ExitRequested is the committed application-shutdown path. Release the
        // lease before resolving resources or scanning siblings so simultaneous
        // exits can observe the completed release promptly.
        if let Some(lease) = app_handle.try_state::<InstanceLease>() {
            if let Err(error) = lease.release() {
                eprintln!("Could not release this Tauri window lease before shutdown: {error}");
                if let Some(state) = app_handle.try_state::<ServerProcess>() {
                    state.detach();
                }
                return;
            }
        }
    }

    let app_data_dir = match app_handle.path().app_data_dir() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("Could not resolve shared Tauri app-data directory during shutdown: {error}");
            if let Some(state) = app_handle.try_state::<ServerProcess>() {
                state.detach();
            }
            return;
        }
    };
    let instance_id = match current_instance_id() {
        Ok(id) => id,
        Err(error) => {
            eprintln!("Could not resolve Tauri instance identity during shutdown: {error}");
            if let Some(state) = app_handle.try_state::<ServerProcess>() {
                state.detach();
            }
            return;
        }
    };

    let _registry_guard = match acquire_if_last_live_instance(&app_data_dir, &instance_id) {
        Ok(Some(guard)) => guard,
        Ok(None) => {
            if let Some(state) = app_handle.try_state::<ServerProcess>() {
                if state.owns_shared_runtime() {
                    state.detach();
                }
            }
            return;
        }
        Err(error) => {
            // Fail closed: an unreadable registry must never cause us to stop
            // a shared backend that another live window may still be using.
            eprintln!("Could not safely inspect Tauri window leases; preserving shared REH runtime: {error}");
            if let Some(state) = app_handle.try_state::<ServerProcess>() {
                state.detach();
            }
            return;
        }
    };

    // Keep _registry_guard alive through the complete stop/recovery decision.
    // New windows cannot register between the last-window check and REH exit.
    if let Some(state) = app_handle.try_state::<ServerProcess>() {
        if state.owns_shared_runtime() {
            if !state.stop() {
                // This app is exiting and cannot retry. Release ownership without
                // signalling an unverified survivor; a later app can recover it.
                state.detach();
            }
            return;
        }
    }

    // This app attached to a server whose original owner has already exited.
    // As the last live window, it becomes the temporary lock owner; RuntimeLock
    // validates and terminates only the recorded REH process group.
    let lock_path = app_data_dir.join(RUNTIME_LOCK_FILE);
    match RuntimeLock::acquire(&lock_path) {
        Ok(mut lock) => {
            if let Err(error) = lock.mark_stopped() {
                eprintln!("Could not mark the shared REH runtime stopped: {error}");
            }
        }
        Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
            eprintln!("Shared REH runtime remains owned by another Tauri process.");
        }
        Err(error) => {
            eprintln!("Could not safely stop the final shared REH runtime: {error}");
        }
    }
}

pub(super) fn stop_child_preserving_handle<F>(
    child_guard: &mut Option<Child>,
    terminate_group: F,
) -> bool
where
    F: FnOnce(&mut Child) -> io::Result<()>,
{
    let Some(child) = child_guard.as_mut() else {
        return true;
    };

    if let Err(error) = terminate_group(child) {
        eprintln!(
            "Could not completely stop VS Code server process group (launcher PID {}): {error}",
            child.id()
        );
        return false;
    }

    if let Err(error) = child.wait() {
        eprintln!(
            "Could not reap VS Code server launcher process {}: {error}",
            child.id()
        );
        return false;
    }

    *child_guard = None;
    true
}

pub(crate) fn stop_server(child_guard: &mut Option<Child>) -> bool {
    stop_child_preserving_handle(child_guard, |child| {
        #[cfg(unix)]
        {
            let process_group = child.id() as i32;
            terminate_owned_process_group(process_group, child)
        }
        #[cfg(not(unix))]
        {
            match child.try_wait()? {
                Some(_) => Ok(()),
                None => child.kill(),
            }
        }
    })
}

#[cfg(unix)]
pub(super) fn wait_for_process_group_exit(
    process_group: i32,
    timeout: Duration,
    mut launcher_to_reap: Option<&mut Child>,
) -> bool {
    let started = Instant::now();
    loop {
        if let Some(launcher) = launcher_to_reap.as_deref_mut() {
            let _ = launcher.try_wait();
        }
        let result = unsafe { libc::kill(-process_group, 0) };
        if result == -1 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(libc::ESRCH) {
                return true;
            }
            if error.raw_os_error() != Some(libc::EPERM) {
                return true;
            }
        }

        if started.elapsed() >= timeout {
            return false;
        }
        thread::sleep(Duration::from_millis(100));
    }
}
