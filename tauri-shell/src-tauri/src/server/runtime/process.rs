use std::io;
use std::path::PathBuf;
use std::process::Child;
use std::sync::Mutex;
use url::Url;

use super::lifecycle::stop_server;
use super::ownership::{RuntimeAttachment, RuntimeLock};

pub(crate) struct ServerProcess {
    child: Mutex<Option<Child>>,
    workbench_url: Mutex<Option<Url>>,
    runtime_lock: Mutex<Option<RuntimeLock>>,
    runtime_attachment: Mutex<Option<RuntimeAttachment>>,
    pending_open_requests: Mutex<Vec<Vec<PathBuf>>>,
}
impl ServerProcess {
    pub(crate) fn new(child: Child, runtime_lock: RuntimeLock) -> Self {
        Self {
            child: Mutex::new(Some(child)),
            workbench_url: Mutex::new(None),
            runtime_lock: Mutex::new(Some(runtime_lock)),
            runtime_attachment: Mutex::new(None),
            pending_open_requests: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn attached(
        url: Url,
        runtime_lock: Option<RuntimeLock>,
        runtime_attachment: RuntimeAttachment,
    ) -> Self {
        Self {
            child: Mutex::new(None),
            workbench_url: Mutex::new(Some(url)),
            runtime_lock: Mutex::new(runtime_lock),
            runtime_attachment: Mutex::new(Some(runtime_attachment)),
            pending_open_requests: Mutex::new(Vec::new()),
        }
    }

    pub(crate) fn owns_shared_runtime(&self) -> bool {
        self.runtime_lock
            .lock()
            .map(|lock| lock.is_some())
            .unwrap_or(false)
    }

    /// Relinquishes REH ownership without terminating it so other Tauri windows
    /// can continue using the shared Workbench origin after this app process exits.
    pub(crate) fn detach(&self) {
        if let Ok(mut child) = self.child.lock() {
            drop(child.take());
        }
        if let Ok(mut lock) = self.runtime_lock.lock() {
            drop(lock.take());
        }
        if let Ok(mut attachment) = self.runtime_attachment.lock() {
            drop(attachment.take());
        }
    }

    pub(crate) fn publish_workbench_url(&self, url: Url) -> io::Result<Vec<Vec<PathBuf>>> {
        *self
            .workbench_url
            .lock()
            .map_err(|_| io::Error::other("workbench URL state is poisoned"))? = Some(url);
        let mut pending = self
            .pending_open_requests
            .lock()
            .map_err(|_| io::Error::other("pending open request queue is poisoned"))?;
        Ok(std::mem::take(&mut *pending))
    }
    pub(crate) fn workbench_url_or_queue(&self, paths: &[PathBuf]) -> io::Result<Option<Url>> {
        let current = self
            .workbench_url
            .lock()
            .map_err(|_| io::Error::other("workbench URL state is poisoned"))?
            .clone();
        if let Some(url) = current {
            return Ok(Some(url));
        }
        self.pending_open_requests
            .lock()
            .map_err(|_| io::Error::other("pending open request queue is poisoned"))?
            .push(paths.to_vec());
        Ok(None)
    }
    pub(crate) fn current_workbench_url(&self) -> io::Result<Option<Url>> {
        self.workbench_url
            .lock()
            .map(|url| url.clone())
            .map_err(|_| io::Error::other("workbench URL state is poisoned"))
    }

    pub(crate) fn stop(&self) -> bool {
        let has_child = match self.child.lock() {
            Ok(guard) => guard.is_some(),
            Err(error) => {
                eprintln!("Could not lock server process state during shutdown: {error}");
                return false;
            }
        };
        let has_runtime_lock = match self.runtime_lock.lock() {
            Ok(guard) => guard.is_some(),
            Err(error) => {
                eprintln!("Could not lock shared runtime ownership during shutdown: {error}");
                return false;
            }
        };

        let stopped = if has_child {
            match self.child.lock() {
                Ok(mut guard) => stop_server(&mut guard),
                Err(_) => false,
            }
        } else if has_runtime_lock {
            match self.runtime_lock.lock() {
                Ok(mut guard) => guard
                    .as_mut()
                    .is_some_and(|lock| lock.recover_previous_session().is_ok()),
                Err(_) => false,
            }
        } else {
            true
        };

        if stopped {
            if let Ok(mut guard) = self.runtime_lock.lock() {
                if let Some(lock) = guard.as_mut() {
                    if let Err(error) = lock.mark_stopped() {
                        eprintln!("Could not mark runtime session stopped: {error}");
                    }
                }
                // Release the shared lock before releasing the app-wide window
                // registry guard. A New Window arriving immediately after the
                // last-window shutdown can then acquire the stopped runtime.
                drop(guard.take());
            }
        }
        stopped
    }
}
// The Tauri exit lifecycle explicitly decides whether this is the last
// window before stopping the shared REH process. Do not kill it from Drop:
// the same ServerProcess type is also used by secondary windows and may be
// destroyed while another native application is still attached.
