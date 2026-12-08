use super::favorite_program_command::FavoriteProgramCommand;
use crate::ApplicationError;

#[derive(Debug, Default, Clone, Copy)]
pub struct FavoriteProgramCommandValidator;

impl FavoriteProgramCommandValidator {
    pub fn validate(&self, _command: &FavoriteProgramCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "favorite_program_command_validator.tests.rs"]
mod tests;
