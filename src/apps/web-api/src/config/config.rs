//! The resolved startup configuration.
//!
//! Re-exported as `crate::config::Config`; construct it via `config::from_env`
//! or `config::from_vars`.

use std::{net::IpAddr, path::PathBuf, time::Duration};

use super::{CompressionMode, CspMode, EncryptionKey, PerfTiming, SessionSecret, UploadLimits};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub data_dir: PathBuf,
    pub bind_host: IpAddr,
    pub port: u16,
    pub static_dir: PathBuf,
    pub session_secret: SessionSecret,
    pub encryption_key: EncryptionKey,
    pub session_timeout: Duration,
    pub medioss_origin: String,
    pub dev_origin: Option<String>,
    pub session_cookie_secure: bool,
    pub csp_mode: CspMode,
    pub compression: CompressionMode,
    pub perf_timing: PerfTiming,
    pub upload_limits: UploadLimits,
}
