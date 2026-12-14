use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{ArticleCategory, ArticleMedia, MediaKind};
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

fn setup() -> (FakeRepositories, CreateArticleCommandHandler) {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        media: vec![media_row(1, None), media_row(2, None)],
        next_category_id: 1,
        next_media_id: 2,
        ..Default::default()
    });
    let handler = CreateArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
    );
    (repo, handler)
}

#[tokio::test]
async fn create_claims_body_and_cover_media() {
    let (repo, handler) = setup();
    let article = handler
        .handle(CreateArticleCommand {
            title: "Karışık".into(),
            description: "A summary".into(),
            category_id: 1,
            cover_media_id: Some(2),
            body: "![](media://1)".into(),
        })
        .await
        .unwrap();
    assert_eq!(article.description, "A summary");
    let state = repo.state.lock().unwrap();
    assert!(state.media.iter().all(|m| m.article_id == Some(article.id)));
}

#[tokio::test]
async fn foreign_media_reference_is_refused_and_article_rolled_back() {
    let (repo, handler) = setup();
    // Media 2 already belongs to another article.
    repo.state.lock().unwrap().media[1].article_id = Some(900);
    let result = handler
        .handle(CreateArticleCommand {
            title: "Kopya".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: Some(2),
            body: String::new(),
        })
        .await;
    assert_eq!(result, Err(ApplicationError::MediaClaimedByOther));
    assert!(repo.state.lock().unwrap().articles.is_empty());
}

#[tokio::test]
async fn unknown_category_is_not_found() {
    let (_, handler) = setup();
    assert_eq!(
        handler
            .handle(CreateArticleCommand {
                title: "T".into(),
                description: "".into(),
                category_id: 42,
                cover_media_id: None,
                body: String::new(),
            })
            .await,
        Err(ApplicationError::NotFound)
    );
}

#[tokio::test]
async fn empty_and_media_only_bodies_are_accepted() {
    let (repo, handler) = setup();
    handler
        .handle(CreateArticleCommand {
            title: "Boş".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: String::new(),
        })
        .await
        .unwrap();
    handler
        .handle(CreateArticleCommand {
            title: "Sadece medya".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: "![](media://1)".into(),
        })
        .await
        .unwrap();
    assert_eq!(repo.state.lock().unwrap().articles.len(), 2);
}
