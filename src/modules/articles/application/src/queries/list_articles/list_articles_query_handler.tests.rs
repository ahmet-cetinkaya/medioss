use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::{Duration, Utc};
use std::sync::Arc;

fn repo_with_articles() -> FakeRepositories {
    let base = Utc::now();
    FakeRepositories::with_state(RepositoryState {
        categories: vec![
            ArticleCategory::new(1, "Uyku").unwrap(),
            ArticleCategory::new(2, "Nefes").unwrap(),
        ],
        articles: vec![
            Article::new(10, "Sleep basics", 1, None, "", base, base).unwrap(),
            Article::new(
                11,
                "Breathing primer",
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

#[tokio::test]
async fn newest_first_and_category_filter() {
    let handler = ListArticlesQueryHandler::new(Arc::new(repo_with_articles()));
    let all = handler.handle(ListArticlesQuery::default()).await.unwrap();
    assert_eq!(all[0].title, "Breathing primer");
    let one = handler
        .handle(ListArticlesQuery {
            category_id: Some(1),
            search: None,
        })
        .await
        .unwrap();
    assert_eq!(one.len(), 1);
    assert_eq!(one[0].title, "Sleep basics");
}

#[tokio::test]
async fn search_matches_ascii_case_insensitively() {
    let handler = ListArticlesQueryHandler::new(Arc::new(repo_with_articles()));
    let hits = handler
        .handle(ListArticlesQuery {
            category_id: None,
            search: Some("SLEEP".into()),
        })
        .await
        .unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].title, "Sleep basics");
    let none = handler
        .handle(ListArticlesQuery {
            category_id: None,
            search: Some("yok".into()),
        })
        .await
        .unwrap();
    assert!(none.is_empty());
}
