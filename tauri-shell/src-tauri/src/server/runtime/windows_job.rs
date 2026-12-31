#![cfg(windows)]

use std::ffi::OsString;
use std::io;
use std::mem::{size_of, zeroed};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::{AsHandle, AsRawHandle, FromRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::process::Child;
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    ERROR_INVALID_PARAMETER, ERROR_MORE_DATA, HANDLE, INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Thread32First, Thread32Next, TH32CS_SNAPTHREAD, THREADENTRY32,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JobObjectBasicAccountingInformation,
    JobObjectBasicProcessIdList, JobObjectExtendedLimitInformation, OpenJobObjectW,
    QueryInformationJobObject, SetInformationJobObject, TerminateJobObject,
    JOBOBJECT_BASIC_ACCOUNTING_INFORMATION, JOBOBJECT_BASIC_PROCESS_ID_LIST,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
};

use windows_sys::Win32::System::Threading::{
    OpenProcess, OpenThread, QueryFullProcessImageNameW, ResumeThread,
    PROCESS_QUERY_LIMITED_INFORMATION, THREAD_SUSPEND_RESUME,
};

use super::ownership::RuntimeRecord;

// windows-sys 0.61.2 exposes the Job Object APIs but not this access-right
// constant. Win32 defines JOB_OBJECT_QUERY as 0x0004 for OpenJobObjectW.
const JOB_OBJECT_QUERY: u32 = 0x0004;

/// A named Job Object shared by every Tauri process attached to one REH runtime.
///
/// Each live Tauri window process holds its own handle. The job is configured
/// with KILL_ON_JOB_CLOSE, so the REH tree survives the original owner window
/// exiting while another window still holds a handle, and is terminated when
/// the final window process closes its handle.
pub(crate) struct WindowsRuntimeJob {
    handle: OwnedHandle,
}

impl WindowsRuntimeJob {
    pub(crate) fn create_or_open(runtime_lock_path: &Path) -> io::Result<Self> {
        let name = job_name(runtime_lock_path)?;
        // A named job is opened if it already exists. The default security
        // descriptor is derived from the creating user's token; the non-
        // inheritable handle is shared only by Tauri processes of that user.
        let raw = unsafe { CreateJobObjectW(ptr::null(), name.as_ptr()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            handle: unsafe { OwnedHandle::from_raw_handle(raw) },
        })
    }

    pub(crate) fn open(runtime_lock_path: &Path) -> io::Result<Self> {
        let name = job_name(runtime_lock_path)?;
        let raw = unsafe { OpenJobObjectW(JOB_OBJECT_QUERY, 0, name.as_ptr()) };
        if raw.is_null() {
            return Err(io::Error::last_os_error());
        }
        Ok(Self {
            handle: unsafe { OwnedHandle::from_raw_handle(raw) },
        })
    }

    /// Toggles kill-on-final-handle-close while preserving any other job limits.
    ///
    /// Do not enable this when merely opening an existing job for recovery:
    /// first verify that the recorded REH session actually belongs to the job.
    pub(crate) fn set_kill_on_close(&self, enabled: bool) -> io::Result<()> {
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { zeroed() };
        let queried = unsafe {
            QueryInformationJobObject(
                self.raw(),
                JobObjectExtendedLimitInformation,
                (&mut limits as *mut JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                ptr::null_mut(),
            )
        };
        if queried == 0 {
            return Err(io::Error::last_os_error());
        }
        if enabled {
            limits.BasicLimitInformation.LimitFlags |= JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        } else {
            limits.BasicLimitInformation.LimitFlags &= !JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        }
        let result = unsafe {
            SetInformationJobObject(
                self.raw(),
                JobObjectExtendedLimitInformation,
                (&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    /// Adds a suspended child to this shared job before it can create descendants,
    /// then resumes its sole initial thread.
    pub(crate) fn assign_and_resume(&self, child: &Child) -> io::Result<()> {
        // Enable the final-handle lifetime only when a new, suspended REH
        // process is about to join this job. Recovery opens the job without
        // changing this flag until the existing process identity is verified.
        self.set_kill_on_close(true)?;
        let process = child.as_handle().as_raw_handle() as HANDLE;
        let assigned = unsafe { AssignProcessToJobObject(self.raw(), process) };
        if assigned == 0 {
            return Err(io::Error::last_os_error());
        }

        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        let snapshot = unsafe { OwnedHandle::from_raw_handle(snapshot) };
        let mut entry: THREADENTRY32 = unsafe { zeroed() };
        entry.dwSize = size_of::<THREADENTRY32>() as u32;

        if unsafe { Thread32First(snapshot.as_raw_handle() as HANDLE, &mut entry) } == 0 {
            return Err(io::Error::last_os_error());
        }

        let mut primary_thread_id = None;
        loop {
            if entry.th32OwnerProcessID == child.id() {
                if primary_thread_id.replace(entry.th32ThreadID).is_some() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "newly-created suspended REH process has more than one thread",
                    ));
                }
            }
            if unsafe { Thread32Next(snapshot.as_raw_handle() as HANDLE, &mut entry) } == 0 {
                break;
            }
        }

        let thread_id = primary_thread_id.ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::NotFound,
                "could not locate the suspended REH process's primary thread",
            )
        })?;
        let raw_thread = unsafe { OpenThread(THREAD_SUSPEND_RESUME, 0, thread_id) };
        if raw_thread.is_null() {
            return Err(io::Error::last_os_error());
        }
        let thread = unsafe { OwnedHandle::from_raw_handle(raw_thread) };
        let previous_suspend_count = unsafe { ResumeThread(thread.as_raw_handle() as HANDLE) };
        if previous_suspend_count == u32::MAX {
            return Err(io::Error::last_os_error());
        }
        if previous_suspend_count != 1 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!(
                    "REH primary thread was not suspended exactly once (suspend count {previous_suspend_count})"
                ),
            ));
        }
        Ok(())
    }

    pub(crate) fn active_process_count(&self) -> io::Result<u32> {
        let mut info: JOBOBJECT_BASIC_ACCOUNTING_INFORMATION = unsafe { zeroed() };
        let result = unsafe {
            QueryInformationJobObject(
                self.raw(),
                JobObjectBasicAccountingInformation,
                (&mut info as *mut JOBOBJECT_BASIC_ACCOUNTING_INFORMATION).cast(),
                size_of::<JOBOBJECT_BASIC_ACCOUNTING_INFORMATION>() as u32,
                ptr::null_mut(),
            )
        };
        if result == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(info.ActiveProcesses)
    }

    fn process_ids(&self) -> io::Result<Vec<u32>> {
        let mut capacity = 32usize;
        for _ in 0..8 {
            let buffer_bytes = size_of::<JOBOBJECT_BASIC_PROCESS_ID_LIST>()
                .checked_add((capacity - 1) * size_of::<usize>())
                .ok_or_else(|| io::Error::other("Windows job process-list size overflow"))?;
            let word_count = (buffer_bytes + size_of::<usize>() - 1) / size_of::<usize>();
            let mut storage = vec![0usize; word_count];
            let buffer = storage
                .as_mut_ptr()
                .cast::<JOBOBJECT_BASIC_PROCESS_ID_LIST>();
            let result = unsafe {
                QueryInformationJobObject(
                    self.raw(),
                    JobObjectBasicProcessIdList,
                    buffer.cast(),
                    (word_count * size_of::<usize>()) as u32,
                    ptr::null_mut(),
                )
            };
            if result == 0 {
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_MORE_DATA as i32) {
                    capacity = capacity.saturating_mul(2);
                    continue;
                }
                return Err(error);
            }

            let count = unsafe { (*buffer).NumberOfProcessIdsInList as usize };
            let assigned = unsafe { (*buffer).NumberOfAssignedProcesses as usize };
            if count < assigned {
                capacity = assigned.max(capacity.saturating_mul(2));
                continue;
            }
            let ids =
                unsafe { std::slice::from_raw_parts((*buffer).ProcessIdList.as_ptr(), count) };
            return Ok(ids.iter().map(|pid| *pid as u32).collect());
        }

        Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "could not obtain a complete Windows REH job process list",
        ))
    }

    /// The job name scopes membership to this app-data directory. Additionally
    /// require a live process in the job whose image is the recorded REH launcher
    /// or the Node runtime shipped beside it before trusting the endpoint.
    pub(crate) fn matches_server_record(&self, record: &RuntimeRecord) -> io::Result<bool> {
        if record.state != "running" && record.state != "starting" {
            return Ok(false);
        }
        let executable = canonical_path(&record.server_executable);
        let server_root = record
            .server_executable
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidData,
                    "runtime record does not contain a server bundle executable path",
                )
            })?;
        let node_candidates = [server_root.join("node.exe"), server_root.join("node")];
        let mut expected = vec![executable];
        expected.extend(node_candidates.iter().map(|path| canonical_path(path)));

        for pid in self.process_ids()? {
            if let Some(image) = process_image_path(pid)? {
                let actual = canonical_path(&image);
                if expected
                    .iter()
                    .any(|path| path.eq_ignore_ascii_case(&actual))
                {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    pub(crate) fn terminate_and_wait(&self, timeout: Duration) -> io::Result<()> {
        if self.active_process_count()? == 0 {
            return Ok(());
        }
        let terminated = unsafe { TerminateJobObject(self.raw(), 1) };
        if terminated == 0 {
            return Err(io::Error::last_os_error());
        }
        let started = Instant::now();
        loop {
            if self.active_process_count()? == 0 {
                return Ok(());
            }
            if started.elapsed() >= timeout {
                return Err(io::Error::new(
                    io::ErrorKind::TimedOut,
                    "Windows REH Job Object still contains processes after termination",
                ));
            }
            thread::sleep(Duration::from_millis(50));
        }
    }

    fn raw(&self) -> HANDLE {
        self.handle.as_raw_handle() as HANDLE
    }
}

fn job_name(runtime_lock_path: &Path) -> io::Result<Vec<u16>> {
    let app_data_dir = runtime_lock_path.parent().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "runtime lock path has no application data directory",
        )
    })?;
    let canonical = app_data_dir.canonicalize()?;
    let identity = canonical.to_string_lossy().to_ascii_lowercase();

    // Stable FNV-1a hashing is used only to derive a per-profile kernel object
    // name. The actual object ACL comes from the current user's default DACL.
    let mut hash = 0xcbf29ce484222325u64;
    for byte in identity.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    Ok(format!("Local\\CodeTauri-REH-{hash:016x}")
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect())
}

fn canonical_path(path: &Path) -> String {
    let path = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let value = path.to_string_lossy().replace('/', "\\");
    value
        .strip_prefix("\\\\?\\")
        .unwrap_or(&value)
        .to_ascii_lowercase()
}

fn process_image_path(pid: u32) -> io::Result<Option<PathBuf>> {
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if raw.is_null() {
        return Ok(None);
    }
    let process = unsafe { OwnedHandle::from_raw_handle(raw) };
    let mut buffer = vec![0u16; 32 * 1024];
    let mut length = buffer.len() as u32;
    let result = unsafe {
        QueryFullProcessImageNameW(
            process.as_raw_handle() as HANDLE,
            0,
            buffer.as_mut_ptr(),
            &mut length,
        )
    };
    if result == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) {
            return Ok(None);
        }
        return Err(error);
    }
    Ok(Some(PathBuf::from(OsString::from_wide(
        &buffer[..length as usize],
    ))))
}
