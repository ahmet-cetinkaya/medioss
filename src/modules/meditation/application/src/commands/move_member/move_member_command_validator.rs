use super::move_member_command::MoveMemberCommand;
use crate::ApplicationError;

/// The command's types admit no invalid input; the validator keeps every use case the same shape.
#[derive(Debug, Default, Clone, Copy)]
pub struct MoveMemberCommandValidator;

impl MoveMemberCommandValidator {
    pub fn validate(&self, _command: &MoveMemberCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "move_member_command_validator.tests.rs"]
mod tests;
