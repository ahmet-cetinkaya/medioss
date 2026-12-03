use std::sync::Arc;

use super::sweep_abandoned_media_command::SweepAbandonedMediaCommand;
use super::sweep_abandoned_media_command_validator::SweepAbandonedMediaCommandValidator;
use crate::ports::{BlobStore, CommandHandler, MediaRepository};
use crate::ApplicationError;

pub struct SweepAbandonedMediaCommandHandler {
    media: Arc<dyn MediaRepository>,
    blobs: Arc<dyn BlobStore>,
    validator: SweepAbandonedMediaCommandValidator,
}

impl SweepAbandonedMediaCommandHandler {
    pub fn new(media: Arc<dyn MediaRepository>, blobs: Arc<dyn BlobStore>) -> Self {
        Self {
            media,
            blobs,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<SweepAbandonedMediaCommand> for SweepAbandonedMediaCommandHandler {
    type Output = usize;

    async fn handle(
        &self,
        command: SweepAbandonedMediaCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        let abandoned = self
            .media
            .unclaimed_before(command.before)
            .await
            .map_err(ApplicationError::Repository)?;
        let mut swept = 0;
        for medium in abandoned {
            let still_unclaimed = self
                .media
                .delete_unclaimed(medium.id)
                .await
                .map_err(ApplicationError::Repository)?;
            if !still_unclaimed {
                continue;
            }
            self.blobs
                .delete(&medium.storage_key)
                .await
                .map_err(ApplicationError::Storage)?;
            swept += 1;
        }
        Ok(swept)
    }
}

#[cfg(test)]
#[path = "sweep_abandoned_media_command_handler.tests.rs"]
mod tests;
