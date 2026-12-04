use std::sync::Arc;

use super::rename_tag_command::RenameTagCommand;
use super::rename_tag_command_validator::RenameTagCommandValidator;
use crate::ports::{CommandHandler, TagRepository, TagWriteError};
use crate::ApplicationError;

pub struct RenameTagCommandHandler {
    tags: Arc<dyn TagRepository>,
    validator: RenameTagCommandValidator,
}

impl RenameTagCommandHandler {
    pub fn new(tags: Arc<dyn TagRepository>) -> Self {
        Self {
            tags,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<RenameTagCommand> for RenameTagCommandHandler {
    type Output = ();

    async fn handle(&self, command: RenameTagCommand) -> Result<(), ApplicationError> {
        let name = self.validator.validate(&command)?;
        let renamed = self
            .tags
            .rename(command.tag_id, name.as_str().to_owned(), name.folded())
            .await
            .map_err(|error| match error {
                TagWriteError::Duplicate => ApplicationError::DuplicateTag,
                TagWriteError::Repository(message) => ApplicationError::Repository(message),
            })?;
        if renamed {
            Ok(())
        } else {
            Err(ApplicationError::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "rename_tag_command_handler.tests.rs"]
mod tests;
