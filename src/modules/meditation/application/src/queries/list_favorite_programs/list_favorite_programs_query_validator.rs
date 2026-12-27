use super::list_favorite_programs_query::ListFavoriteProgramsQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListFavoriteProgramsQueryValidator;

impl ListFavoriteProgramsQueryValidator {
    pub fn validate(&self, query: &ListFavoriteProgramsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last favorite already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListFavoriteProgramsQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }
}

#[cfg(test)]
#[path = "list_favorite_programs_query_validator.tests.rs"]
mod tests;
