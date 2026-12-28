use std::sync::Arc;

use super::move_member_command::MoveMemberCommand;
use super::move_member_command_validator::MoveMemberCommandValidator;
use crate::ports::{CommandHandler, MembershipRepository, MoveRefusal, ProgramRepository};
use crate::ApplicationError;

pub struct MoveMemberCommandHandler {
    programs: Arc<dyn ProgramRepository>,
    memberships: Arc<dyn MembershipRepository>,
    validator: MoveMemberCommandValidator,
}

impl MoveMemberCommandHandler {
    pub fn new(
        programs: Arc<dyn ProgramRepository>,
        memberships: Arc<dyn MembershipRepository>,
    ) -> Self {
        Self {
            programs,
            memberships,
            validator: MoveMemberCommandValidator,
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<MoveMemberCommand> for MoveMemberCommandHandler {
    type Output = ();

    async fn handle(&self, command: MoveMemberCommand) -> Result<(), ApplicationError> {
        self.validator.validate(&command)?;
        self.programs
            .find_by_id(command.program_id)
            .await
            .map_err(ApplicationError::Repository)?
            .ok_or(ApplicationError::NotFound)?;
        self.memberships
            .move_member(command.program_id, command.step)
            .await
            .map_err(ApplicationError::Repository)?
            .map_err(|refusal| match refusal {
                MoveRefusal::NotMember => ApplicationError::MemberGone,
                MoveRefusal::NeighborChanged => ApplicationError::NeighborChanged,
            })
    }
}

#[cfg(test)]
#[path = "move_member_command_handler.tests.rs"]
mod tests;
