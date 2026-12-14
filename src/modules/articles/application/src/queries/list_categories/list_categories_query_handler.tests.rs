use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::Utc;
use std::sync::Arc;

#[tokio::test]
async fn lists_categories_with_counts() {
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![
            ArticleCategory::new(1, "Uyku").unwrap(),
            ArticleCategory::new(2, "Nefes").unwrap(),
        ],
        articles: vec![
            Article::new(10, "A", "", 1, None, "", Utc::now(), Utc::now()).unwrap(),
            Article::new(11, "B", "", 1, None, "", Utc::now(), Utc::now()).unwrap(),
        ],
        next_category_id: 2,
        next_article_id: 11,
        ..Default::default()
    });
    let handler = ListCategoriesQueryHandler::new(Arc::new(repo.clone()));
    let list = handler.handle(ListCategoriesQuery).await.unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].article_count, 2);
    assert_eq!(list[1].article_count, 0);
}
