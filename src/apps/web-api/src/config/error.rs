//! Failures that abort startup before a `Config` exists.
//!
//! Re-exported as `crate::config::ConfigError`.

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ConfigError {
    #[error(
        "MEDIOSS_DATA_DIR is required: set it to the writable directory that will hold medioss.db and media/"
    )]
    MissingDataDir,

    #[error("SESSION_SECRET is required and must not be blank")]
    MissingSessionSecret,

    #[error("SESSION_TIMEOUT must be a positive duration in <n>d|h|m|s format, got `{value}`")]
    InvalidSessionTimeout { value: String },

    #[error("MEDIOSS_ORIGIN is required and must not be blank")]
    MissingMediossOrigin,

    #[error("MEDIOSS_ORIGIN must be a single absolute http:// or https:// origin, got `{value}`")]
    InvalidMediossOrigin { value: String },

    #[error(
        "MEDIOSS_DEV_ORIGIN must be blank or a single absolute http:// or https:// origin, got `{value}`"
    )]
    InvalidDevOrigin { value: String },

    #[error("SESSION_COOKIE_SECURE must be exactly `true` or `false`, got `{value}`")]
    InvalidSessionCookieSecure { value: String },

    #[error("MEDIOSS_CSP must be `enforced`, `report-only` or `off`, got `{value}`")]
    InvalidCspMode { value: String },

    #[error("MEDIOSS_COMPRESSION must be `on` or `off`, got `{value}`")]
    InvalidCompressionMode { value: String },

    #[error("MEDIOSS_PERF_TIMING must be `0` or `1`, got `{value}`")]
    InvalidPerfTiming { value: String },

    #[error("PORT must be a number between 0 and 65535, got `{value}`")]
    InvalidPort { value: String },

    #[error("{variable} must be a whole number of bytes between 1 and {maximum}, got `{value}`")]
    InvalidUploadLimit {
        variable: &'static str,
        maximum: u64,
        value: String,
    },

    #[error("MEDIOSS_BIND must be an IP address such as 0.0.0.0 or 127.0.0.1, got `{value}`")]
    InvalidBindHost { value: String },

    #[error("MEDIOSS_ENCRYPTION_KEY or MEDIOSS_ENCRYPTION_KEY_FILE is required")]
    MissingEncryptionKey,

    #[error("Both MEDIOSS_ENCRYPTION_KEY and MEDIOSS_ENCRYPTION_KEY_FILE are set: set only one")]
    EncryptionKeyConflict,

    #[error("{setting} is invalid: must be 32 bytes encoded in hex or base64")]
    InvalidEncryptionKey { setting: &'static str },

    #[error("MEDIOSS_ENCRYPTION_KEY_FILE at `{path}` is unreadable")]
    EncryptionKeyFileUnreadable { path: std::path::PathBuf },

    #[error("MEDIOSS_ENCRYPTION_KEY_FILE at `{path}` must not reside inside the data directory")]
    EncryptionKeyFileInsideDataDir { path: std::path::PathBuf },

    #[error("MEDIOSS_ENCRYPTION_KEY_FILE at `{path}` has multiple hard links")]
    EncryptionKeyFileLinked { path: std::path::PathBuf },
}
