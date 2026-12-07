//! Failures of the conversion that seals or opens stored user data.
//!
//! Messages name a table, row or file and never a value or a key.

use std::path::PathBuf;

use data_protection::{KeyRingError, SealerError};

#[derive(Debug, thiserror::Error)]
pub enum ConversionError {
    #[error("database error during the conversion: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("database error while compacting the database file: {0}")]
    Compaction(#[from] sqlx::Error),

    #[error("key error during the conversion: {0}")]
    Key(#[from] KeyRingError),

    #[error("could not seal a value: {0}")]
    Seal(#[from] SealerError),

    #[error("row {id} of `{table}` does not open with the server key")]
    UnopenableRow { table: &'static str, id: i64 },

    #[error("row {id} of `{table}` changed while the conversion ran")]
    RowChanged { table: &'static str, id: i64 },

    #[error("row {id} of `{table}` did not read back equal, so it was left as it was")]
    RowNotVerified { table: &'static str, id: i64 },

    #[error("file `{path}` does not open with the server key")]
    UnopenableFile { path: PathBuf },

    #[error("file `{path}` did not read back equal, so it was left as it was")]
    FileNotVerified { path: PathBuf },

    #[error("file access failed for `{path}`: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("the database journal is busy and cannot be truncated; start again when no other process uses the database")]
    JournalBusy,
}
