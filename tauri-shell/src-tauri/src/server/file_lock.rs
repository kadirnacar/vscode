use std::fs::{File, TryLockError};
use std::io;

/// Acquires an exclusive file lock without blocking.
///
/// Rust's standard-library implementation maps this to the native file-lock
/// primitive on the current platform (flock on Unix and LockFileEx on Windows).
pub(crate) fn try_lock_exclusive(file: &File, busy_message: impl Into<String>) -> io::Result<()> {
    match file.try_lock() {
        Ok(()) => Ok(()),
        Err(TryLockError::WouldBlock) => Err(io::Error::new(
            io::ErrorKind::WouldBlock,
            busy_message.into(),
        )),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

/// Acquires an exclusive file lock, waiting until the current owner releases it.
pub(crate) fn lock_exclusive(file: &File) -> io::Result<()> {
    file.lock()
}

/// Explicitly releases an exclusive file lock.
pub(crate) fn unlock_exclusive(file: &File) -> io::Result<()> {
    file.unlock()
}

#[cfg(test)]
mod tests {
    use super::{lock_exclusive, try_lock_exclusive, unlock_exclusive};
    use std::fs::{self, OpenOptions};
    use std::io;
    use std::path::PathBuf;

    fn unique_lock_path() -> PathBuf {
        std::env::temp_dir().join(format!(
            "vscode-tauri-file-lock-{}.lock",
            uuid::Uuid::new_v4().simple()
        ))
    }

    #[test]
    fn exclusive_file_lock_blocks_another_handle_until_release() -> io::Result<()> {
        let path = unique_lock_path();
        let first = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&path)?;
        let second = OpenOptions::new().read(true).write(true).open(&path)?;

        lock_exclusive(&first)?;
        let busy = try_lock_exclusive(&second, "test lock is already held");
        assert_eq!(busy.unwrap_err().kind(), io::ErrorKind::WouldBlock);

        unlock_exclusive(&first)?;
        try_lock_exclusive(&second, "test lock is already held")?;
        unlock_exclusive(&second)?;

        drop(second);
        drop(first);
        fs::remove_file(path)?;
        Ok(())
    }
}
