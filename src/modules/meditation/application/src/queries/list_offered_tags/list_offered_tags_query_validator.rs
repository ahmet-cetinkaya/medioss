use super::list_offered_tags_query::ListOfferedTagsQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListOfferedTagsQueryValidator;

impl ListOfferedTagsQueryValidator {
    pub fn validate(&self, query: &ListOfferedTagsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last tag already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListOfferedTagsQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }
}

#[cfg(test)]
#[path = "list_offered_tags_query_validator.tests.rs"]
mod tests;
