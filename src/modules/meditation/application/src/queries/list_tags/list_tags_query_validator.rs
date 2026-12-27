use super::list_tags_query::ListTagsQuery;
use crate::services::name_cursor;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListTagsQueryValidator;

impl ListTagsQueryValidator {
    pub fn validate(&self, query: &ListTagsQuery) -> Result<(), ApplicationError> {
        self.cursor(query).map(|_| ())
    }

    /// The name and id of the last tag already returned.
    pub(crate) fn cursor(
        &self,
        query: &ListTagsQuery,
    ) -> Result<Option<(String, i64)>, ApplicationError> {
        name_cursor(query.after.as_ref())
    }
}

#[cfg(test)]
#[path = "list_tags_query_validator.tests.rs"]
mod tests;
