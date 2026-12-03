use super::delete_orphan_media_command::DeleteOrphanMediaCommand;
use crate::ApplicationError;

/// Owns all input validation for [`DeleteOrphanMediaCommand`]: the id must
/// be positive.
#[derive(Debug, Default, Clone, Copy)]
pub struct DeleteOrphanMediaCommandValidator;

impl DeleteOrphanMediaCommandValidator {
    pub fn validate(&self, command: &DeleteOrphanMediaCommand) -> Result<(), ApplicationError> {
        if command.id <= 0 {
            return Err(ApplicationError::InvalidInput("id"));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "delete_orphan_media_command_validator.tests.rs"]
mod tests;
