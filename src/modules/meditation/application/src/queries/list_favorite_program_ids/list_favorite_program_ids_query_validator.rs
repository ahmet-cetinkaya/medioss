use super::list_favorite_program_ids_query::ListFavoriteProgramIdsQuery;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct ListFavoriteProgramIdsQueryValidator;

impl ListFavoriteProgramIdsQueryValidator {
    pub fn validate(&self, _query: &ListFavoriteProgramIdsQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "list_favorite_program_ids_query_validator.tests.rs"]
mod tests;
