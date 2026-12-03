use std::{path::Path, str::FromStr, time::Duration};

use sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};

const STARTUP_TIMEOUT: Duration = Duration::from_secs(5);

/// Opens a throwaway SQLite database for one repository test.
pub(crate) struct TestDatabase {
    _directory: tempfile::TempDir,
    pub pool: SqlitePool,
    pub connection: DatabaseConnection,
}

impl TestDatabase {
    pub(crate) async fn open() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let pool = open_pool(&directory.path().join("articles.sqlite")).await;
        let connection = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool.clone());
        Self {
            _directory: directory,
            pool,
            connection,
        }
    }
}

async fn open_pool(path: &Path) -> SqlitePool {
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.display()))
        .unwrap()
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal);
    SqlitePoolOptions::new()
        .max_connections(2)
        .acquire_timeout(STARTUP_TIMEOUT)
        .connect_with(options)
        .await
        .unwrap()
}

#[cfg(test)]
#[path = "test_database.tests.rs"]
mod tests;
