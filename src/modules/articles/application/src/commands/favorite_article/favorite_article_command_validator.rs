use super::favorite_article_command::FavoriteArticleCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct FavoriteArticleCommandValidator;

impl FavoriteArticleCommandValidator {
    pub fn validate(&self, _command: &FavoriteArticleCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "favorite_article_command_validator.tests.rs"]
mod tests;
