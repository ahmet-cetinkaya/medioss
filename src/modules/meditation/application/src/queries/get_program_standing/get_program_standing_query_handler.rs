use std::collections::HashSet;
use std::sync::Arc;

use kernel::UserId;

use super::get_program_standing_query::GetProgramStandingQuery;
use super::get_program_standing_query_validator::GetProgramStandingQueryValidator;
use super::{PrimaryAction, ProgramStanding};
use crate::ports::{
    MeditationRepository, Membership, MembershipRepository, PlaybackStateRepository, QueryHandler,
};
use crate::ApplicationError;

pub struct GetProgramStandingQueryHandler {
    meditations: Arc<dyn MeditationRepository>,
    memberships: Arc<dyn MembershipRepository>,
    playback: Arc<dyn PlaybackStateRepository>,
    validator: GetProgramStandingQueryValidator,
}

impl GetProgramStandingQueryHandler {
    pub fn new(
        meditations: Arc<dyn MeditationRepository>,
        memberships: Arc<dyn MembershipRepository>,
        playback: Arc<dyn PlaybackStateRepository>,
    ) -> Self {
        Self {
            meditations,
            memberships,
            playback,
            validator: GetProgramStandingQueryValidator,
        }
    }

    /// Whether any member has been played for at least one percent of its
    /// length, the smallest progress the interface shows.
    async fn any_played(
        &self,
        user_id: UserId,
        members: &[Membership],
    ) -> Result<bool, ApplicationError> {
        let touched: HashSet<i64> = self
            .playback
            .list_touched(user_id)
            .await
            .map_err(ApplicationError::Repository)?
            .into_iter()
            .map(|(meditation_id, _)| meditation_id)
            .collect();
        for member in members
            .iter()
            .filter(|member| touched.contains(&member.meditation_id))
        {
            let position_ms = self
                .playback
                .get(user_id, member.meditation_id)
                .await
                .map_err(ApplicationError::Repository)?
                .map_or(0, |state| state.position_ms);
            if position_ms <= 0 {
                continue;
            }
            let duration_ms = self
                .meditations
                .find_by_id(member.meditation_id)
                .await
                .map_err(ApplicationError::Repository)?
                .map_or(0, |meditation| meditation.duration_ms());
            if duration_ms > 0 && i128::from(position_ms) * 100 >= i128::from(duration_ms) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

#[async_trait::async_trait]
impl QueryHandler<GetProgramStandingQuery> for GetProgramStandingQueryHandler {
    type Output = ProgramStanding;

    async fn handle(
        &self,
        query: GetProgramStandingQuery,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&query)?;
        let members = self
            .memberships
            .list_by_program(query.program_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let Some(first) = members.first() else {
            return Ok(ProgramStanding {
                progress: 0.0,
                primary_action: PrimaryAction::Unavailable,
            });
        };
        let completed = self
            .playback
            .list_completed(query.user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        let done = members
            .iter()
            .filter(|member| completed.contains(&member.meditation_id))
            .count();
        let next = members
            .iter()
            .find(|member| !completed.contains(&member.meditation_id));
        let primary_action = match next {
            None => PrimaryAction::PlayAgain(first.meditation_id),
            Some(next) if done > 0 || self.any_played(query.user_id, &members).await? => {
                PrimaryAction::Continue(next.meditation_id)
            }
            Some(next) => PrimaryAction::Start(next.meditation_id),
        };
        Ok(ProgramStanding {
            progress: done as f64 / members.len() as f64,
            primary_action,
        })
    }
}

#[cfg(test)]
#[path = "get_program_standing_query_handler.tests.rs"]
mod tests;
