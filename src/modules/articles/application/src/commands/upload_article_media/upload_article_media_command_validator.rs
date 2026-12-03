use super::upload_article_media_command::UploadArticleMediaCommand;
use crate::ApplicationError;

/// Owns all input validation for [`UploadArticleMediaCommand`].
#[derive(Debug, Default, Clone, Copy)]
pub struct UploadArticleMediaCommandValidator;

impl UploadArticleMediaCommandValidator {
    pub fn validate(&self, command: &UploadArticleMediaCommand) -> Result<(), ApplicationError> {
        if command.staged.size_bytes == 0 {
            return Err(ApplicationError::InvalidInput("empty upload"));
        }
        if command.sniff_bytes.is_empty() {
            return Err(ApplicationError::InvalidInput("sniff window"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "upload_article_media_command_validator.tests.rs"]
mod tests;
