use std::time::Duration;

mod lifecycle;
mod ownership;
mod process;
mod readiness;

#[cfg(test)]
pub(crate) use lifecycle::stop_child_preserving_handle;
pub(crate) use lifecycle::{shutdown_managed_server, stop_managed_server, stop_server};
#[cfg(test)]
pub(crate) use ownership::{parse_runtime_record, process_entry_matches_record, RuntimeRecord};
pub(crate) use ownership::{verify_active_runtime_lock, RuntimeLock};
pub(crate) use process::ServerProcess;
pub(crate) use readiness::wait_for_tcp_listener;
#[cfg(test)]
pub(crate) use readiness::{parse_listening_port, parse_port_token};

pub(crate) const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const PROCESS_TERM_GRACE: Duration = Duration::from_secs(3);
const PROCESS_KILL_GRACE: Duration = Duration::from_secs(2);
pub(crate) const RUNTIME_LOCK_FILE: &str = "runtime.lock";
