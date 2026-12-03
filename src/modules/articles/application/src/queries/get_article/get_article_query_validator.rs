use super::get_article_query::GetArticleQuery;
use crate::ApplicationError;

/// Owns all input validation for [`GetArticleQuery`]: the id must be
/// positive.
#[derive(Debug, Default, Clone, Copy)]
pub struct GetArticleQueryValidator;

impl GetArticleQueryValidator {
    pub fn validate(&self, query: &GetArticleQuery) -> Result<(), ApplicationError> {
        if query.id <= 0 {
            return Err(ApplicationError::InvalidInput("id"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "get_article_query_validator.tests.rs"]
mod tests;
