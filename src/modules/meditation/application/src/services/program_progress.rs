use std::collections::{HashMap, HashSet};

use kernel::UserId;

use crate::ports::{MembershipRepository, PlaybackStateRepository};
use crate::ApplicationError;

/// Every program's members and the caller's completed meditations, read once
/// so a whole list can be judged without a query per program (design DD-5).
pub(crate) struct ProgramProgress {
    members: HashMap<i64, Vec<i64>>,
    completed: HashSet<i64>,
}

impl ProgramProgress {
    pub(crate) async fn load(
        memberships: &dyn MembershipRepository,
        playback: &dyn PlaybackStateRepository,
        user_id: UserId,
    ) -> Result<Self, ApplicationError> {
        let mut members: HashMap<i64, Vec<i64>> = HashMap::new();
        for membership in memberships
            .list_all()
            .await
            .map_err(ApplicationError::Repository)?
        {
            members
                .entry(membership.program_id)
                .or_default()
                .push(membership.meditation_id);
        }
        let completed = playback
            .list_completed(user_id)
            .await
            .map_err(ApplicationError::Repository)?;
        Ok(Self { members, completed })
    }

    /// The caller's completed share; `0.0` for a program without members.
    pub(crate) fn of(&self, program_id: i64) -> f64 {
        let Some(members) = self.members.get(&program_id) else {
            return 0.0;
        };
        let done = members
            .iter()
            .filter(|id| self.completed.contains(id))
            .count();
        done as f64 / members.len() as f64
    }

    pub(crate) fn holds(&self, program_id: i64, meditation_id: i64) -> bool {
        self.members
            .get(&program_id)
            .is_some_and(|members| members.contains(&meditation_id))
    }
}

#[cfg(test)]
#[path = "program_progress.tests.rs"]
mod tests;
