use std::time::Duration;

mod lifecycle;
mod ownership;
mod process;
mod readiness;

pub(crate) use lifecycle::{stop_managed_server, stop_server};
#[cfg(test)]
pub(crate) use lifecycle::stop_child_preserving_handle;
pub(crate) use ownership::RuntimeLock;
#[cfg(test)]
pub(crate) use ownership::{parse_runtime_record, process_entry_matches_record, RuntimeRecord};
pub(crate) use process::ServerProcess;
pub(crate) use readiness::{stream_server_output, wait_for_server_port, wait_for_tcp_listener};
#[cfg(test)]
pub(crate) use readiness::{parse_listening_port, parse_port_token};

pub(crate) const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
pub(crate) const HTTP_READY_TIMEOUT: Duration = Duration::from_secs(10);
const PROCESS_TERM_GRACE: Duration = Duration::from_secs(3);
const PROCESS_KILL_GRACE: Duration = Duration::from_secs(2);
const PROCESS_POLL_INTERVAL: Duration = Duration::from_millis(250);
pub(crate) const RUNTIME_LOCK_FILE: &str = "runtime.lock";

