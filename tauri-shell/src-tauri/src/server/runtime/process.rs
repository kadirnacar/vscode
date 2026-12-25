use std::io;
use std::path::PathBuf;
use std::process::Child;
use std::sync::Mutex;
use url::Url;

use super::lifecycle::stop_server;
use super::ownership::RuntimeLock;

pub(crate) struct ServerProcess {
    child: Mutex<Option<Child>>,
    workbench_url: Mutex<Option<Url>>,
    runtime_lock: Mutex<Option<RuntimeLock>>,
    pending_open_requests: Mutex<Vec<Vec<PathBuf>>>,
}
impl ServerProcess {
    pub(crate) fn new(child: Child, runtime_lock: RuntimeLock) -> Self {
        Self {
            child: Mutex::new(Some(child)),
            workbench_url: Mutex::new(None),
            runtime_lock: Mutex::new(Some(runtime_lock)),
            pending_open_requests: Mutex::new(Vec::new()),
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

    pub(crate) fn try_wait(&self) -> io::Result<Option<std::process::ExitStatus>> {
        let mut guard = self
            .child
            .lock()
            .map_err(|_| io::Error::other("server child lock is poisoned"))?;
        match guard.as_mut() {
            Some(child) => child.try_wait(),
            None => Ok(None),
        }
    }

    pub(crate) fn stop(&self) -> bool {
        let stopped = match self.child.lock() {
            Ok(mut guard) => stop_server(&mut guard),
            Err(error) => {
                eprintln!("Could not lock server process state during shutdown: {error}");
                false
            }
        };
        if stopped {
            if let Ok(mut guard) = self.runtime_lock.lock() {
                if let Some(lock) = guard.as_mut() {
                    if let Err(error) = lock.mark_stopped() {
                        eprintln!("Could not mark runtime session stopped: {error}");
                    }
                }
            }
        }
        stopped
    }
}
impl Drop for ServerProcess {
    fn drop(&mut self) {
        let stopped = match self.child.get_mut() {
            Ok(guard) => stop_server(guard),
            Err(_) => false,
        };
        if stopped {
            if let Ok(guard) = self.runtime_lock.get_mut() {
                if let Some(lock) = guard.as_mut() {
                    let _ = lock.mark_stopped();
                }
            }
        }
        // Retain ownership metadata unless the whole process group is confirmed gone.
    }
}
