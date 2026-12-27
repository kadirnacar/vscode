use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
#[cfg(unix)]
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::process::Child;
#[cfg(unix)]
use std::process::Command;

#[cfg(unix)]
use super::lifecycle::wait_for_process_group_exit;
#[cfg(windows)]
use super::windows_job::WindowsRuntimeJob;
use super::PROCESS_KILL_GRACE;
#[cfg(unix)]
use super::PROCESS_TERM_GRACE;
use crate::server::file_lock::try_lock_exclusive;
#[cfg(unix)]
use crate::server::file_lock::unlock_exclusive;
use crate::server::profile::set_file_permissions_private;

pub(crate) struct RuntimeLock {
    // Drop the Job Object handle before releasing runtime.lock. On Windows this
    // keeps new owners from acquiring the lock until KILL_ON_JOB_CLOSE has
    // finished terminating the previous shared REH process tree.
    #[cfg(windows)]
    job: WindowsRuntimeJob,
    file: File,
}

#[cfg(windows)]
pub(crate) struct RuntimeAttachment {
    _job: WindowsRuntimeJob,
}

#[cfg(not(windows))]
pub(crate) struct RuntimeAttachment;

impl RuntimeAttachment {
    pub(crate) fn open(runtime_lock_path: &Path) -> io::Result<Self> {
        #[cfg(windows)]
        {
            return Ok(Self {
                _job: WindowsRuntimeJob::open(runtime_lock_path)?,
            });
        }
        #[cfg(not(windows))]
        {
            let _ = runtime_lock_path;
            Ok(Self)
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct RuntimeRecord {
    pub(super) state: String,
    pub(super) pid: i32,
    pub(super) pgid: i32,
    pub(super) session_id: String,
    pub(super) server_executable: PathBuf,
}

impl RuntimeLock {
    pub(crate) fn acquire(path: &Path) -> io::Result<Self> {
        Self::acquire_inner(path, true)
    }

    /// Acquire the shared server lock without killing a still-running REH
    /// session. The caller first checks whether the existing origin is healthy.
    pub(crate) fn acquire_without_recovery(path: &Path) -> io::Result<Self> {
        Self::acquire_inner(path, false)
    }

    /// On Windows, assign a suspended REH process to the shared Job Object
    /// before it is resumed. Unix targets already isolate the child in a process group.
    pub(crate) fn adopt_spawned_child(&self, child: &Child) -> io::Result<()> {
        #[cfg(windows)]
        {
            self.job.assign_and_resume(child)
        }
        #[cfg(not(windows))]
        {
            let _ = child;
            Ok(())
        }
    }

    fn acquire_inner(path: &Path, recover: bool) -> io::Result<Self> {
        #[cfg(unix)]
        {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(path)?;
            set_file_permissions_private(path)?;

            // Rust opens Unix files with close-on-exec, so server descendants do
            // not inherit the lock descriptor and accidentally keep the lock
            // alive after the Tauri process exits.
            let fd = file.as_raw_fd();
            let flags = unsafe { libc::fcntl(fd, libc::F_GETFD) };
            if flags == -1 {
                return Err(io::Error::last_os_error());
            }
            if unsafe { libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC) } == -1 {
                return Err(io::Error::last_os_error());
            }

            try_lock_exclusive(&file, "another application instance holds the runtime lock")?;

            let mut lock = Self { file };
            if recover {
                lock.recover_previous_session()?;
            } else {
                // Validate any prior record before allowing a new owner to
                // inspect or adopt its shared server endpoint.
                let _ = lock.read_record()?;
            }
            Ok(lock)
        }

        #[cfg(windows)]
        {
            let file = OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(path)?;
            set_file_permissions_private(path)?;
            try_lock_exclusive(&file, "another application instance holds the runtime lock")?;

            let job = WindowsRuntimeJob::create_or_open(path)?;
            let mut lock = Self { file, job };
            if recover {
                lock.recover_previous_session()?;
            } else if let Err(error) = lock.read_record() {
                let _ = lock.job.set_kill_on_close(false);
                return Err(error);
            }
            Ok(lock)
        }

        #[cfg(not(any(unix, windows)))]
        {
            let _ = path;
            Err(io::Error::new(
                io::ErrorKind::Unsupported,
                "crash-safe runtime locking is not implemented for this target",
            ))
        }
    }

    pub(crate) fn has_active_session(&mut self) -> io::Result<bool> {
        Ok(self
            .read_record()?
            .is_some_and(|record| record.state == "starting" || record.state == "running"))
    }

    pub(crate) fn mark_starting(
        &mut self,
        session_id: &str,
        server_executable: &Path,
    ) -> io::Result<()> {
        if session_id.is_empty() || session_id.contains('\n') || session_id.contains('\r') {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid server startup session identifier",
            ));
        }
        let executable = server_executable.canonicalize()?;
        let record = format!(
            "state=starting\npid=0\npgid=0\nsession={session_id}\nserver_executable={}\n",
            executable.display()
        );
        self.write_record(&record)
    }

    pub(crate) fn mark_running(
        &mut self,
        pid: u32,
        session_id: &str,
        server_executable: &Path,
    ) -> io::Result<()> {
        let pid = i32::try_from(pid)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "server PID exceeds i32"))?;
        if pid <= 1
            || session_id.is_empty()
            || session_id.contains('\n')
            || session_id.contains('\r')
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid server runtime ownership metadata",
            ));
        }
        let executable = server_executable.canonicalize()?;
        let record = format!(
            "state=running\npid={pid}\npgid={pid}\nsession={session_id}\nserver_executable={}\n",
            executable.display()
        );
        self.write_record(&record)
    }

    pub(crate) fn mark_stopped(&mut self) -> io::Result<()> {
        self.write_record("state=stopped\npid=0\npgid=0\nsession=\nserver_executable=\n")
    }

    fn write_record(&mut self, contents: &str) -> io::Result<()> {
        self.file.set_len(0)?;
        self.file.seek(SeekFrom::Start(0))?;
        self.file.write_all(contents.as_bytes())?;
        self.file.sync_all()
    }

    fn read_record(&mut self) -> io::Result<Option<RuntimeRecord>> {
        self.file.seek(SeekFrom::Start(0))?;
        let mut contents = String::new();
        self.file.read_to_string(&mut contents)?;
        if contents.trim().is_empty() {
            return Ok(None);
        }
        parse_runtime_record(&contents)
            .map(Some)
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::InvalidData,
                "runtime.lock contains malformed ownership metadata; refusing to start a second server",
            ))
    }

    pub(crate) fn recover_previous_session(&mut self) -> io::Result<()> {
        let result = self.recover_previous_session_inner();
        #[cfg(windows)]
        if result.is_err() {
            // A named job may have been left behind with KILL_ON_JOB_CLOSE
            // enabled by a previous owner. If ownership cannot be verified,
            // disarm that flag before dropping our handle so unrelated or
            // unverifiable processes are not terminated as a side effect.
            if let Err(error) = self.job.set_kill_on_close(false) {
                eprintln!("Could not disarm Windows Job Object kill-on-close after failed recovery: {error}");
            }
        }
        result
    }

    fn recover_previous_session_inner(&mut self) -> io::Result<()> {
        let Some(record) = self.read_record()? else {
            #[cfg(windows)]
            if self.job.active_process_count()? > 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "Windows Job Object contains processes but runtime.lock has no ownership record; preserving the job without terminating unverifiable members",
                ));
            }
            eprintln!("Runtime lock has no valid previous session record; no process group will be touched.");
            return Ok(());
        };
        if record.state == "stopped" {
            #[cfg(windows)]
            if self.job.active_process_count()? > 0 {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "runtime metadata says stopped but its Windows Job Object still contains processes; preserving the job without terminating unverifiable members",
                ));
            }
            return Ok(());
        }

        #[cfg(unix)]
        {
            let process_group = if record.state == "running" {
                record.pgid
            } else {
                // A crash can occur after spawn but before the parent writes the
                // PID/PGID record. The per-launch logsPath UUID and exact server
                // executable let us recover that short startup window safely.
                find_process_group_for_record(&record)?.unwrap_or(0)
            };

            if process_group == 0 || !process_group_exists(process_group) {
                eprintln!(
                    "Previous runtime session {} has no remaining process group; stale metadata will be replaced.",
                    record.session_id
                );
                return Ok(());
            }

            if !process_group_matches_record(&record, process_group)? {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    format!(
                        "runtime lock references process group {process_group}, but its processes cannot be verified as this VS Code server session; refusing to start another server against the same user data. Inspect runtime.lock and running processes manually.",
                    ),
                ));
            }

            eprintln!(
                "Recovering orphaned Code - OSS server session {} (PID/PGID {}).",
                record.session_id, process_group
            );
            terminate_process_group(process_group)?;
        }

        #[cfg(windows)]
        {
            let active = self.job.active_process_count()?;
            if active == 0 {
                eprintln!(
                    "Previous Windows REH job for session {} has no live processes; stale metadata will be replaced.",
                    record.session_id
                );
                return Ok(());
            }
            if !self.job.matches_server_record(&record)? {
                return Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "runtime lock references a Windows Job Object without a verifiable REH launcher/Node process; refusing to terminate it or start a second server",
                ));
            }
            eprintln!(
                "Recovering orphaned Code - OSS Windows REH session {} (PID {}).",
                record.session_id, record.pid
            );
            self.job.terminate_and_wait(PROCESS_KILL_GRACE)?;
        }

        #[cfg(not(any(unix, windows)))]
        {
            let _ = record;
        }
        Ok(())
    }
}

#[cfg(unix)]
impl Drop for RuntimeLock {
    fn drop(&mut self) {
        // Explicitly unlock before closing. The lock helper maps to the native
        // exclusive file-lock primitive for the current Unix target.
        if let Err(error) = unlock_exclusive(&self.file) {
            eprintln!("Could not explicitly release runtime lock: {error}");
        }
    }
}

#[cfg(unix)]
pub(crate) fn verify_active_runtime_lock(path: &Path) -> io::Result<bool> {
    let contents = std::fs::read_to_string(path)?;
    if contents.trim().is_empty() {
        return Ok(false);
    }
    let record = parse_runtime_record(&contents).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "runtime.lock contains malformed ownership metadata; refusing to attach to its Workbench origin",
        )
    })?;

    if record.state != "running" {
        return Ok(false);
    }
    process_group_has_workbench_server(&record, record.pgid)
}

#[cfg(windows)]
pub(crate) fn verify_active_runtime_lock(path: &Path) -> io::Result<bool> {
    let contents = std::fs::read_to_string(path)?;
    if contents.trim().is_empty() {
        return Ok(false);
    }
    let record = parse_runtime_record(&contents).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "runtime.lock contains malformed ownership metadata; refusing to attach to its Workbench origin",
        )
    })?;
    if record.state != "running" {
        return Ok(false);
    }
    let job = WindowsRuntimeJob::open(path)?;
    job.matches_server_record(&record)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn verify_active_runtime_lock(_path: &Path) -> io::Result<bool> {
    Ok(false)
}

pub(super) fn parse_runtime_record(contents: &str) -> Option<RuntimeRecord> {
    let values: std::collections::HashMap<&str, &str> = contents
        .lines()
        .filter_map(|line| line.split_once('='))
        .collect();
    let state = values.get("state")?.to_string();
    let pid = values.get("pid")?.parse::<i32>().ok()?;
    let pgid = values.get("pgid")?.parse::<i32>().ok()?;
    let session_id = values.get("session")?.to_string();
    let server_executable = PathBuf::from(*values.get("server_executable")?);
    match state.as_str() {
        "running" => {
            if pid <= 1
                || pgid <= 1
                || pid != pgid
                || session_id.is_empty()
                || !server_executable.is_absolute()
            {
                return None;
            }
        }
        "starting" => {
            if pid != 0 || pgid != 0 || session_id.is_empty() || !server_executable.is_absolute() {
                return None;
            }
        }
        "stopped" => {
            if pid != 0
                || pgid != 0
                || !session_id.is_empty()
                || !server_executable.as_os_str().is_empty()
            {
                return None;
            }
        }
        _ => return None,
    }
    Some(RuntimeRecord {
        state,
        pid,
        pgid,
        session_id,
        server_executable,
    })
}

#[cfg(unix)]
fn process_group_exists(process_group: i32) -> bool {
    if process_group <= 1 {
        return false;
    }
    let result = unsafe { libc::kill(-process_group, 0) };
    if result == 0 {
        return true;
    }
    io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

#[cfg(unix)]
pub(super) fn process_entry_matches_record(
    record: &RuntimeRecord,
    process_pid: i32,
    process_group: i32,
    expected_process_group: i32,
    command_line: &str,
) -> bool {
    if process_group <= 1 || process_group != expected_process_group {
        return false;
    }
    if record.state == "running" && record.pgid != expected_process_group {
        return false;
    }

    let Some(server_root) = record.server_executable.parent().and_then(Path::parent) else {
        return false;
    };
    let server_main = server_root.join("out").join("server-main.js");
    let agent_host = server_root.join("out").join("bootstrap-fork");
    let executable_text = record.server_executable.to_string_lossy();
    let server_main_text = server_main.to_string_lossy();
    let agent_host_text = agent_host.to_string_lossy();

    let has_session = command_line.contains(record.session_id.as_str());
    if !has_session {
        return false;
    }

    let is_server_launcher = command_line.contains(executable_text.as_ref());
    let is_server_main = command_line.contains(server_main_text.as_ref());
    let is_agent_host = command_line.contains(agent_host_text.as_ref())
        && command_line.contains("--type=agentHost");

    // For a running record, the leader identity is checked against the exact
    // PID and PGID written immediately after spawn. If the launcher has already
    // exited but descendants remain, their exact server-main/Agent Host path and
    // per-launch session UUID are sufficient to identify the orphaned group.
    if record.state == "running" && process_pid == record.pid {
        return process_group == record.pgid && is_server_launcher;
    }

    // During the spawn-to-PID-record crash window, PID/PGID are still zero.
    // For a running record, only known Node descendants are accepted here; a
    // launcher row with a different PID must not impersonate the recorded leader.
    if record.state == "starting" {
        is_server_launcher || is_server_main || is_agent_host
    } else {
        is_server_main || is_agent_host
    }
}

#[cfg(unix)]
fn process_group_has_workbench_server(
    record: &RuntimeRecord,
    process_group: i32,
) -> io::Result<bool> {
    if process_group <= 1 {
        return Ok(false);
    }
    let Some(server_root) = record.server_executable.parent().and_then(Path::parent) else {
        return Ok(false);
    };
    let server_main = server_root.join("out").join("server-main.js");
    let server_main_text = server_main.to_string_lossy();
    let executable_text = record.server_executable.to_string_lossy();

    let output = Command::new("ps")
        .args(["-ww", "-axo", "pid=,pgid=,command="])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            "could not inspect process table while verifying the shared Workbench server",
        ));
    }

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let Some(_pid_text) = fields.next() else {
            continue;
        };
        let Some(pgid_text) = fields.next() else {
            continue;
        };
        let Ok(pgid) = pgid_text.parse::<i32>() else {
            continue;
        };
        if pgid != process_group {
            continue;
        }
        let command_line = fields.collect::<Vec<_>>().join(" ");
        if command_line.contains(record.session_id.as_str())
            && (command_line.contains(server_main_text.as_ref())
                || command_line.contains(executable_text.as_ref()))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(unix)]
fn process_group_matches_record(record: &RuntimeRecord, process_group: i32) -> io::Result<bool> {
    let output = Command::new("ps")
        .args(["-ww", "-axo", "pid=,pgid=,command="])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            "could not inspect process table for stale server recovery",
        ));
    }

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let Some(pid_text) = fields.next() else {
            continue;
        };
        let Some(pgid_text) = fields.next() else {
            continue;
        };
        let (Ok(pid), Ok(pgid)) = (pid_text.parse::<i32>(), pgid_text.parse::<i32>()) else {
            continue;
        };
        let command_line = fields.collect::<Vec<_>>().join(" ");
        if process_entry_matches_record(record, pid, pgid, process_group, &command_line) {
            return Ok(true);
        }
    }
    Ok(false)
}

#[cfg(unix)]
fn find_process_group_for_record(record: &RuntimeRecord) -> io::Result<Option<i32>> {
    let output = Command::new("ps")
        .args(["-ww", "-axo", "pid=,pgid=,command="])
        .output()?;
    if !output.status.success() {
        return Err(io::Error::other(
            "could not inspect process table for startup recovery",
        ));
    }

    for line in String::from_utf8_lossy(&output.stdout).lines() {
        let mut fields = line.split_whitespace();
        let Some(pid_text) = fields.next() else {
            continue;
        };
        let Some(pgid_text) = fields.next() else {
            continue;
        };
        let (Ok(pid), Ok(pgid)) = (pid_text.parse::<i32>(), pgid_text.parse::<i32>()) else {
            continue;
        };
        if pgid <= 1 {
            continue;
        }
        let command_line = fields.collect::<Vec<_>>().join(" ");
        if process_entry_matches_record(record, pid, pgid, pgid, &command_line) {
            return Ok(Some(pgid));
        }
    }
    Ok(None)
}

#[cfg(unix)]
fn terminate_process_group(process_group: i32) -> io::Result<()> {
    terminate_process_group_inner(process_group, None)
}

#[cfg(unix)]
pub(super) fn terminate_owned_process_group(
    process_group: i32,
    child: &mut Child,
) -> io::Result<()> {
    terminate_process_group_inner(process_group, Some(child))
}

#[cfg(unix)]
fn terminate_process_group_inner(
    process_group: i32,
    mut launcher_to_reap: Option<&mut Child>,
) -> io::Result<()> {
    if process_group <= 1 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "refusing to signal an unsafe process-group ID",
        ));
    }

    unsafe {
        if libc::kill(-process_group, libc::SIGTERM) == -1 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
            return Ok(());
        }
    }

    if wait_for_process_group_exit(
        process_group,
        PROCESS_TERM_GRACE,
        launcher_to_reap.as_deref_mut(),
    ) {
        return Ok(());
    }

    eprintln!("Process group {process_group} did not exit after SIGTERM; escalating to SIGKILL.");
    unsafe {
        if libc::kill(-process_group, libc::SIGKILL) == -1 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() != Some(libc::ESRCH) {
                return Err(error);
            }
        }
    }
    if wait_for_process_group_exit(process_group, PROCESS_KILL_GRACE, launcher_to_reap) {
        Ok(())
    } else {
        Err(io::Error::new(
            io::ErrorKind::TimedOut,
            format!("process group {process_group} remained after SIGKILL"),
        ))
    }
}
