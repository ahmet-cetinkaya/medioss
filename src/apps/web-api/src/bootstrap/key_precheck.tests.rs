use data_protection::{KeyRing, KeyRingError, ServerKey};
use sea_orm::Database;

use super::{refuse_wrong_key, DATABASE_FILE_NAME};

/// Every file in the folder with its bytes, to prove a refusal wrote nothing.
fn folder_snapshot(folder: &std::path::Path) -> Vec<(std::ffi::OsString, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            (
                path.file_name().unwrap().to_owned(),
                std::fs::read(&path).unwrap(),
            )
        })
        .collect();
    files.sort();
    files
}

fn key(byte: u8) -> ServerKey {
    ServerKey::parse(&format!("{byte:02x}").repeat(32)).unwrap()
}

#[test]
fn passes_when_there_is_no_database_yet() {
    let data = tempfile::tempdir().unwrap();

    assert!(refuse_wrong_key(data.path(), &key(1)).is_ok());
}

#[tokio::test]
async fn passes_with_the_key_that_made_the_check_and_refuses_another() {
    let data = tempfile::tempdir().unwrap();
    let url = format!(
        "sqlite://{}?mode=rwc",
        data.path().join(DATABASE_FILE_NAME).display()
    );
    let database = Database::connect(&url).await.unwrap();
    data_protection::migrate_data_protection(&database)
        .await
        .unwrap();
    KeyRing::new()
        .check_or_init(&key(1), &database)
        .await
        .unwrap();
    database.close().await.unwrap();

    let dir = data.path().to_path_buf();
    let before = folder_snapshot(&dir);
    let verdicts = tokio::task::spawn_blocking(move || {
        (
            refuse_wrong_key(&dir, &key(1)),
            refuse_wrong_key(&dir, &key(2)),
        )
    })
    .await
    .unwrap();

    assert!(verdicts.0.is_ok());
    assert!(matches!(verdicts.1, Err(KeyRingError::KeyMismatch)));
    assert_eq!(folder_snapshot(data.path()), before);
}

#[test]
fn refuses_a_database_file_that_cannot_be_read() {
    let data = tempfile::tempdir().unwrap();
    std::fs::write(
        data.path().join(DATABASE_FILE_NAME),
        b"this is not a database, and it is long enough to look like a header",
    )
    .unwrap();

    let before = folder_snapshot(data.path());

    assert!(refuse_wrong_key(data.path(), &key(1)).is_err());
    assert_eq!(folder_snapshot(data.path()), before);
}

#[tokio::test]
async fn refuses_a_database_with_only_one_of_the_key_tables() {
    let data = tempfile::tempdir().unwrap();
    let url = format!(
        "sqlite://{}?mode=rwc",
        data.path().join(DATABASE_FILE_NAME).display()
    );
    let database = Database::connect(&url).await.unwrap();
    data_protection::migrate_data_protection(&database)
        .await
        .unwrap();
    sea_orm::ConnectionTrait::execute_unprepared(&database, "DROP TABLE data_protection_user_keys")
        .await
        .unwrap();
    database.close().await.unwrap();
    let dir = data.path().to_path_buf();
    let before = folder_snapshot(&dir);

    let refused = tokio::task::spawn_blocking(move || refuse_wrong_key(&dir, &key(1)))
        .await
        .unwrap();

    assert!(refused.is_err());
    assert_eq!(folder_snapshot(data.path()), before);
}

#[test]
fn passes_an_empty_database_file_with_no_key_tables() {
    let data = tempfile::tempdir().unwrap();
    std::fs::write(data.path().join(DATABASE_FILE_NAME), b"").unwrap();

    assert!(refuse_wrong_key(data.path(), &key(1)).is_ok());
}

#[tokio::test]
async fn a_data_dir_path_with_url_characters_is_still_checked() {
    let parent = tempfile::tempdir().unwrap();
    let data_dir = parent.path().join("odd?name#here%20");
    std::fs::create_dir(&data_dir).unwrap();
    let options = sea_orm::sqlx::sqlite::SqliteConnectOptions::new()
        .filename(data_dir.join(DATABASE_FILE_NAME))
        .create_if_missing(true);
    let pool = sea_orm::sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let database = sea_orm::SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    data_protection::migrate_data_protection(&database)
        .await
        .unwrap();
    KeyRing::new()
        .check_or_init(&key(1), &database)
        .await
        .unwrap();
    database.close().await.unwrap();

    let checked = tokio::task::spawn_blocking(move || refuse_wrong_key(&data_dir, &key(2)))
        .await
        .unwrap();

    assert!(matches!(checked, Err(KeyRingError::KeyMismatch)));
}
