use super::list_articles_query::ListArticlesQuery;
use crate::ApplicationError;
use articles_domain::MAX_TITLE_LENGTH;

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
        // The search matches titles, so no title is longer than a useful search.
        let search_length = query
            .search
            .as_deref()
            .map_or(0, |s| s.trim().chars().count());
        if search_length > MAX_TITLE_LENGTH {
            return Err(ApplicationError::InvalidInput("search"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_articles_query_validator.tests.rs"]
mod tests;
