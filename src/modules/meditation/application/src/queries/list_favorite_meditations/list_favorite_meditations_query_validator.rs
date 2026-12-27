use super::list_favorite_meditations_query::ListFavoriteMeditationsQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

/// The query carries no input to check; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListFavoriteMeditationsQueryValidator;

impl ListFavoriteMeditationsQueryValidator {
    pub fn validate(&self, query: &ListFavoriteMeditationsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last favorite already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListFavoriteMeditationsQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }
}

#[cfg(test)]
#[path = "list_favorite_meditations_query_validator.tests.rs"]
mod tests;
