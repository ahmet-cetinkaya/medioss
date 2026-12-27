use super::list_categories_query::ListCategoriesQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListCategoriesQueryValidator;

impl ListCategoriesQueryValidator {
    pub fn validate(&self, query: &ListCategoriesQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last category already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListCategoriesQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }
}

#[cfg(test)]
#[path = "list_categories_query_validator.tests.rs"]
mod tests;
