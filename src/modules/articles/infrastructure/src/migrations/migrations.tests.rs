use std::{path::Path, str::FromStr, time::Duration};

use sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions},
    SqlitePool,
};

use super::migrate;

const STARTUP_TIMEOUT: Duration = Duration::from_secs(5);

struct TestDatabase {
    _directory: tempfile::TempDir,
    pool: SqlitePool,
    connection: DatabaseConnection,
}

impl TestDatabase {
    async fn open() -> Self {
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

#[tokio::test]
async fn fresh_database_applies_the_schema_and_ledger() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();

    let ledger: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM articles_migrations")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(ledger, 3, "exactly three applied migrations in the ledger");

    for table in [
        "articles_categories",
        "articles",
        "articles_media",
        "articles_favorites",
    ] {
        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?",
        )
        .bind(table)
        .fetch_one(&db.pool)
        .await
        .unwrap();
        assert_eq!(exists, 1, "{table} exists");
    }

    // Verify description column exists on articles
    let col_exists: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM pragma_table_info('articles') WHERE name='description'",
    )
    .fetch_one(&db.pool)
    .await
    .unwrap();
    assert_eq!(col_exists, 1, "description column exists on articles");
}

#[tokio::test]
async fn migrating_twice_is_a_noop() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    migrate(&db.connection).await.unwrap();
    let ledger: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM articles_migrations")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert_eq!(ledger, 3);
}
