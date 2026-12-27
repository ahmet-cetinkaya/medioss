use super::list_library_query::ListLibraryQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListLibraryQueryValidator;

impl ListLibraryQueryValidator {
    /// Any search text is acceptable; a blank one just means "no filter".
    pub fn validate(&self, query: &ListLibraryQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last meditation already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListLibraryQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }

    /// The search text to filter by, or `None` when it is absent or blank.
    pub fn non_blank_search<'a>(&self, query: &'a ListLibraryQuery) -> Option<&'a str> {
        query
            .query
            .as_deref()
            .filter(|text| !text.trim().is_empty())
    }
}

#[cfg(test)]
#[path = "list_library_query_validator.tests.rs"]
mod tests;
