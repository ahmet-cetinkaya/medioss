use super::list_favorite_programs_query::ListFavoriteProgramsQuery;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListFavoriteProgramsQueryValidator;

impl ListFavoriteProgramsQueryValidator {
    pub fn validate(&self, _query: &ListFavoriteProgramsQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_favorite_programs_query_validator.tests.rs"]
mod tests;
