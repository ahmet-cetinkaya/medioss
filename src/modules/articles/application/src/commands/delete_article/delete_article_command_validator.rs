use super::delete_article_command::DeleteArticleCommand;
use crate::ApplicationError;

/// Owns all input validation for [`DeleteArticleCommand`]. The id must be positive.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeleteArticleCommandValidator;

impl DeleteArticleCommandValidator {
    pub fn validate(&self, command: &DeleteArticleCommand) -> Result<(), ApplicationError> {
        if command.id <= 0 {
            return Err(ApplicationError::InvalidInput("id"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "delete_article_command_validator.tests.rs"]
mod tests;
