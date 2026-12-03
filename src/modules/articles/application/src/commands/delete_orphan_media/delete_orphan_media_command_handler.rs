use std::sync::Arc;

use super::delete_orphan_media_command::DeleteOrphanMediaCommand;
use super::delete_orphan_media_command_validator::DeleteOrphanMediaCommandValidator;
use crate::ports::{BlobStore, CommandHandler, MediaRepository};
use crate::ApplicationError;

pub struct DeleteOrphanMediaCommandHandler {
    media: Arc<dyn MediaRepository>,
    blobs: Arc<dyn BlobStore>,
    validator: DeleteOrphanMediaCommandValidator,
}

impl DeleteOrphanMediaCommandHandler {
    pub fn new(media: Arc<dyn MediaRepository>, blobs: Arc<dyn BlobStore>) -> Self {
        Self {
            media,
            blobs,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<DeleteOrphanMediaCommand> for DeleteOrphanMediaCommandHandler {
    type Output = ();

    async fn handle(
        &self,
        command: DeleteOrphanMediaCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        let Some(medium) = self
            .media
            .find(command.id)
            .await
            .map_err(ApplicationError::Repository)?
        else {
            return Err(ApplicationError::NotFound);
        };
        if medium.article_id.is_some() {
            return Err(ApplicationError::InvalidInput("media is claimed"));
        }
        let deleted = self
            .media
            .delete_unclaimed(command.id)
            .await
            .map_err(ApplicationError::Repository)?;
        if !deleted {
            return Err(ApplicationError::InvalidInput("media is claimed"));
        }
        self.blobs
            .delete(&medium.storage_key)
            .await
            .map_err(ApplicationError::Storage)
    }
}

#[cfg(test)]
#[path = "delete_orphan_media_command_handler.tests.rs"]
mod tests;
