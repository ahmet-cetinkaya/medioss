use std::time::Duration as StdDuration;

use meditation_application::ports::{TagRepository, TagWriteError};
use sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use super::SeaOrmTagRepository;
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
    connection
}

async fn repository() -> SeaOrmTagRepository {
    SeaOrmTagRepository::new(open().await)
}

#[tokio::test]
async fn a_second_tag_with_the_same_folded_name_is_refused() {
    let tags = repository().await;
    tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let duplicate = tags.insert("sleep".into(), "sleep".into()).await;
    assert_eq!(duplicate, Err(TagWriteError::Duplicate));
}

#[tokio::test]
async fn rename_keeps_the_row_and_refuses_another_tags_name() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    tags.insert("Focus".into(), "focus".into()).await.unwrap();
    assert_eq!(
        tags.rename(sleep.id, "Evening".into(), "evening".into())
            .await,
        Ok(true)
    );
    assert_eq!(
        tags.find_by_id(sleep.id).await.unwrap().unwrap().name,
        "Evening"
    );
    assert_eq!(
        tags.rename(sleep.id, "FOCUS".into(), "focus".into()).await,
        Err(TagWriteError::Duplicate)
    );
    assert_eq!(tags.rename(99, "x".into(), "x".into()).await, Ok(false));
}

#[tokio::test]
async fn list_is_ordered_by_name_in_turkish_alphabet() {
    let tags = repository().await;
    for name in ["Sleep", "Şifa", "Focus", "Çay", "Işık", "ılık"] {
        tags.insert(name.into(), name.to_lowercase()).await.unwrap();
    }
    let names: Vec<String> = tags
        .list_all()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["Çay", "Focus", "ılık", "Işık", "Sleep", "Şifa"]);
}

#[tokio::test]
async fn set_for_meditation_replaces_the_links_exactly() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let focus = tags.insert("Focus".into(), "focus".into()).await.unwrap();
    tags.set_for_meditation(7, &[sleep.id, focus.id])
        .await
        .unwrap();
    tags.set_for_meditation(7, &[focus.id]).await.unwrap();
    tags.set_for_meditation(8, &[sleep.id]).await.unwrap();
    let links = tags.links_by_meditation().await.unwrap();
    assert_eq!(links[&7], vec![focus.id]);
    assert_eq!(links[&8], vec![sleep.id]);
}

#[tokio::test]
async fn deleting_links_by_meditation_leaves_the_rest() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let focus = tags.insert("Focus".into(), "focus".into()).await.unwrap();
    tags.set_for_meditation(1, &[sleep.id, focus.id])
        .await
        .unwrap();
    tags.set_for_meditation(2, &[sleep.id]).await.unwrap();
    assert_eq!(tags.delete_links_for_meditation(1).await, Ok(2));
    let links = tags.links_by_meditation().await.unwrap();
    assert_eq!(links.len(), 1);
    assert_eq!(links[&2], vec![sleep.id]);
}

#[tokio::test]
async fn deleting_a_tag_removes_its_links_and_keeps_the_others() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let focus = tags.insert("Focus".into(), "focus".into()).await.unwrap();
    tags.set_for_meditation(1, &[sleep.id, focus.id])
        .await
        .unwrap();
    tags.set_for_meditation(2, &[sleep.id]).await.unwrap();
    assert_eq!(tags.delete(sleep.id).await, Ok(true));
    assert_eq!(tags.delete(sleep.id).await, Ok(false));
    let links = tags.links_by_meditation().await.unwrap();
    assert_eq!(links[&1], vec![focus.id]);
    assert!(!links.contains_key(&2));
}

#[tokio::test]
async fn setting_a_deleted_tag_fails_and_changes_nothing() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let focus = tags.insert("Focus".into(), "focus".into()).await.unwrap();
    tags.set_for_meditation(7, &[focus.id]).await.unwrap();
    tags.delete(sleep.id).await.unwrap();
    assert!(tags
        .set_for_meditation(7, &[focus.id, sleep.id])
        .await
        .is_err());
    assert_eq!(
        tags.links_by_meditation().await.unwrap()[&7],
        vec![focus.id]
    );
}

#[tokio::test]
async fn racing_set_and_delete_never_leave_a_link_to_a_deleted_tag() {
    // A file database with several connections, so the two writers really
    // overlap; the in-memory pool above has one connection and would not.
    let path = std::env::temp_dir().join(format!("medioss-tags-race-{}.db", std::process::id()));
    let pool = SqlitePoolOptions::new()
        .max_connections(4)
        .connect_with(
            SqliteConnectOptions::new()
                .filename(&path)
                .create_if_missing(true)
                .busy_timeout(StdDuration::from_secs(5)),
        )
        .await
        .unwrap();
    let connection = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    migrate(&connection).await.unwrap();
    let tags = std::sync::Arc::new(SeaOrmTagRepository::new(connection));
    for round in 0..20 {
        let doomed = tags
            .insert(format!("T{round}"), format!("t{round}"))
            .await
            .unwrap();
        let setter = {
            let tags = tags.clone();
            tokio::spawn(async move { tags.set_for_meditation(round, &[doomed.id]).await })
        };
        let deleter = {
            let tags = tags.clone();
            tokio::spawn(async move { tags.delete(doomed.id).await })
        };
        let _ = setter.await.unwrap();
        deleter.await.unwrap().unwrap();
        let alive: Vec<i64> = tags
            .list_all()
            .await
            .unwrap()
            .iter()
            .map(|t| t.id)
            .collect();
        for linked in tags.links_by_meditation().await.unwrap().values().flatten() {
            assert!(alive.contains(linked), "link to deleted tag {linked}");
        }
    }
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn links_for_many_meditations_come_back_in_one_read() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    for meditation_id in 1..=40 {
        tags.set_for_meditation(meditation_id, &[sleep.id])
            .await
            .unwrap();
    }
    assert_eq!(tags.links_by_meditation().await.unwrap().len(), 40);
}
