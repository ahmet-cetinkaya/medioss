use super::unfavorite_article_command::UnfavoriteArticleCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct UnfavoriteArticleCommandValidator;

impl UnfavoriteArticleCommandValidator {
    pub fn validate(&self, _command: &UnfavoriteArticleCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "unfavorite_article_command_validator.tests.rs"]
mod tests;
