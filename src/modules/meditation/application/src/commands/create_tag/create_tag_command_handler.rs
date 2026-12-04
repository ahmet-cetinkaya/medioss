use std::sync::Arc;

use super::create_tag_command::CreateTagCommand;
use super::create_tag_command_validator::CreateTagCommandValidator;
use crate::ports::{CommandHandler, Tag, TagRepository, TagWriteError};
use crate::ApplicationError;

pub struct CreateTagCommandHandler {
    tags: Arc<dyn TagRepository>,
    validator: CreateTagCommandValidator,
}

impl CreateTagCommandHandler {
    pub fn new(tags: Arc<dyn TagRepository>) -> Self {
        Self {
            tags,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<CreateTagCommand> for CreateTagCommandHandler {
    type Output = Tag;

    async fn handle(&self, command: CreateTagCommand) -> Result<Tag, ApplicationError> {
        let name = self.validator.validate(&command)?;
        self.tags
            .insert(name.as_str().to_owned(), name.folded())
            .await
            .map_err(|error| match error {
                TagWriteError::Duplicate => ApplicationError::DuplicateTag,
                TagWriteError::Repository(message) => ApplicationError::Repository(message),
            })
    }
}

#[cfg(test)]
#[path = "create_tag_command_handler.tests.rs"]
mod tests;
