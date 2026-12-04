use super::delete_tag_command::DeleteTagCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct DeleteTagCommandValidator;

impl DeleteTagCommandValidator {
    pub fn validate(&self, command: &DeleteTagCommand) -> Result<(), ApplicationError> {
        if command.tag_id <= 0 {
            return Err(ApplicationError::InvalidInput("tag id must be positive"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "delete_tag_command_validator.tests.rs"]
mod tests;
