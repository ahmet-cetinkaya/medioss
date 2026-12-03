use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::ArticleMedia;
use chrono::Utc;

fn repository_with(kind: MediaKind) -> FakeRepositories {
    let medium = ArticleMedia::new(
        1,
        None,
        kind,
        "articles/blob-1",
        "image/webp",
        10,
        Utc::now(),
    )
    .unwrap();
    FakeRepositories::with_state(RepositoryState {
        media: vec![medium],
        next_media_id: 1,
        ..Default::default()
    })
}

#[tokio::test]
async fn no_cover_and_an_image_cover_pass() {
    let repo = repository_with(MediaKind::Image);
    assert!(ensure_cover_image(&repo, None).await.is_ok());
    assert!(ensure_cover_image(&repo, Some(1)).await.is_ok());
}

#[tokio::test]
async fn an_unknown_cover_is_left_to_the_media_claim() {
    let repo = repository_with(MediaKind::Image);
    assert!(ensure_cover_image(&repo, Some(99)).await.is_ok());
}

#[tokio::test]
async fn audio_and_video_covers_are_refused() {
    for kind in [MediaKind::Audio, MediaKind::Video] {
        let repo = repository_with(kind);
        assert!(matches!(
            ensure_cover_image(&repo, Some(1)).await,
            Err(ApplicationError::InvalidInput("cover"))
        ));
    }
}
