use super::list_offered_tags_query::ListOfferedTagsQuery;
use crate::ApplicationError;

/// The query carries no input to check; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListOfferedTagsQueryValidator;

impl ListOfferedTagsQueryValidator {
    pub fn validate(&self, _query: &ListOfferedTagsQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_offered_tags_query_validator.tests.rs"]
mod tests;
