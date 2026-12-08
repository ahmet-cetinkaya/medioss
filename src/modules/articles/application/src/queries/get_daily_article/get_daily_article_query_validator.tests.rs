use super::super::get_daily_article_query::GetDailyArticleQuery;
use super::GetDailyArticleQueryValidator;

#[test]
fn accepts_the_empty_query() {
    assert!(GetDailyArticleQueryValidator
        .validate(&GetDailyArticleQuery)
        .is_ok());
}
