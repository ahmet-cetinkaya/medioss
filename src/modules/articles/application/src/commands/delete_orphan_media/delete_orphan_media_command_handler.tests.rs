use std::sync::Arc;

use super::*;
use crate::test_support::{FakeBlobStore, FakeRepositories};
use articles_domain::ArticleMedia;
use chrono::{Duration, Utc};

fn orphan(id: i64, claimed: Option<i64>) -> ArticleMedia {
    ArticleMedia::new(
        id,
        claimed,
        articles_domain::MediaKind::Image,
        &format!("articles/blob-{id}.webp"),
        "image/webp",
        9,
        Utc::now() - Duration::minutes(1),
    )
    .unwrap()
}

#[tokio::test]
async fn deletes_unclaimed_upload_and_blob() {
    let repo = FakeRepositories::with_state(crate::test_support::RepositoryState {
        media: vec![orphan(1, None)],
        next_media_id: 1,
        ..Default::default()
    });
    let blobs = std::sync::Arc::new(FakeBlobStore::new());
    let handler = DeleteOrphanMediaCommandHandler::new(Arc::new(repo.clone()), blobs.clone());
    handler
        .handle(DeleteOrphanMediaCommand { id: 1 })
        .await
        .unwrap();
    assert!(repo.state.lock().unwrap().media.is_empty());
    assert_eq!(
        blobs.deleted.lock().unwrap().as_slice(),
        ["articles/blob-1.webp"]
    );
}

#[tokio::test]
async fn claimed_media_is_refused() {
    let repo = FakeRepositories::with_state(crate::test_support::RepositoryState {
        media: vec![orphan(1, Some(6))],
        next_media_id: 1,
        ..Default::default()
    });
    let handler = DeleteOrphanMediaCommandHandler::new(
        Arc::new(repo.clone()),
        std::sync::Arc::new(FakeBlobStore::new()),
    );
    assert_eq!(
        handler.handle(DeleteOrphanMediaCommand { id: 1 }).await,
        Err(ApplicationError::InvalidInput("media is claimed"))
    );
}
