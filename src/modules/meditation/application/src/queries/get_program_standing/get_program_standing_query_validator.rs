use super::get_program_standing_query::GetProgramStandingQuery;
use crate::ApplicationError;

/// The query carries no input to check; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct GetProgramStandingQueryValidator;

impl GetProgramStandingQueryValidator {
    pub fn validate(&self, _query: &GetProgramStandingQuery) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "get_program_standing_query_validator.tests.rs"]
mod tests;
