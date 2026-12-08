use std::sync::Arc;

use super::unfavorite_program_command::UnfavoriteProgramCommand;
use super::unfavorite_program_command_validator::UnfavoriteProgramCommandValidator;
use crate::ports::CommandHandler;
use crate::ports::{ProgramFavoriteRepository, ProgramRepository};
use crate::ApplicationError;

/// Idempotent: unfavoriting a program that is not a favorite succeeds, but
/// an unknown program is still `NotFound`.
pub struct UnfavoriteProgramCommandHandler {
    validator: UnfavoriteProgramCommandValidator,
    programs: Arc<dyn ProgramRepository>,
    program_favorites: Arc<dyn ProgramFavoriteRepository>,
}

impl UnfavoriteProgramCommandHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        program_favorites: Arc<dyn ProgramFavoriteRepository>,
    ) -> Self {
        Self {
            validator: UnfavoriteProgramCommandValidator,
            programs,
            program_favorites,
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<UnfavoriteProgramCommand> for UnfavoriteProgramCommandHandler {
    type Output = ();

    async fn handle(&self, command: UnfavoriteProgramCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        self.programs
            .find_by_id(command.program_id)
            .await
            .map_err(ApplicationError::Repository)?
            .ok_or(ApplicationError::NotFound)?;
        self.program_favorites
            .remove(command.user_id, command.program_id)
            .await
            .map(|_| ())
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "unfavorite_program_command_handler.tests.rs"]
mod tests;
