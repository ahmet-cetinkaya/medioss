use std::collections::HashSet;
use std::sync::Arc;

use super::continue_program::ContinueProgram;
use super::get_continue_program_query::GetContinueProgramQuery;
use super::get_continue_program_query_validator::GetContinueProgramQueryValidator;
use crate::ports::{
    MembershipRepository, PlaybackStateRepository, ProgramRepository, QueryHandler,
};
use crate::ApplicationError;

pub struct GetContinueProgramQueryHandler {
    playback: Arc<dyn PlaybackStateRepository>,
    memberships: Arc<dyn MembershipRepository>,
    programs: Arc<dyn ProgramRepository>,
    validator: GetContinueProgramQueryValidator,
}

impl GetContinueProgramQueryHandler {
    pub fn new(
        playback: Arc<dyn PlaybackStateRepository>,
        memberships: Arc<dyn MembershipRepository>,
        programs: Arc<dyn ProgramRepository>,
    ) -> Self {
        Self {
            playback,
            memberships,
            programs,
            validator: Default::default(),
        }
    }

    /// Where a finished meditation leads: the program's first unfinished one,
    /// or its first one when all are finished (FR-024).
    async fn after_finished(
        &self,
        program_id: i64,
        completed: &HashSet<i64>,
    ) -> Result<Option<i64>, ApplicationError> {
        let members = self
            .memberships
            .list_by_program(program_id)
            .await
            .map_err(ApplicationError::Repository)?;
        Ok(members
            .iter()
            .find(|member| !completed.contains(&member.meditation_id))
            .or(members.first())
            .map(|member| member.meditation_id))
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetContinueProgramQuery> for GetContinueProgramQueryHandler {
    type Output = Option<ContinueProgram>;

    async fn handle(
        &self,
        query: GetContinueProgramQuery,
    ) -> Result<Option<ContinueProgram>, ApplicationError> {
        self.validator.validate(&query)?;
        let user_id = query.user_id;
        // Walk touches most-recent-first: a deleted meditation (no membership,
        // no program) must not permanently hide "continue" behind a live one
        // touched earlier.
        let touched = self
            .playback
            .list_touched(user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let completed = self
            .playback
            .list_completed(user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        for (meditation_id, _touched_at) in touched {
            let Some(program_id) = self
                .memberships
                .first_program_for_meditation(meditation_id)
                .await
                .map_err(ApplicationError::Repository)?
            else {
                continue;
            };
            let Some(program) = self
                .programs
                .find_by_id(program_id)
                .await
                .map_err(ApplicationError::Repository)?
            else {
                continue;
            };
            let meditation_id = if completed.contains(&meditation_id) {
                self.after_finished(program_id, &completed)
                    .await?
                    .unwrap_or(meditation_id)
            } else {
                meditation_id
            };
            return Ok(Some(ContinueProgram {
                program,
                meditation_id,
            }));
        }
        Ok(None)
    }
}

#[cfg(test)]
#[path = "get_continue_program_query_handler.tests.rs"]
mod tests;
