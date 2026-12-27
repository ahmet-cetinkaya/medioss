use kernel::UserId;

use super::ProgramProgress;
use crate::ports::{MembershipRepository, PlaybackStateRepository};
use crate::test_support::TestDeps;

#[tokio::test]
async fn progress_is_the_completed_share_of_the_callers_members() {
    let deps = TestDeps::new();
    let user = UserId::new(1);
    let now = deps.clock.0;
    for meditation_id in [10, 11, 12, 13] {
        deps.memberships.add(1, meditation_id, now).await.unwrap();
    }
    deps.playback.set_completed(user, 10, true).await.unwrap();
    deps.playback.set_completed(user, 11, false).await.unwrap();
    deps.playback
        .set_completed(UserId::new(2), 12, true)
        .await
        .unwrap();

    let progress = ProgramProgress::load(deps.memberships.as_ref(), deps.playback.as_ref(), user)
        .await
        .unwrap();

    assert_eq!(progress.of(1), 0.25);
    assert_eq!(progress.of(2), 0.0);
    assert!(progress.holds(1, 13));
    assert!(!progress.holds(1, 14));
}
