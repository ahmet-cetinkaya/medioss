use super::GetDailyArticleQuery;
use chrono::{Duration, Utc};

#[test]
fn for_today_is_the_current_utc_day() {
    let before = Utc::now().date_naive();
    let today = GetDailyArticleQuery::for_today().today;
    let after = Utc::now().date_naive();
    // A run across midnight may see either day, never another one.
    assert!(today == before || today == after);
    assert!(after - before <= Duration::days(1));
}
