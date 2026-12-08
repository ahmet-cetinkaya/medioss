use chrono::{NaiveDate, Utc};

/// Today's article pick: the same article for everyone all day, picked by
/// the same day rule as the daily meditation suggestion.
#[derive(Debug, Clone, Copy)]
pub struct GetDailyArticleQuery {
    pub today: NaiveDate,
}

impl GetDailyArticleQuery {
    /// The query for the current UTC day, the day the meditation pick uses.
    pub fn for_today() -> Self {
        Self {
            today: Utc::now().date_naive(),
        }
    }
}

#[cfg(test)]
#[path = "get_daily_article_query.tests.rs"]
mod tests;
