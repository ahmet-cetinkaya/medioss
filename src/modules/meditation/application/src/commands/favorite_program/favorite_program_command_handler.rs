use std::sync::Arc;

use super::favorite_program_command::FavoriteProgramCommand;
use super::favorite_program_command_validator::FavoriteProgramCommandValidator;
use crate::ports::CommandHandler;
use crate::ports::{Clock, ProgramFavoriteRepository, ProgramRepository};
use crate::ApplicationError;

/// Idempotent: favoriting an already-favorite program succeeds unchanged.
pub struct FavoriteProgramCommandHandler {
    validator: FavoriteProgramCommandValidator,
    programs: Arc<dyn ProgramRepository>,
    program_favorites: Arc<dyn ProgramFavoriteRepository>,
    clock: Arc<dyn Clock>,
}

impl FavoriteProgramCommandHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        program_favorites: Arc<dyn ProgramFavoriteRepository>,
        clock: Arc<dyn Clock>,
    ) -> Self {
        Self {
            validator: FavoriteProgramCommandValidator,
            programs,
            program_favorites,
            clock,
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<FavoriteProgramCommand> for FavoriteProgramCommandHandler {
    type Output = ();

    async fn handle(&self, command: FavoriteProgramCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        self.programs
            .find_by_id(command.program_id)
            .await
            .map_err(ApplicationError::Repository)?
            .ok_or(ApplicationError::NotFound)?;
        let now = self.clock.now().await;
        self.program_favorites
            .add(command.user_id, command.program_id, now)
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "favorite_program_command_handler.tests.rs"]
mod tests;
