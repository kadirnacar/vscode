use std::time::Duration;

#[cfg(test)]
use std::{io, process::Child};

mod lifecycle;
mod ownership;
mod process;
mod readiness;
#[cfg(windows)]
mod windows_job;

pub(crate) use lifecycle::{shutdown_managed_server, stop_managed_server, stop_server};
pub(crate) use ownership::{verify_active_runtime_lock, RuntimeAttachment, RuntimeLock};
pub(crate) use process::ServerProcess;
pub(crate) use readiness::wait_for_tcp_listener;

#[cfg(test)]
#[derive(Debug, Clone)]
pub(crate) struct RuntimeRecord {
    pub(crate) state: String,
    pub(crate) pid: i32,
    pub(crate) pgid: i32,
    pub(crate) session_id: String,
    pub(crate) server_executable: std::path::PathBuf,
}

#[cfg(test)]
pub(crate) fn parse_runtime_record(contents: &str) -> Option<RuntimeRecord> {
    ownership::parse_runtime_record(contents).map(|record| RuntimeRecord {
        state: record.state,
        pid: record.pid,
        pgid: record.pgid,
        session_id: record.session_id,
        server_executable: record.server_executable,
    })
}

#[cfg(all(test, unix))]
pub(crate) fn process_entry_matches_record(
    record: &RuntimeRecord,
    process_pid: i32,
    process_group: i32,
    expected_process_group: i32,
    command_line: &str,
) -> bool {
    let runtime_record = ownership::RuntimeRecord {
        state: record.state.clone(),
        pid: record.pid,
        pgid: record.pgid,
        session_id: record.session_id.clone(),
        server_executable: record.server_executable.clone(),
    };
    ownership::process_entry_matches_record(
        &runtime_record,
        process_pid,
        process_group,
        expected_process_group,
        command_line,
    )
}

#[cfg(test)]
pub(crate) fn stop_child_preserving_handle<F>(
    child_guard: &mut Option<Child>,
    terminate_group: F,
) -> bool
where
    F: FnOnce(&mut Child) -> io::Result<()>,
{
    lifecycle::stop_child_preserving_handle(child_guard, terminate_group)
}

#[cfg(test)]
pub(crate) fn parse_listening_port(line: &str) -> Option<u16> {
    readiness::parse_listening_port(line)
}

#[cfg(test)]
pub(crate) fn parse_port_token(suffix: &str) -> Option<u16> {
    readiness::parse_port_token(suffix)
}

pub(crate) const STARTUP_TIMEOUT: Duration = Duration::from_secs(60);
const PROCESS_TERM_GRACE: Duration = Duration::from_secs(3);
const PROCESS_KILL_GRACE: Duration = Duration::from_secs(2);
pub(crate) const RUNTIME_LOCK_FILE: &str = "runtime.lock";
