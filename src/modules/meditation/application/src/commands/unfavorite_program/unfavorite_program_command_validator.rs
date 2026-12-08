use super::unfavorite_program_command::UnfavoriteProgramCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct UnfavoriteProgramCommandValidator;

impl UnfavoriteProgramCommandValidator {
    pub fn validate(&self, _command: &UnfavoriteProgramCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "unfavorite_program_command_validator.tests.rs"]
mod tests;
