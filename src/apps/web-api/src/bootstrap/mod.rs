//! Startup filesystem checks.
//!
//! The data directory holds `medioss.db` and `media/`, so an unwritable or
//! uncreatable path must abort startup instead of failing on the first write.

use std::path::Path;

use data_protection::KeyRingError;

use crate::config::{self, Config};

pub mod app_state;
pub mod builtin_sounds;
pub mod database;
pub mod encryption_command;
pub mod encryption_conversion;
pub mod encryption_conversion_error;
pub mod encryption_tables;
pub mod error;
pub mod instance_lock;
pub mod key_precheck;
pub mod listener;
pub mod logging;
pub mod media_layout;
pub mod migrations;
pub mod report;
pub mod scratch_dir;

pub use error::BootstrapError;
pub use instance_lock::{try_acquire, InstanceLock, LockError};

/// Prepares the process for serving, before the async runtime starts any
/// thread: key settings leave the environment so child processes never inherit
/// them, temp files go to the scratch folder, and a wrong server key is
/// refused before anything writes to the data directory.
pub fn prepare_server(config: Config) -> Result<Config, KeyRingError> {
    config::scrub_key_settings();
    config::publish_dev_origin(&config);
    scratch_dir::point_temp_dir_at_scratch(&config.data_dir);
    key_precheck::refuse_wrong_key(&config.data_dir, config.encryption_key.server_key())?;
    Ok(config)
}

const WRITE_CHECK_FILE: &str = ".medioss-write-check";

/// Creates the data directory if missing and proves it is writable.
pub fn ensure_data_dir(dir: &Path) -> Result<(), BootstrapError> {
    std::fs::create_dir_all(dir).map_err(|source| BootstrapError::NotCreatable {
        dir: dir.display().to_string(),
        source,
    })?;

    let probe = dir.join(WRITE_CHECK_FILE);
    std::fs::write(&probe, b"").map_err(|source| BootstrapError::NotWritable {
        dir: dir.display().to_string(),
        source,
    })?;

    // The write proved the directory usable, so a failed cleanup is not fatal --
    // reporting it as "not writable" would be a false diagnosis.
    if let Err(err) = std::fs::remove_file(&probe) {
        tracing::warn!("could not remove write probe {}: {err}", probe.display());
    }

    Ok(())
}
