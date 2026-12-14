use super::{FavoriteArticleCommand, FavoriteArticleCommandHandler};
use crate::ports::{ArticleFavoriteRepository, CommandHandler};
use crate::test_support::{FakeRepositories, FixedClock, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::Utc;
use kernel::UserId;
use std::sync::Arc;

#[tokio::test]
async fn favorites_an_existing_article() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "News").unwrap()],
        articles: vec![Article::new(5, "Title", "", 1, None, "", Utc::now(), Utc::now()).unwrap()],
        next_category_id: 1,
        next_article_id: 5,
        ..Default::default()
    });
    let handler = FavoriteArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(FixedClock(Utc::now())),
    );
    handler
        .handle(FavoriteArticleCommand {
            user_id: UserId::new(1),
            article_id: 5,
        })
        .await
        .unwrap();
    let ids = repo.ids_for_user(UserId::new(1)).await.unwrap();
    assert!(ids.contains(&5));
}

#[tokio::test]
async fn unknown_article_is_not_found() {
    let repo = FakeRepositories::default();
    let handler = FavoriteArticleCommandHandler::new(
        Arc::new(repo.clone()),
        Arc::new(repo.clone()),
        Arc::new(FixedClock(Utc::now())),
    );
    let res = handler
        .handle(FavoriteArticleCommand {
            user_id: UserId::new(1),
            article_id: 999,
        })
        .await;
    assert_eq!(res, Err(crate::ApplicationError::NotFound));
}
