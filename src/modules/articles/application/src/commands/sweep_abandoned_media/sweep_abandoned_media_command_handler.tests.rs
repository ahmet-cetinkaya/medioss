use super::*;
use crate::test_support::{FakeBlobStore, FakeRepositories, RepositoryState};
use articles_domain::{ArticleMedia, MediaKind};
use chrono::{Duration, Utc};
use std::sync::Arc;

fn medium(id: i64, owner: Option<i64>, age: chrono::Duration) -> ArticleMedia {
    ArticleMedia::new(
        id,
        owner,
        MediaKind::Video,
        &format!("articles/blob-{id}.mp4"),
        "video/mp4",
        100,
        Utc::now() - age,
    )
    .unwrap()
}

#[tokio::test]
async fn sweeps_only_old_unclaimed_media() {
    let repo = FakeRepositories::with_state(RepositoryState {
        media: vec![
            medium(1, None, Duration::hours(30)), // old, unclaimed -> swept
            medium(2, None, Duration::hours(1)),  // fresh upload -> kept
            medium(3, Some(7), Duration::hours(30)), // claimed -> kept
        ],
        next_media_id: 3,
        ..Default::default()
    });
    let blobs = std::sync::Arc::new(FakeBlobStore::new());
    let handler = SweepAbandonedMediaCommandHandler::new(Arc::new(repo.clone()), blobs.clone());
    let swept = handler
        .handle(SweepAbandonedMediaCommand {
            before: Utc::now() - Duration::hours(24),
        })
        .await
        .unwrap();
    assert_eq!(swept, 1);
    let state = repo.state.lock().unwrap();
    let ids: Vec<i64> = state.media.iter().map(|m| m.id).collect();
    assert_eq!(ids, vec![2, 3]);
    assert_eq!(
        blobs.deleted.lock().unwrap().as_slice(),
        ["articles/blob-1.mp4"]
    );
}
