use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::{Duration, Utc};
use kernel::UserId;
use std::sync::Arc;

fn repo_with_articles() -> FakeRepositories {
    let base = Utc::now();
    FakeRepositories::with_state(RepositoryState {
        categories: vec![
            ArticleCategory::new(1, "Uyku").unwrap(),
            ArticleCategory::new(2, "Nefes").unwrap(),
        ],
        articles: vec![
            Article::new(10, "Sleep basics", "", 1, None, "", base, base).unwrap(),
            Article::new(
                11,
                "Breathing primer",
                "",
                2,
                None,
                "",
                base + Duration::hours(1),
                base,
            )
            .unwrap(),
        ],
        next_category_id: 2,
        next_article_id: 11,
        ..Default::default()
    })
}

fn handler_over(repo: FakeRepositories) -> ListArticlesQueryHandler {
    ListArticlesQueryHandler::new(Arc::new(repo.clone()), Arc::new(repo))
}

#[tokio::test]
async fn newest_first_and_category_filter() {
    let handler = handler_over(repo_with_articles());
    let all = handler.handle(ListArticlesQuery::default()).await.unwrap();
    assert_eq!(all[0].title, "Breathing primer");
    let one = handler
        .handle(ListArticlesQuery {
            category_id: Some(1),
            search: None,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].title, "Sleep basics");
}

#[tokio::test]
async fn search_matches_ascii_case_insensitively() {
    let handler = handler_over(repo_with_articles());
    let hits = handler
        .handle(ListArticlesQuery {
            category_id: None,
            search: Some("SLEEP".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Sleep basics");
    let none = handler
        .handle(ListArticlesQuery {
            category_id: None,
            search: Some("yok".into()),
            ..Default::default()
        })
        .await
        .unwrap();
    assert!(none.is_empty());
}

#[tokio::test]
async fn favorites_of_lists_only_that_users_favorites() {
    let repo = repo_with_articles();
    repo.add(UserId::new(1), 10, Utc::now()).await.unwrap();
    let handler = handler_over(repo);
    let favs = handler
        .handle(ListArticlesQuery {
            category_id: None,
            search: None,
            favorites_of: Some(UserId::new(1)),
        })
        .await
        .unwrap();
    assert_eq!(favs.len(), 1);
    assert_eq!(favs[0].id, 10);
}
