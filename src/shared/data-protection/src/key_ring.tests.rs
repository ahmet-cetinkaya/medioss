use super::*;
use crate::migrations;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use sea_orm::{Database, DatabaseBackend, Statement};
use std::sync::Arc;
use tempfile::tempdir;

async fn setup_test_db() -> (DatabaseConnection, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("test.db");
    let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
    let db = Database::connect(&db_url).await.unwrap();
    migrations::migrate(&db).await.unwrap();
    (db, dir)
}

#[tokio::test]
async fn test_key_for_concurrency_32() {
    let (db, _dir) = setup_test_db().await;
    let _server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let ring = Arc::new(KeyRing::new());

    let mut handles = vec![];
    for _ in 0..32 {
        let db_clone = db.clone();
        let sk_clone = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
        let ring_clone = Arc::clone(&ring);
        handles.push(tokio::spawn(async move {
            ring_clone.key_for(100, &db_clone, &sk_clone).await
        }));
    }

    let mut first_key: Option<Zeroizing<[u8; 32]>> = None;
    for h in handles {
        let k = h.await.unwrap().unwrap();
        if let Some(ref fk) = first_key {
            assert_eq!(fk.as_ref(), k.as_ref());
        } else {
            first_key = Some(k);
        }
    }
}

#[tokio::test]
async fn test_cross_user_key_copy_fails_fr017() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let ring = KeyRing::new();

    let _k1 = ring.key_for(1, &db, &server_key).await.unwrap();
    let _k2 = ring.key_for(2, &db, &server_key).await.unwrap();

    let stmt = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "SELECT sealed FROM data_protection_user_keys WHERE user_id = 1",
        vec![],
    );
    let row = db.query_one_raw(stmt).await.unwrap().unwrap();
    let sealed1: Vec<u8> = row.try_get("", "sealed").unwrap();

    let update_stmt = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        "UPDATE data_protection_user_keys SET sealed = ? WHERE user_id = 2",
        vec![sealed1.into()],
    );
    db.execute_raw(update_stmt).await.unwrap();

    // Use a fresh KeyRing instance to bypass in-memory cache
    let ring_fresh = KeyRing::new();
    let res = ring_fresh.key_for(2, &db, &server_key).await;
    assert!(matches!(res, Err(KeyRingError::KeyUnreadable)));
}

#[tokio::test]
async fn test_destroy_and_tombstone() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let ring = KeyRing::new();

    let _k = ring.key_for(50, &db, &server_key).await.unwrap();
    ring.destroy(50, &db).await.unwrap();

    let res = ring.key_for(50, &db, &server_key).await;
    assert!(matches!(res, Err(KeyRingError::UserDeleted)));
}

#[tokio::test]
async fn test_key_check_lifecycle() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let wrong_key = ServerKey::parse(&STANDARD.encode([2u8; 32])).unwrap();
    let ring = KeyRing::new();

    ring.check_or_init(&server_key, &db).await.unwrap();
    ring.check_or_init(&server_key, &db).await.unwrap();

    let err = ring.check_or_init(&wrong_key, &db).await;
    assert!(matches!(err, Err(KeyRingError::KeyMismatch)));
}

#[test]
fn test_peek_key_check_immutable() {
    let dir = tempdir().unwrap();
    let db_path = dir.path().join("peek.db");
    let server_key = ServerKey::parse(&STANDARD.encode([3u8; 32])).unwrap();

    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(async {
        let db_url = format!("sqlite://{}?mode=rwc", db_path.display());
        let db = Database::connect(&db_url).await.unwrap();
        migrations::migrate(&db).await.unwrap();
        let ring = KeyRing::new();
        ring.check_or_init(&server_key, &db).await.unwrap();
    });

    let entries_before: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();

    let verdict = KeyRing::peek_key_check(&db_path, &server_key).unwrap();
    assert_eq!(verdict, KeyCheckVerdict::Matches);

    let entries_after: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .collect();
    assert_eq!(entries_before, entries_after);
}

#[test]
fn the_key_cache_never_holds_more_than_its_bound() {
    let ring = KeyRing::new();
    let key = Zeroizing::new([5u8; 32]);

    for user_id in 0..(MAX_CACHE_SIZE as u64 + 50) {
        ring.remember(user_id, &key).unwrap();
    }

    let guard = ring.cache.read().unwrap();
    assert_eq!(guard.keys.len(), MAX_CACHE_SIZE);
    assert_eq!(guard.order.len(), MAX_CACHE_SIZE);
    assert!(!guard.keys.contains_key(&0));
    assert!(guard.keys.contains_key(&(MAX_CACHE_SIZE as u64 + 49)));
}

#[tokio::test]
async fn an_unopenable_key_stays_as_it_is_and_is_never_replaced() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let other_key = ServerKey::parse(&STANDARD.encode([2u8; 32])).unwrap();
    KeyRing::new().key_for(9, &db, &server_key).await.unwrap();
    let before = stored_key(&db, 9).await;

    let refused = KeyRing::new().key_for(9, &db, &other_key).await;

    assert!(matches!(refused, Err(KeyRingError::KeyUnreadable)));
    assert_eq!(stored_key(&db, 9).await, before);
}

async fn stored_key(db: &DatabaseConnection, user_id: u64) -> Vec<u8> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT sealed FROM data_protection_user_keys WHERE user_id = ?",
            vec![user_id.into()],
        ))
        .await
        .unwrap()
        .unwrap();
    row.try_get("", "sealed").unwrap()
}

#[tokio::test]
async fn a_key_read_before_the_destroy_is_not_cached_again_after_it() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let ring = KeyRing::new();
    let key = ring.key_for(70, &db, &server_key).await.unwrap();

    ring.destroy(70, &db).await.unwrap();
    // A request that read the key before the destroy now reaches `remember`.
    let late = ring.remember(70, &key);

    assert!(matches!(late, Err(KeyRingError::UserDeleted)));
    assert!(ring.cache.read().unwrap().keys.is_empty());
    assert!(matches!(
        ring.key_for(70, &db, &server_key).await,
        Err(KeyRingError::UserDeleted)
    ));
}

#[tokio::test]
async fn user_keys_without_a_key_check_row_are_refused() {
    let (db, _dir) = setup_test_db().await;
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    KeyRing::new().key_for(3, &db, &server_key).await.unwrap();

    let result = KeyRing::new().check_or_init(&server_key, &db).await;

    assert!(matches!(result, Err(KeyRingError::KeyMismatch)));
}

#[tokio::test]
async fn a_destroyed_key_leaves_no_copy_in_the_database_files() {
    let dir = tempdir().unwrap();
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(dir.path().join("wipe.db"))
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .pragma("secure_delete", "ON");
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let db = sea_orm::SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    migrations::migrate(&db).await.unwrap();
    let server_key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let ring = KeyRing::new();
    ring.key_for(4, &db, &server_key).await.unwrap();
    let wrapped = stored_key(&db, 4).await;
    ring.destroy(4, &db).await.unwrap();
    db.execute_raw(Statement::from_string(
        DatabaseBackend::Sqlite,
        "PRAGMA wal_checkpoint(TRUNCATE)",
    ))
    .await
    .unwrap();

    for entry in std::fs::read_dir(dir.path()).unwrap() {
        let bytes = std::fs::read(entry.unwrap().path()).unwrap();
        assert!(
            !bytes.windows(wrapped.len()).any(|window| window == wrapped),
            "the wrapped key is still in a database file"
        );
    }
}
