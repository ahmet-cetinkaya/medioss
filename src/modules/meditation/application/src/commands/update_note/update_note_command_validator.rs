use super::update_note_command::UpdateNoteCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct UpdateNoteCommandValidator;

impl UpdateNoteCommandValidator {
    pub fn validate(&self, command: &UpdateNoteCommand) -> Result<(), ApplicationError> {
        if command.text.trim().is_empty() {
            return Err(ApplicationError::InvalidInput(
                "note text must not be empty",
            ));
        }
        // A NUL starts the marker the server returns for a note that cannot
        // be read, so no member may send one.
        if command.text.contains('\0') {
            return Err(ApplicationError::InvalidInput(
                "note text must not contain a NUL character",
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "update_note_command_validator.tests.rs"]
mod tests;
