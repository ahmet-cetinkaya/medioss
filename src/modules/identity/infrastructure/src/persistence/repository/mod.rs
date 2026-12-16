mod login_throttle_repository;
mod timestamps;
mod user_repository;
mod user_row;

use sea_orm::DatabaseConnection;

pub struct SeaOrmUserRepository {
    db: DatabaseConnection,
    /// Failed-login counts are read, raised in the domain and written back,
    /// and cleared by a correct password.
    /// Two failures for one address at the same moment would both read the
    /// old count (and both insert the first row), so they take turns. One
    /// process owns the data directory (the instance lock), so a lock inside
    /// the process is enough.
    failed_attempt_writes: tokio::sync::Mutex<()>,
}

impl SeaOrmUserRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self {
            db,
            failed_attempt_writes: tokio::sync::Mutex::new(()),
        }
    }
}
