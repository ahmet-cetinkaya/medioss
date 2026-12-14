use super::update_article_command::UpdateArticleCommand;
use crate::ApplicationError;
use articles_domain::{embedded_media_ids, valid_body, valid_description, valid_title};

/// Owns all input validation for [`UpdateArticleCommand`].
#[derive(Debug, Default, Clone, Copy)]
pub struct UpdateArticleCommandValidator;

impl UpdateArticleCommandValidator {
    pub fn validate(&self, command: &UpdateArticleCommand) -> Result<(), ApplicationError> {
        valid_title(&command.title).map_err(|_| ApplicationError::InvalidInput("title"))?;
        valid_description(&command.description)
            .map_err(|_| ApplicationError::InvalidInput("description"))?;
        valid_body(&command.body).map_err(|_| ApplicationError::InvalidInput("body"))?;
        Ok(())
    }
}

/// The media ids an update must keep: body embeds plus the cover.
pub fn referenced_media_ids(command: &UpdateArticleCommand) -> Vec<i64> {
    let mut ids = embedded_media_ids(&command.body);
    if let Some(cover) = command.cover_media_id {
        if !ids.contains(&cover) {
            ids.push(cover);
        }
    }
    ids
}

#[cfg(test)]
#[path = "update_article_command_validator.tests.rs"]
mod tests;
