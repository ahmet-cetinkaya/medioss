use super::*;
use crate::test_support::{FakeRepositories, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::{Duration, NaiveDate, Utc};

/// Three articles whose ids are out of creation order, so a pick by list
/// order (newest first) and a pick by id give different answers.
fn repo_with_three_articles() -> FakeRepositories {
    let base = Utc::now();
    let article = |id: i64, title: &str, hours: i64| {
        Article::new(id, title, 1, None, "", base + Duration::hours(hours), base).unwrap()
    };
    FakeRepositories::with_state(RepositoryState {
        categories: vec![ArticleCategory::new(1, "Uyku").unwrap()],
        articles: vec![
            article(30, "Third", 0),
            article(10, "First", 2),
            article(20, "Second", 1),
        ],
        next_category_id: 1,
        next_article_id: 30,
        ..Default::default()
    })
}

fn day(days_from_ce: i32) -> NaiveDate {
    NaiveDate::from_num_days_from_ce_opt(days_from_ce).unwrap()
}

async fn pick(handler: &GetDailyArticleQueryHandler, today: NaiveDate) -> Option<Article> {
    handler
        .handle(GetDailyArticleQuery { today })
        .await
        .expect("query")
}

#[tokio::test]
async fn the_pick_walks_the_articles_in_id_order_one_per_day() {
    let handler = GetDailyArticleQueryHandler::new(Arc::new(repo_with_three_articles()));
    let titles = [
        pick(&handler, day(738_999)).await.unwrap().title,
        pick(&handler, day(739_000)).await.unwrap().title,
        pick(&handler, day(739_001)).await.unwrap().title,
        pick(&handler, day(739_002)).await.unwrap().title,
    ];
    // 738_999 is a multiple of 3, so that day picks the lowest id.
    assert_eq!(titles, ["First", "Second", "Third", "First"]);
}

#[tokio::test]
async fn repeated_calls_on_one_day_give_the_same_article() {
    let handler = GetDailyArticleQueryHandler::new(Arc::new(repo_with_three_articles()));
    let first = pick(&handler, day(739_100)).await.unwrap();
    let second = pick(&handler, day(739_100)).await.unwrap();
    assert_eq!(first.id, second.id);
}

#[tokio::test]
async fn no_articles_means_no_pick() {
    let handler = GetDailyArticleQueryHandler::new(Arc::new(FakeRepositories::with_state(
        RepositoryState::default(),
    )));
    assert!(pick(&handler, day(739_000)).await.is_none());
}
