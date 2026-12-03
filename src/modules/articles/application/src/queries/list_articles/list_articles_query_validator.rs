use super::list_articles_query::ListArticlesQuery;
use crate::ApplicationError;

/// Owns all input validation for [`ListArticlesQuery`].
#[derive(Debug, Default, Clone, Copy)]
pub struct ListArticlesQueryValidator;

impl ListArticlesQueryValidator {
    pub fn validate(&self, query: &ListArticlesQuery) -> Result<(), ApplicationError> {
        if let Some(category_id) = query.category_id {
            if category_id <= 0 {
                return Err(ApplicationError::InvalidInput("category id"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_articles_query_validator.tests.rs"]
mod tests;
