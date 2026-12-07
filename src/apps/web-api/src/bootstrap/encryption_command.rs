//! The `encrypt-data` and `decrypt-data` operator commands.
//!
//! They work on a data directory without a running server, so they can run on a
//! copy first. They take the same lock as the server and refuse while it is
//! held, so a conversion never mixes with writes of a live server.

use std::path::Path;

use data_protection::KeyRingError;

use super::{
    database,
    encryption_conversion::{convert_all, revert_all, ConversionReport},
    encryption_conversion_error::ConversionError,
    key_precheck,
    migrations::migrate_all,
    try_acquire, BootstrapError, LockError,
};
use crate::config::{ConfigError, EncryptionKey};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EncryptionCommand {
    Encrypt,
    Decrypt,
}

#[derive(Debug, thiserror::Error)]
pub enum EncryptionCommandError {
    #[error("no database found at {0}")]
    NoDatabase(String),
    #[error(transparent)]
    Config(#[from] ConfigError),
    #[error(transparent)]
    Lock(#[from] LockError),
    #[error(transparent)]
    Key(#[from] KeyRingError),
    #[error(transparent)]
    Database(#[from] BootstrapError),
    #[error(transparent)]
    Conversion(#[from] ConversionError),
}

/// Converts the data directory and returns what changed. The key comes from
/// the same settings as the server's, checked the same way.
pub async fn run_encryption_command(
    command: EncryptionCommand,
    data_dir: &Path,
    encryption_key: &EncryptionKey,
) -> Result<ConversionReport, EncryptionCommandError> {
    let database_path = data_dir.join("medioss.db");
    if !database_path.exists() {
        return Err(EncryptionCommandError::NoDatabase(
            database_path.display().to_string(),
        ));
    }
    let _instance_lock = try_acquire(data_dir)?;
    // The pre-check runs its own small runtime, so it cannot run on this one.
    let (checked_dir, checked_key) = (data_dir.to_path_buf(), encryption_key.clone());
    tokio::task::spawn_blocking(move || {
        key_precheck::refuse_wrong_key(&checked_dir, checked_key.server_key())
    })
    .await
    .map_err(|_| KeyRingError::KeyUnreadable)??;
    let database = database::open(&database_path).await?;
    migrate_all(&database).await;
    let protector = key_precheck::confirm_key(&database.connection, encryption_key).await?;
    let report = match command {
        EncryptionCommand::Encrypt => {
            // A plain value that appeared after an earlier conversion is
            // converted only here, on the operator's order (FR-020).
            protector.clear_conversion_markers().await?;
            convert_all(&database, &protector, data_dir).await?
        }
        EncryptionCommand::Decrypt => revert_all(&database, &protector, data_dir).await?,
    };
    database.pool.close().await;
    Ok(report)
}

/// Seals what is still plain and wipes the plain copies before the server
/// answers a request. A server that cannot finish does not start, because
/// serving over half-wiped files would break the promise of the conversion.
pub async fn convert_at_startup(
    database: &database::Database,
    protector: &data_protection::Protector,
    data_dir: &Path,
) {
    match convert_all(database, protector, data_dir).await {
        Ok(report) if report.already_done => {}
        Ok(report) => {
            tracing::info!(
                rows = report.rows_changed,
                avatars = report.avatars_changed,
                left_unreadable = report.left_unreadable,
                "sealed the stored user data and wiped the freed pages"
            );
            if report.blanked > 0 {
                tracing::warn!(
                    blanked = report.blanked,
                    "plain values of deleted members were blanked"
                );
            }
            if report.left_plain > 0 {
                tracing::warn!(
                    left_plain = report.left_plain,
                    "plain values of members without a usable key were left plain; see the earlier log lines for their rows"
                );
            }
        }
        Err(err) => super::report::fail(super::report::with_causes(&err)),
    }
}

#[cfg(test)]
#[path = "encryption_command.tests.rs"]
mod tests;
