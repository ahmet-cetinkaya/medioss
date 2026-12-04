use std::time::Duration as StdDuration;

use meditation_application::ports::{TagRepository, TagWriteError};
use sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use sqlx::sqlite::SqlitePoolOptions;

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
async fn list_is_ordered_by_folded_name() {
    let tags = repository().await;
    tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    tags.insert("Focus".into(), "focus".into()).await.unwrap();
    let names: Vec<String> = tags
        .list_all()
        .await
        .unwrap()
        .into_iter()
        .map(|t| t.name)
        .collect();
    assert_eq!(names, ["Focus", "Sleep"]);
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
async fn deleting_links_by_meditation_or_tag_leaves_the_rest() {
    let tags = repository().await;
    let sleep = tags.insert("Sleep".into(), "sleep".into()).await.unwrap();
    let focus = tags.insert("Focus".into(), "focus".into()).await.unwrap();
    tags.set_for_meditation(1, &[sleep.id, focus.id])
        .await
        .unwrap();
    tags.set_for_meditation(2, &[sleep.id]).await.unwrap();
    assert_eq!(tags.delete_links_for_tag(sleep.id).await, Ok(2));
    assert_eq!(tags.delete_links_for_meditation(1).await, Ok(1));
    assert!(tags.links_by_meditation().await.unwrap().is_empty());
    assert_eq!(tags.delete(sleep.id).await, Ok(true));
    assert_eq!(tags.delete(sleep.id).await, Ok(false));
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
