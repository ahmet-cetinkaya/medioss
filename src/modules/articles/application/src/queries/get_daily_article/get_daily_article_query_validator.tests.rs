use super::super::get_daily_article_query::GetDailyArticleQuery;
use super::GetDailyArticleQueryValidator;
use chrono::NaiveDate;

#[test]
fn accepts_any_day() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
    assert!(GetDailyArticleQueryValidator
        .validate(&GetDailyArticleQuery { today })
        .is_ok());
}
