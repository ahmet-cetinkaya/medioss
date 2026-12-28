use crate::ports::{PlaybackStateRepository, QueryHandler as _};
use crate::queries::get_program_standing::{
    GetProgramStandingQuery, GetProgramStandingQueryHandler, PrimaryAction, ProgramStanding,
};
use crate::test_support::{user_a, TestDeps};

async fn standing(deps: &TestDeps, program_id: i64) -> ProgramStanding {
    GetProgramStandingQueryHandler::new(
        deps.meditations.clone(),
        deps.memberships.clone(),
        deps.playback.clone(),
    )
    .handle(GetProgramStandingQuery {
        user_id: user_a(),
        program_id,
    })
    .await
    .expect("standing")
}

#[tokio::test]
async fn a_program_without_meditations_has_no_action() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Empty").await;

    let found = standing(&deps, program).await;

    assert_eq!(found.primary_action, PrimaryAction::Unavailable);
    assert_eq!(found.progress, 0.0);
}

#[tokio::test]
async fn the_action_follows_the_callers_progress() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Program").await;
    let first = deps.seed_meditation_in(program, "First").await;
    let second = deps.seed_meditation_in(program, "Second").await;
    let one_percent = first.duration_ms() / 100;

    let fresh = standing(&deps, program).await;
    deps.playback
        .upsert_position(user_a(), second.id(), one_percent - 1)
        .await
        .unwrap();
    let below_one_percent = standing(&deps, program).await;
    deps.playback
        .upsert_position(user_a(), second.id(), one_percent)
        .await
        .unwrap();
    let played = standing(&deps, program).await;
    deps.playback
        .set_completed(user_a(), first.id(), true)
        .await
        .unwrap();
    let partly_done = standing(&deps, program).await;
    deps.playback
        .set_completed(user_a(), second.id(), true)
        .await
        .unwrap();
    let finished = standing(&deps, program).await;

    assert_eq!(fresh.primary_action, PrimaryAction::Start(first.id()));
    assert_eq!(
        below_one_percent.primary_action,
        PrimaryAction::Start(first.id())
    );
    assert_eq!(played.primary_action, PrimaryAction::Continue(first.id()));
    assert_eq!(
        partly_done.primary_action,
        PrimaryAction::Continue(second.id())
    );
    assert_eq!(partly_done.progress, 0.5);
    assert_eq!(
        finished.primary_action,
        PrimaryAction::PlayAgain(first.id())
    );
}
