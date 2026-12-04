use super::list_tags_query::ListTagsQuery;
use crate::ApplicationError;

/// The query carries no input to check; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListTagsQueryValidator;

impl ListTagsQueryValidator {
    pub fn validate(&self, _query: &ListTagsQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_tags_query_validator.tests.rs"]
mod tests;
