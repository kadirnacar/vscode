use std::io;
use std::process::Child;
use std::thread;
use std::time::{Duration, Instant};
use tauri::Manager;

#[cfg(unix)]
use super::ownership::terminate_owned_process_group;
use super::process::ServerProcess;

pub(crate) fn stop_managed_server(app_handle: &tauri::AppHandle) {
    if let Some(state) = app_handle.try_state::<ServerProcess>() {
        let _ = state.stop();
    }
}

pub(crate) fn stop_child_preserving_handle<F>(
    child_guard: &mut Option<Child>,
    terminate_group: F,
) -> bool
where
    F: FnOnce(&mut Child) -> io::Result<()>,
{
    let Some(child) = child_guard.as_mut() else {
        // None means a prior shutdown completed and the owned Child handle was
        // cleared only after termination and wait/reap both succeeded.
        return true;
    };

    if let Err(error) = terminate_group(child) {
        eprintln!(
            "Could not completely stop VS Code server process group (launcher PID {}): {error}",
            child.id()
        );
        // Preserve the Child handle and, critically, the running ownership record.
        // Drop or a later exit event can retry; a later launch can recover by UUID.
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
pub(crate) fn wait_for_process_group_exit(
    process_group: i32,
    timeout: Duration,
    mut launcher_to_reap: Option<&mut Child>,
) -> bool {
    let started = Instant::now();
    loop {
        // Reap the directly owned launcher while polling. Otherwise its zombie
        // entry can keep kill(-PGID, 0) reporting the group as present even when
        // every Node/VS Code descendant has already exited.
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
