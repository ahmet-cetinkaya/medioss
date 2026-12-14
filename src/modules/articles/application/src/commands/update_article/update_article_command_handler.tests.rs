use super::*;
use crate::test_support::{FakeBlobStore, FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory, ArticleMedia, MediaKind};
use chrono::{Duration, Utc};
use std::sync::Arc;

fn media_row(id: i64, owner: Option<i64>) -> ArticleMedia {
    ArticleMedia::new(
        id,
        owner,
        MediaKind::Image,
        &format!("articles/blob-{id}.webp"),
        "image/webp",
        10,
        Utc::now() - Duration::hours(1),
    )
    .unwrap()
}

fn setup() -> (
    FakeRepositories,
    UpdateArticleCommandHandler,
    Arc<FakeBlobStore>,
) {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        articles: vec![Article::new(
            5,
            "Eski",
            "",
            1,
            Some(1),
            "![](media://1)",
            Utc::now(),
            Utc::now(),
        )
        .unwrap()],
        media: vec![media_row(1, Some(5)), media_row(2, None)],
        next_category_id: 1,
        next_article_id: 5,
        next_media_id: 2,
    });
    let blobs = Arc::new(FakeBlobStore::new());
    let handler = UpdateArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        blobs.clone(),
    );
    (repo, handler, blobs)
}

#[tokio::test]
async fn removed_embed_is_deleted_kept_media_survives() {
    let (repo, handler, _) = setup();
    let updated = handler
        .handle(UpdateArticleCommand {
            id: 5,
            title: "Yeni".into(),
            description: "New summary".into(),
            category_id: 1,
            cover_media_id: Some(2),
            body: String::new(),
        })
        .await
        .unwrap();
    assert_eq!(updated.title, "Yeni");
    assert_eq!(updated.description, "New summary");
    let state = repo.state.lock().unwrap();
    // Old cover (1) fell out of the referenced set and was deleted; new cover (2) claimed.
    assert!(state
        .media
        .iter()
        .any(|m| m.id == 2 && m.article_id == Some(5)));
    assert!(!state.media.iter().any(|m| m.id == 1));
}

#[tokio::test]
async fn foreign_media_is_refused_and_article_untouched() {
    let (repo, handler, _) = setup();
    repo.state.lock().unwrap().media[1].article_id = Some(900);
    let result = handler
        .handle(UpdateArticleCommand {
            id: 5,
            title: "Yeni".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: Some(2),
            body: String::new(),
        })
        .await;
    assert_eq!(result, Err(ApplicationError::MediaClaimedByOther));
    let state = repo.state.lock().unwrap();
    assert_eq!(state.articles[0].title, "Eski");
}

#[tokio::test]
async fn missing_article_is_not_found() {
    let (_, handler, _) = setup();
    assert_eq!(
        handler
            .handle(UpdateArticleCommand {
                id: 99,
                title: "Yeni".into(),
                description: "".into(),
                category_id: 1,
                cover_media_id: None,
                body: String::new(),
            })
            .await,
        Err(ApplicationError::NotFound)
    );
}

#[tokio::test]
async fn removing_every_reference_deletes_the_media_row_and_its_file() {
    let (repo, handler, blobs) = setup();
    blobs
        .blobs
        .lock()
        .unwrap()
        .insert("articles/blob-1.webp".into(), vec![0]);
    handler
        .handle(UpdateArticleCommand {
            id: 5,
            title: "Yeni".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: String::new(),
        })
        .await
        .unwrap();
    assert!(!repo.state.lock().unwrap().media.iter().any(|m| m.id == 1));
    assert_eq!(
        *blobs.deleted.lock().unwrap(),
        vec!["articles/blob-1.webp".to_string()]
    );
}

#[tokio::test]
async fn a_cover_that_is_not_an_image_is_refused() {
    let (repo, handler, _) = setup();
    repo.state.lock().unwrap().media[1].kind = MediaKind::Audio;
    let result = handler
        .handle(UpdateArticleCommand {
            id: 5,
            title: "Yeni".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: Some(2),
            body: String::new(),
        })
        .await;
    assert!(matches!(
        result,
        Err(ApplicationError::InvalidInput("cover"))
    ));
    assert_eq!(repo.state.lock().unwrap().articles[0].title, "Eski");
}
