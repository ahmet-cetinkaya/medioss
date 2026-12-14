use super::*;
use crate::test_support::{FakeRepositories, FixedClock, RepositoryState};
use articles_domain::{Article, ArticleCategory};
use chrono::{Datelike, Duration, NaiveDate, Utc};

/// Three articles whose ids are out of creation order, so a pick by list
/// order (newest first) and a pick by id give different answers.
fn repo_with_three_articles() -> FakeRepositories {
    let base = Utc::now();
    let article = |id: i64, title: &str, hours: i64| {
        Article::new(
            id,
            title,
            "",
            1,
            None,
            "",
            base + Duration::hours(hours),
            base,
        )
        .unwrap()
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

async fn pick(repos: &FakeRepositories, today: NaiveDate) -> Option<Article> {
    let handler = GetDailyArticleQueryHandler::new(
        Arc::new(repos.clone()),
        Arc::new(FixedClock::at_noon_on(today)),
    );
    handler.handle(GetDailyArticleQuery).await.expect("query")
}

#[tokio::test]
async fn the_pick_walks_the_articles_in_id_order_one_per_day() {
    let repos = repo_with_three_articles();
    let titles = [
        pick(&repos, day(738_999)).await.unwrap().title,
        pick(&repos, day(739_000)).await.unwrap().title,
        pick(&repos, day(739_001)).await.unwrap().title,
        pick(&repos, day(739_002)).await.unwrap().title,
    ];
    // 738_999 is a multiple of 3, so that day picks the lowest id.
    assert_eq!(titles, ["First", "Second", "Third", "First"]);
}

#[tokio::test]
async fn repeated_calls_on_one_day_give_the_same_article() {
    let repos = repo_with_three_articles();
    let first = pick(&repos, day(739_100)).await.unwrap();
    let second = pick(&repos, day(739_100)).await.unwrap();
    assert_eq!(first.id, second.id);
}

#[tokio::test]
async fn the_day_comes_from_the_injected_clock_not_the_system_clock() {
    let repos = repo_with_three_articles();
    // A date far from the real today still picks by the clock's day.
    let far_day = NaiveDate::from_ymd_opt(2001, 1, 1).unwrap();
    let expected = ["First", "Second", "Third"][far_day.num_days_from_ce() as usize % 3];
    assert_eq!(pick(&repos, far_day).await.unwrap().title, expected);
}

#[tokio::test]
async fn no_articles_means_no_pick() {
    let repos = FakeRepositories::with_state(RepositoryState::default());
    assert!(pick(&repos, day(739_000)).await.is_none());
}
