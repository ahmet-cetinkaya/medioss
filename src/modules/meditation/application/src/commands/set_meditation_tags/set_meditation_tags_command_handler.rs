use std::sync::Arc;

use super::set_meditation_tags_command::SetMeditationTagsCommand;
use super::set_meditation_tags_command_validator::SetMeditationTagsCommandValidator;
use crate::ports::{CommandHandler, MeditationRepository, TagRepository};
use crate::services::ensure_meditation_exists;
use crate::ApplicationError;

pub struct SetMeditationTagsCommandHandler {
    meditations: Arc<dyn MeditationRepository>,
    tags: Arc<dyn TagRepository>,
    validator: SetMeditationTagsCommandValidator,
}

impl SetMeditationTagsCommandHandler {
    pub fn new(meditations: Arc<dyn MeditationRepository>, tags: Arc<dyn TagRepository>) -> Self {
        Self {
            meditations,
            tags,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<SetMeditationTagsCommand> for SetMeditationTagsCommandHandler {
    type Output = ();

    async fn handle(&self, command: SetMeditationTagsCommand) -> Result<(), ApplicationError> {
        let tag_ids = self.validator.validate(&command)?;
        ensure_meditation_exists(self.meditations.as_ref(), command.meditation_id).await?;
        for tag_id in &tag_ids {
            let found = self
                .tags
                .find_by_id(*tag_id)
                .await
                .map_err(ApplicationError::Repository)?;
            if found.is_none() {
                return Err(ApplicationError::InvalidInput("tag does not exist"));
            }
        }
        self.tags
            .set_for_meditation(command.meditation_id, &tag_ids)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "set_meditation_tags_command_handler.tests.rs"]
mod tests;
