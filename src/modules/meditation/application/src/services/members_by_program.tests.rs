use chrono::Utc;

use super::members_by_program;
use crate::ports::MembershipRepository;
use crate::test_support::{FakeMembershipRepository, RepoState};

#[tokio::test]
async fn groups_the_meditations_by_their_program() {
    let memberships = FakeMembershipRepository(RepoState::new());
    for (program_id, meditation_id) in [(1, 10), (2, 20), (1, 30)] {
        memberships
            .add(program_id, meditation_id, Utc::now())
            .await
            .unwrap();
    }

    let mut members = members_by_program(&memberships).await.unwrap();
    members.values_mut().for_each(|held| held.sort_unstable());

    assert_eq!(members[&1], [10, 30]);
    assert_eq!(members[&2], [20]);
}
