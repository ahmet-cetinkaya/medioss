use std::collections::HashMap;

use crate::ports::MembershipRepository;
use crate::ApplicationError;

/// The meditations of every program, in one read: a list that names programs
/// is built anew for each batch.
pub(crate) async fn members_by_program<M: MembershipRepository + ?Sized>(
    memberships: &M,
) -> Result<HashMap<i64, Vec<i64>>, ApplicationError> {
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
    Ok(members)
}

#[cfg(test)]
#[path = "members_by_program.tests.rs"]
mod tests;
