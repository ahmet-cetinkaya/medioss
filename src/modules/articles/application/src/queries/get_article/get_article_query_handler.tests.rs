use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory, ArticleMedia, MediaKind};
use chrono::{Duration, Utc};
use std::sync::Arc;

#[tokio::test]
async fn detail_merges_body_media_cover_and_reports_broken() {
    let base = Utc::now();
    let repo = FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        articles: vec![Article::new(
            5,
            "T",
            "",
            1,
            Some(2),
            "![](media://1) ![](media://9)",
            base,
            base,
        )
        .unwrap()],
        media: vec![
            ArticleMedia::new(
                1,
                Some(5),
                MediaKind::Audio,
                "articles/a.ogg",
                "audio/ogg",
                10,
                base - Duration::hours(1),
            )
            .unwrap(),
            ArticleMedia::new(
                2,
                Some(5),
                MediaKind::Image,
                "articles/c.webp",
                "image/webp",
                10,
                base - Duration::hours(1),
            )
            .unwrap(),
        ],
        next_category_id: 1,
        next_article_id: 5,
        next_media_id: 2,
    });
    let handler = GetArticleQueryHandler::new(Arc::new(repo.clone()), Arc::new(repo.clone()));
    let detail = handler.handle(GetArticleQuery { id: 5 }).await.unwrap();
    assert_eq!(
        detail.media.iter().map(|m| m.id).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(detail.broken_media_ids, vec![9]);
}

#[tokio::test]
async fn missing_article_is_not_found() {
    let repo = FakeRepositories::default();
    let handler = GetArticleQueryHandler::new(Arc::new(repo.clone()), Arc::new(repo.clone()));
    assert_eq!(
        handler.handle(GetArticleQuery { id: 1 }).await,
        Err(ApplicationError::NotFound)
    );
}
