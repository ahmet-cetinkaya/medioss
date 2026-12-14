use super::{UnfavoriteArticleCommand, UnfavoriteArticleCommandHandler};
use crate::ports::{ArticleFavoriteRepository, CommandHandler};
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::Utc;
use kernel::UserId;
use std::sync::Arc;

#[tokio::test]
async fn unfavorites_an_existing_article() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "News").unwrap()],
        articles: vec![Article::new(5, "Title", "", 1, None, "", Utc::now(), Utc::now()).unwrap()],
        next_category_id: 1,
        next_article_id: 5,
        ..Default::default()
    });
    repo.add(UserId::new(1), 5, Utc::now()).await.unwrap();
    let handler =
        UnfavoriteArticleCommandHandler::new(Arc::new(repo.clone()), Arc::new(repo.clone()));
    handler
        .handle(UnfavoriteArticleCommand {
            user_id: UserId::new(1),
            article_id: 5,
        })
        .await
        .unwrap();
    let ids = repo.ids_for_user(UserId::new(1)).await.unwrap();
    assert!(!ids.contains(&5));
}

#[tokio::test]
async fn unknown_article_is_not_found() {
    let repo = FakeRepositories::default();
    let handler =
        UnfavoriteArticleCommandHandler::new(Arc::new(repo.clone()), Arc::new(repo.clone()));
    let res = handler
        .handle(UnfavoriteArticleCommand {
            user_id: UserId::new(1),
            article_id: 999,
        })
        .await;
    assert_eq!(res, Err(crate::ApplicationError::NotFound));
}
