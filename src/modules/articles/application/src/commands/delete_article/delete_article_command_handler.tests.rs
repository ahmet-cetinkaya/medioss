use super::*;
use crate::ports::ArticleFavoriteRepository;
use crate::test_support::{FakeBlobStore, FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory, ArticleMedia, MediaKind};
use chrono::{Duration, Utc};
use kernel::UserId;
use std::sync::Arc;

#[tokio::test]
async fn delete_removes_article_rows_and_blobs() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        articles: vec![Article::new(
            5,
            "T",
            "",
            1,
            Some(1),
            "![](media://1)",
            Utc::now(),
            Utc::now(),
        )
        .unwrap()],
        media: vec![ArticleMedia::new(
            1,
            Some(5),
            MediaKind::Image,
            "articles/blob-1.webp",
            "image/webp",
            10,
            Utc::now() - Duration::hours(1),
        )
        .unwrap()],
        next_category_id: 1,
        next_article_id: 5,
        next_media_id: 1,
    });
    repo.add(UserId::new(1), 5, Utc::now()).await.unwrap();
    let blobs = std::sync::Arc::new(FakeBlobStore::new());
    blobs
        .blobs
        .lock()
        .unwrap()
        .insert("articles/blob-1.webp".into(), vec![1, 2, 3]);
    let handler = DeleteArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        blobs.clone(),
    );
    handler
        .handle(DeleteArticleCommand { id: 5 })
        .await
        .unwrap();
    assert!(repo.state.lock().unwrap().articles.is_empty());
    assert!(repo.state.lock().unwrap().media.is_empty());
    assert!(repo.ids_for_user(UserId::new(1)).await.unwrap().is_empty());
    assert_eq!(
        blobs.deleted.lock().unwrap().as_slice(),
        ["articles/blob-1.webp"]
    );
}

#[tokio::test]
async fn missing_article_is_not_found() {
    let repo = FakeRepositories::default();
    let handler = DeleteArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        std::sync::Arc::new(FakeBlobStore::new()),
    );
    assert_eq!(
        handler.handle(DeleteArticleCommand { id: 3 }).await,
        Err(ApplicationError::NotFound)
    );
}
