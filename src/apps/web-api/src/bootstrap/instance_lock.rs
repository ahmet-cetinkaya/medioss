//! Exclusive process lock protecting the data directory from concurrent instances.

use std::{
    fs::{File, OpenOptions},
    path::{Path, PathBuf},
};

const LOCK_FILE_NAME: &str = ".medioss.lock";

pub struct InstanceLock {
    _file: File,
}

#[derive(Debug, thiserror::Error)]
pub enum LockError {
    #[error("could not open lock file at `{path}`: {source}")]
    OpenFailed {
        path: PathBuf,
        source: std::io::Error,
    },

    #[error("another medioss instance is already running (data directory `{path}` is locked)")]
    AlreadyLocked { path: PathBuf },
}

pub fn try_acquire(data_dir: &Path) -> Result<InstanceLock, LockError> {
    let path = data_dir.join(LOCK_FILE_NAME);
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
        .map_err(|source| LockError::OpenFailed {
            path: path.clone(),
            source,
        })?;

    #[cfg(unix)]
    {
        use std::os::unix::io::AsRawFd;
        let res = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
        if res != 0 {
            return Err(LockError::AlreadyLocked { path });
        }
    }

    Ok(InstanceLock { _file: file })
}

#[cfg(test)]
#[path = "instance_lock.tests.rs"]
mod tests;
