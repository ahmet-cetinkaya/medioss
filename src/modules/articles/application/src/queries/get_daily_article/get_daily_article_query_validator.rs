use super::get_daily_article_query::GetDailyArticleQuery;
use crate::ApplicationError;

/// The query carries no input; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct GetDailyArticleQueryValidator;

impl GetDailyArticleQueryValidator {
    pub fn validate(&self, _query: &GetDailyArticleQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "get_daily_article_query_validator.tests.rs"]
mod tests;
