use std::sync::Arc;

use chrono::{Duration, Utc};
use data_protection::{KeyRing, Protector, ServerKey, Unreadable};
use kernel::UserId;
use meditation_application::ports::NoteRepository;

use super::SeaOrmNoteRepository;
use std::time::Duration as StdDuration;

use sea_orm::{ConnectionTrait, DatabaseConnection, SqlxSqliteConnector, Statement};
use sqlx::sqlite::SqlitePoolOptions;

use crate::migrations::migrate;

async fn open() -> DatabaseConnection {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .idle_timeout(None::<StdDuration>)
        .max_lifetime(None::<StdDuration>)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    let connection = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    migrate(&connection).await.unwrap();
    data_protection::migrate_data_protection(&connection)
        .await
        .unwrap();
    connection
}

async fn protector_for(connection: &DatabaseConnection, key_byte: u8) -> Protector {
    let server_key = ServerKey::parse(&format!("{key_byte:02x}").repeat(32)).unwrap();
    Protector::load(
        Arc::new(KeyRing::new()),
        Arc::new(server_key),
        connection.clone(),
    )
    .await
    .unwrap()
}

async fn repository_on(connection: DatabaseConnection) -> SeaOrmNoteRepository {
    let protector = protector_for(&connection, 1).await;
    SeaOrmNoteRepository::new(connection, protector)
}

async fn stored_texts(db: &DatabaseConnection) -> Vec<String> {
    db.query_all_raw(Statement::from_string(
        db.get_database_backend(),
        "SELECT text FROM meditation_notes ORDER BY id",
    ))
    .await
    .unwrap()
    .iter()
    .map(|row| row.try_get("", "text").unwrap())
    .collect()
}

const ALICE: i64 = 1;
const BOB: i64 = 2;

#[tokio::test]
async fn insert_sets_both_timestamps_and_ownership() {
    let repository = repository_on(open().await).await;
    let created_at = Utc::now();

    let note = repository
        .insert(UserId::new(ALICE), 10, "Calm".to_owned(), created_at)
        .await
        .unwrap();

    assert_eq!(note.user_id, UserId::new(ALICE));
    assert_eq!(note.meditation_id, 10);
    assert_eq!(note.text, "Calm");
    assert_eq!(note.created_at, note.updated_at);
    assert_eq!(note.created_at.timestamp(), created_at.timestamp());
}

#[tokio::test]
async fn list_for_is_scoped_to_user_and_meditation_newest_first() {
    let repository = repository_on(open().await).await;
    let now = Utc::now();
    repository
        .insert(UserId::new(ALICE), 10, "one".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(ALICE), 10, "two".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(ALICE), 11, "other".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(BOB), 10, "bob".to_owned(), now)
        .await
        .unwrap();

    let texts: Vec<String> = repository
        .list_for(UserId::new(ALICE), 10, None, 100)
        .await
        .unwrap()
        .into_iter()
        .map(|note| note.text)
        .collect();

    assert_eq!(texts, vec!["two", "one"]);
    assert!(repository
        .list_for(UserId::new(3), 10, None, 100)
        .await
        .unwrap()
        .is_empty());
}

#[tokio::test]
async fn list_for_user_orders_by_created_at_then_id_descending() {
    let repository = repository_on(open().await).await;
    let now = Utc::now();
    repository
        .insert(
            UserId::new(ALICE),
            1,
            "old".to_owned(),
            now - Duration::seconds(60),
        )
        .await
        .unwrap();
    repository
        .insert(UserId::new(ALICE), 2, "tie-a".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(ALICE), 3, "tie-b".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(BOB), 1, "bob".to_owned(), now)
        .await
        .unwrap();

    let texts: Vec<String> = repository
        .list_for_user(UserId::new(ALICE))
        .await
        .unwrap()
        .into_iter()
        .map(|note| note.text)
        .collect();

    assert_eq!(texts, vec!["tie-b", "tie-a", "old"]);
}

#[tokio::test]
async fn update_changes_text_and_updated_at_only_for_the_author_and_meditation() {
    let repository = repository_on(open().await).await;
    let created_at = Utc::now();
    let later = created_at + Duration::seconds(30);
    let note = repository
        .insert(UserId::new(ALICE), 10, "draft".to_owned(), created_at)
        .await
        .unwrap();

    assert!(!repository
        .update(note.id, 10, UserId::new(BOB), "hijack".to_owned(), later)
        .await
        .unwrap());
    assert!(!repository
        .update(note.id, 11, UserId::new(ALICE), "wrong".to_owned(), later)
        .await
        .unwrap());
    assert!(!repository
        .update(999, 10, UserId::new(ALICE), "none".to_owned(), later)
        .await
        .unwrap());
    assert!(repository
        .update(note.id, 10, UserId::new(ALICE), "final".to_owned(), later)
        .await
        .unwrap());

    let stored = repository
        .list_for(UserId::new(ALICE), 10, None, 100)
        .await
        .unwrap()
        .remove(0);
    assert_eq!(stored.text, "final");
    assert_eq!(stored.updated_at.timestamp(), later.timestamp());
    assert_eq!(stored.created_at.timestamp(), created_at.timestamp());
}

#[tokio::test]
async fn delete_is_author_and_meditation_scoped() {
    let repository = repository_on(open().await).await;
    let note = repository
        .insert(UserId::new(ALICE), 10, "x".to_owned(), Utc::now())
        .await
        .unwrap();

    assert!(!repository
        .delete(note.id, 10, UserId::new(BOB))
        .await
        .unwrap());
    assert!(!repository
        .delete(note.id, 11, UserId::new(ALICE))
        .await
        .unwrap());
    assert!(repository
        .delete(note.id, 10, UserId::new(ALICE))
        .await
        .unwrap());
    assert!(!repository
        .delete(note.id, 10, UserId::new(ALICE))
        .await
        .unwrap());
}

#[tokio::test]
async fn bulk_deletes_count_removed_rows() {
    let repository = repository_on(open().await).await;
    let now = Utc::now();
    repository
        .insert(UserId::new(ALICE), 10, "a".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(BOB), 10, "b".to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(BOB), 11, "c".to_owned(), now)
        .await
        .unwrap();

    assert_eq!(repository.delete_for_meditation(10).await.unwrap(), 2);
    assert_eq!(repository.delete_for_meditation(10).await.unwrap(), 0);
    assert_eq!(
        repository
            .delete_all_for_user(UserId::new(BOB))
            .await
            .unwrap(),
        1
    );
    assert_eq!(
        repository
            .delete_all_for_user(UserId::new(BOB))
            .await
            .unwrap(),
        0
    );
}

const SECRET_TEXT: &str = "the long talk with mum, 😊";

#[tokio::test]
async fn a_note_is_stored_sealed_and_read_back_equal() {
    let db = open().await;
    let repository = repository_on(db.clone()).await;

    let note = repository
        .insert(UserId::new(ALICE), 10, SECRET_TEXT.to_owned(), Utc::now())
        .await
        .unwrap();

    let stored = stored_texts(&db).await.remove(0);
    assert!(stored.starts_with("enc1:"));
    assert!(!stored.contains("mum"));
    assert_eq!(note.text, SECRET_TEXT);
    let listed = repository.list_for_user(UserId::new(ALICE)).await.unwrap();
    assert_eq!(listed[0].text, SECRET_TEXT);
}

#[tokio::test]
async fn saving_the_same_text_twice_and_updating_store_different_bytes() {
    let db = open().await;
    let repository = repository_on(db.clone()).await;
    let now = Utc::now();
    let first = repository
        .insert(UserId::new(ALICE), 10, SECRET_TEXT.to_owned(), now)
        .await
        .unwrap();
    repository
        .insert(UserId::new(ALICE), 10, SECRET_TEXT.to_owned(), now)
        .await
        .unwrap();
    let before = stored_texts(&db).await;

    repository
        .update(
            first.id,
            10,
            UserId::new(ALICE),
            SECRET_TEXT.to_owned(),
            now,
        )
        .await
        .unwrap();

    let after = stored_texts(&db).await;
    assert_ne!(before[0], before[1]);
    assert_ne!(before[0], after[0]);
}

#[tokio::test]
async fn a_note_moved_to_another_record_or_user_reads_as_unreadable() {
    let db = open().await;
    let repository = repository_on(db.clone()).await;
    let now = Utc::now();
    for (user, text) in [(ALICE, SECRET_TEXT), (ALICE, "other"), (BOB, "bob")] {
        repository
            .insert(UserId::new(user), 10, text.to_owned(), now)
            .await
            .unwrap();
    }
    let sealed = stored_texts(&db).await.remove(0);
    for target in [2, 3] {
        db.execute_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE meditation_notes SET text = ? WHERE id = ?",
            [sealed.clone().into(), target.into()],
        ))
        .await
        .unwrap();
    }

    let alice = repository.list_for_user(UserId::new(ALICE)).await.unwrap();
    let bob = repository.list_for_user(UserId::new(BOB)).await.unwrap();

    assert_eq!(alice[0].text, Unreadable::NOTE);
    assert_eq!(bob[0].text, Unreadable::NOTE);
}

#[tokio::test]
async fn a_plain_note_injected_after_the_conversion_reads_as_unreadable() {
    let db = open().await;
    let protector = protector_for(&db, 1).await;
    protector.mark_converted();
    let repository = SeaOrmNoteRepository::new(db.clone(), protector);
    repository
        .insert(UserId::new(ALICE), 10, "kept".to_owned(), Utc::now())
        .await
        .unwrap();
    db.execute_raw(Statement::from_string(
        db.get_database_backend(),
        "UPDATE meditation_notes SET text = 'planted'",
    ))
    .await
    .unwrap();

    let listed = repository.list_for_user(UserId::new(ALICE)).await.unwrap();

    assert_eq!(listed[0].text, Unreadable::NOTE);
}

#[tokio::test]
async fn a_second_server_key_reads_unreadable_and_cannot_write() {
    let db = open().await;
    let repository = repository_on(db.clone()).await;
    repository
        .insert(UserId::new(ALICE), 10, SECRET_TEXT.to_owned(), Utc::now())
        .await
        .unwrap();
    let other = SeaOrmNoteRepository::new(db.clone(), protector_for(&db, 2).await);

    let listed = other.list_for_user(UserId::new(ALICE)).await.unwrap();
    let refused = other
        .insert(UserId::new(ALICE), 10, "new".to_owned(), Utc::now())
        .await;

    assert_eq!(listed[0].text, Unreadable::NOTE);
    assert!(refused.is_err());
    assert_eq!(stored_texts(&db).await.len(), 1);
}

#[tokio::test]
async fn pages_follow_the_time_written_not_the_row_id() {
    let repository = repository_on(open().await).await;
    let user = UserId::new(ALICE);
    let now = Utc::now();
    let day = chrono::Duration::days(1);
    // The imported note gets the newest row id and the oldest time.
    for (text, written) in [
        ("today", now),
        ("yesterday", now - day),
        ("imported", now - day * 9),
    ] {
        repository
            .insert(user, 10, text.to_owned(), written)
            .await
            .unwrap();
    }
    repository
        .insert(user, 10, "also today".to_owned(), now)
        .await
        .unwrap();

    let first = repository.list_for(user, 10, None, 2).await.unwrap();
    let last = first.last().unwrap();
    let rest = repository
        .list_for(user, 10, Some((last.created_at, last.id)), 5)
        .await
        .unwrap();

    let texts: Vec<&str> = first
        .iter()
        .chain(&rest)
        .map(|note| note.text.as_str())
        .collect();
    assert_eq!(texts, ["also today", "today", "yesterday", "imported"]);
}
