use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::Utc;
use std::sync::Arc;

#[tokio::test]
async fn deletes_empty_category() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        next_category_id: 1,
        ..Default::default()
    });
    let handler = DeleteCategoryCommandHandler::new(Arc::new(repo.clone()));
    handler
        .handle(DeleteCategoryCommand { id: 1 })
        .await
        .unwrap();
    assert!(repo.state.lock().unwrap().categories.is_empty());
}

#[tokio::test]
async fn category_with_articles_is_refused() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        articles: vec![
            Article::new(10, "Başlık", "", 1, None, "metin", Utc::now(), Utc::now()).unwrap(),
        ],
        next_category_id: 1,
        next_article_id: 10,
        ..Default::default()
    });
    let handler = DeleteCategoryCommandHandler::new(Arc::new(repo.clone()));
    assert_eq!(
        handler.handle(DeleteCategoryCommand { id: 1 }).await,
        Err(ApplicationError::CategoryInUse)
    );
}

#[tokio::test]
async fn missing_category_is_not_found() {
    let handler = DeleteCategoryCommandHandler::new(Arc::new(FakeRepositories::default()));
    assert_eq!(
        handler.handle(DeleteCategoryCommand { id: 5 }).await,
        Err(ApplicationError::NotFound)
    );
}
