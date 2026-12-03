use super::rename_category_command::RenameCategoryCommand;
use crate::ApplicationError;
use articles_domain::valid_category_name;

/// Owns all input validation for [`RenameCategoryCommand`].
#[derive(Debug, Default, Clone, Copy)]
pub struct RenameCategoryCommandValidator;

impl RenameCategoryCommandValidator {
    pub fn validate(&self, command: &RenameCategoryCommand) -> Result<(), ApplicationError> {
        valid_category_name(&command.name)
            .map_err(|_| ApplicationError::InvalidInput("category name"))?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "rename_category_command_validator.tests.rs"]
mod tests;
