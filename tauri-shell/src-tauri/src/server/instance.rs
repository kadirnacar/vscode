use std::env;
use std::fs::{self, File, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};

use super::profile::{prepare_private_directory, set_file_permissions_private};
use super::runtime::{RuntimeLock, RUNTIME_LOCK_FILE};

const INSTANCE_REGISTRY_LOCK: &str = ".instance-registry.lock";
const INSTANCE_LEASE_FILE: &str = "window.lock";

pub(crate) struct InstanceLease {
    file: File,
}

pub(crate) struct InstanceRegistryLock {
    file: File,
}

impl InstanceRegistryLock {
    fn acquire(app_data_dir: &Path) -> io::Result<Self> {
        let path = app_data_dir.join(INSTANCE_REGISTRY_LOCK);
        let file = OpenOptions::new().create(true).read(true).write(true).open(&path)?;
        set_file_permissions_private(&path)?;
        #[cfg(unix)]
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(Self { file })
    }
}

impl Drop for InstanceRegistryLock {
    fn drop(&mut self) {
        #[cfg(unix)]
        if unsafe { libc::flock(self.file.as_raw_fd(), libc::LOCK_UN) } == -1 {
            eprintln!("Could not release the Tauri instance registry lock: {}", io::Error::last_os_error());
        }
    }
}

impl InstanceLease {
    pub(crate) fn acquire(app_data_dir: &Path, instance_id: &str) -> io::Result<Self> {
        prepare_private_directory(app_data_dir)?;
        let _registry = InstanceRegistryLock::acquire(app_data_dir)?;
        let instance_dir = instance_data_directory(app_data_dir, instance_id);
        prepare_private_directory(&instance_dir)?;
        let path = instance_dir.join(INSTANCE_LEASE_FILE);
        let file = OpenOptions::new().create(true).read(true).write(true).open(&path)?;
        set_file_permissions_private(&path)?;
        #[cfg(unix)]
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == -1 {
            let error = io::Error::last_os_error();
            let code = error.raw_os_error();
            if code == Some(libc::EWOULDBLOCK) || code == Some(libc::EAGAIN) {
                return Err(io::Error::new(
                    io::ErrorKind::WouldBlock,
                    format!("Tauri application instance '{instance_id}' is already running"),
                ));
            }
            return Err(error);
        }
        Ok(Self { file })
    }
}

impl InstanceLease {
    /// Releases this window's lease before the final-window check. This lets
    /// simultaneous application exits observe one another's completed release
    /// instead of both deciding that a sibling is still alive.
    pub(crate) fn release(&self) -> io::Result<()> {
        #[cfg(unix)]
        if unsafe { libc::flock(self.file.as_raw_fd(), libc::LOCK_UN) } == -1 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

impl Drop for InstanceLease {
    fn drop(&mut self) {
        if let Err(error) = self.release() {
            eprintln!("Could not release the Tauri instance lease: {error}");
        }
    }
}

/// Checks whether any other Tauri application process still owns a window lease.
/// A short global registry lock prevents a new window from registering between
/// this scan and the shared REH server's shutdown decision.
pub(crate) fn acquire_if_last_live_instance(
    app_data_dir: &Path,
    current_instance_id: &str,
) -> io::Result<Option<InstanceRegistryLock>> {
    let registry = InstanceRegistryLock::acquire(app_data_dir)?;
    if has_live_other_instances_locked(app_data_dir, current_instance_id)? {
        Ok(None)
    } else {
        // The caller must retain this guard until after the shared REH shutdown
        // decision is complete. New Tauri windows cannot register a lease in
        // the gap between the scan and server termination.
        Ok(Some(registry))
    }
}

pub(crate) fn has_live_other_instances(
    app_data_dir: &Path,
    current_instance_id: &str,
) -> io::Result<bool> {
    let _registry = InstanceRegistryLock::acquire(app_data_dir)?;
    has_live_other_instances_locked(app_data_dir, current_instance_id)
}

fn has_live_other_instances_locked(
    app_data_dir: &Path,
    current_instance_id: &str,
) -> io::Result<bool> {
    let mut candidates = vec![(PRIMARY_INSTANCE_ID.to_string(), app_data_dir.to_path_buf())];
    let instances_dir = app_data_dir.join("instances");
    match fs::read_dir(&instances_dir) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if entry.file_type()?.is_dir() {
                    let id = entry.file_name().to_string_lossy().into_owned();
                    candidates.push((id, entry.path()));
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }

    for (id, directory) in candidates {
        if id == current_instance_id {
            continue;
        }
        let path = directory.join(INSTANCE_LEASE_FILE);
        let file = match OpenOptions::new().read(true).write(true).open(&path) {
            Ok(file) => file,
            Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };
        #[cfg(unix)]
        if unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == -1 {
            let error = io::Error::last_os_error();
            let code = error.raw_os_error();
            if code == Some(libc::EWOULDBLOCK) || code == Some(libc::EAGAIN) {
                return Ok(true);
            }
            return Err(error);
        }
        #[cfg(unix)]
        unsafe {
            let _ = libc::flock(file.as_raw_fd(), libc::LOCK_UN);
        }
    }
    Ok(false)
}

/// Recover inactive instance runtimes without disturbing sibling app processes.
/// Each instance has its own kernel lock; a live sibling returns WouldBlock and
/// keeps its REH server untouched.
pub(crate) fn recover_inactive_instance_runtimes(
    app_data_dir: &Path,
    active_instance_dir: &Path,
) -> io::Result<bool> {
    let instances_dir = app_data_dir.join("instances");
    let mut has_live_legacy_instance = false;
    match fs::read_dir(&instances_dir) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry?;
                if !entry.file_type()?.is_dir() || entry.path() == active_instance_dir {
                    continue;
                }
                let directory = entry.path();
                let lock_path = directory.join(RUNTIME_LOCK_FILE);
                if !lock_path.is_file() {
                    continue;
                }

                match RuntimeLock::acquire(&lock_path) {
                    Ok(lock) => {
                        eprintln!(
                            "Recovered inactive legacy Tauri instance runtime: {}",
                            directory.display()
                        );
                        drop(lock);
                    }
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                        // A pre-v0.0.76 Tauri process still owns a private REH
                        // server and shares the same durable profile directories.
                        // Do not start the shared-server model beside it.
                        has_live_legacy_instance = true;
                    }
                    Err(error) => {
                        return Err(io::Error::new(
                            error.kind(),
                            format!(
                                "could not safely recover legacy Tauri instance {}: {error}",
                                directory.display()
                            ),
                        ));
                    }
                }
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
    }
    Ok(has_live_legacy_instance)
}

#[cfg(test)]
mod tests {
    use super::{has_live_other_instances, instance_data_directory, parse_initial_payload, InstanceLease};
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

    #[cfg(unix)]
    #[test]
    fn instance_leases_keep_the_shared_server_alive_until_the_last_window_exits() {
        let root = std::env::temp_dir().join(format!("tauri-window-leases-{}", uuid::Uuid::new_v4()));
        let primary = InstanceLease::acquire(&root, "primary").unwrap();
        assert!(!has_live_other_instances(&root, "primary").unwrap());

        let secondary_id = uuid::Uuid::new_v4().simple().to_string();
        let secondary = InstanceLease::acquire(&root, &secondary_id).unwrap();
        assert!(has_live_other_instances(&root, "primary").unwrap());
        assert!(has_live_other_instances(&root, &secondary_id).unwrap());

        drop(secondary);
        assert!(!has_live_other_instances(&root, "primary").unwrap());
        drop(primary);
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn initial_payload_rejects_unknown_keys_and_control_characters() {
        assert!(parse_initial_payload(r#"[["unknown","value"]]"#).is_err());
        assert!(parse_initial_payload(r#"[["profile","bad\nvalue"]]"#).is_err());
    }
}
