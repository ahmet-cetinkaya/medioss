use super::create_category_command::CreateCategoryCommand;
use crate::ApplicationError;
use articles_domain::valid_category_name;

/// Owns all input validation for [`CreateCategoryCommand`].
#[derive(Debug, Default, Clone, Copy)]
pub struct CreateCategoryCommandValidator;

impl CreateCategoryCommandValidator {
    pub fn validate(&self, command: &CreateCategoryCommand) -> Result<(), ApplicationError> {
        valid_category_name(&command.name)
            .map_err(|_| ApplicationError::InvalidInput("category name"))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "create_category_command_validator.tests.rs"]
mod tests;
