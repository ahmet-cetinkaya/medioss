use std::sync::Arc;

use super::delete_tag_command::DeleteTagCommand;
use super::delete_tag_command_validator::DeleteTagCommandValidator;
use crate::ports::{CommandHandler, TagRepository};
use crate::ApplicationError;

pub struct DeleteTagCommandHandler {
    tags: Arc<dyn TagRepository>,
    validator: DeleteTagCommandValidator,
}

impl DeleteTagCommandHandler {
    pub fn new(tags: Arc<dyn TagRepository>) -> Self {
        Self {
            tags,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<DeleteTagCommand> for DeleteTagCommandHandler {
    type Output = ();

    async fn handle(&self, command: DeleteTagCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        let deleted = self
            .tags
            .delete(command.tag_id)
            .await
            .map_err(ApplicationError::Repository)?;
        if deleted {
            Ok(())
        } else {
            Err(ApplicationError::NotFound)
        }
    }
}

#[cfg(test)]
#[path = "delete_tag_command_handler.tests.rs"]
mod tests;
