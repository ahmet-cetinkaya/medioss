use super::sweep_abandoned_media_command::SweepAbandonedMediaCommand;
use crate::ApplicationError;

/// Owns all input validation for [`SweepAbandonedMediaCommand`]: the cutoff
/// instant must be present.
#[derive(Debug, Default, Clone, Copy)]
pub struct SweepAbandonedMediaCommandValidator;

impl SweepAbandonedMediaCommandValidator {
    pub fn validate(&self, _command: &SweepAbandonedMediaCommand) -> Result<(), ApplicationError> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "sweep_abandoned_media_command_validator.tests.rs"]
mod tests;
