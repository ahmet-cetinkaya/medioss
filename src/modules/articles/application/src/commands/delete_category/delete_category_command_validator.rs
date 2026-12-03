use super::delete_category_command::DeleteCategoryCommand;
use crate::ApplicationError;

/// Owns all input validation for [`DeleteCategoryCommand`]. The id must be positive.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeleteCategoryCommandValidator;

impl DeleteCategoryCommandValidator {
    pub fn validate(&self, command: &DeleteCategoryCommand) -> Result<(), ApplicationError> {
        if command.id <= 0 {
            return Err(ApplicationError::InvalidInput("id"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "delete_category_command_validator.tests.rs"]
mod tests;
