use crate::sealer_error::SealerError;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum KeyRingError {
    #[error("Database error: {0}")]
    Database(#[from] sea_orm::DbErr),

    #[error("Sealer error: {0}")]
    Sealer(#[from] SealerError),

    #[error("User key is unreadable or corrupted")]
    KeyUnreadable,

    #[error("Server key does not match existing keys or key check")]
    KeyMismatch,

    #[error("User is deleted (tombstoned)")]
    UserDeleted,
}
