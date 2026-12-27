use crate::ports::PlaybackStateRepository;
use crate::ports::QueryHandler;
use crate::queries::get_continue_program::{
    ContinueProgram, GetContinueProgramQuery, GetContinueProgramQueryHandler,
};
use crate::test_support::{user_a, TestDeps};

fn service(deps: &TestDeps) -> GetContinueProgramQueryHandler {
    GetContinueProgramQueryHandler::new(
        deps.playback.clone(),
        deps.memberships.clone(),
        deps.programs.clone(),
    )
}

#[tokio::test]
async fn continue_program_resolves_the_home_program_of_the_last_touch() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Morning").await;
    let meditation = deps.seed_meditation_in(program, "M1").await;
    deps.playback
        .upsert_position(user_a(), meditation.id(), 1_000)
        .await
        .expect("touch");

    let found = service(&deps)
        .handle(GetContinueProgramQuery { user_id: user_a() })
        .await
        .expect("query")
        .expect("some");
    assert_eq!(found.program.id, program);
    assert_eq!(found.meditation_id, meditation.id());
}

#[tokio::test]
async fn continue_program_is_none_for_an_untouched_user() {
    let deps = TestDeps::new();
    let found = service(&deps)
        .handle(GetContinueProgramQuery { user_id: user_a() })
        .await
        .expect("query");
    assert!(found.is_none());
}

#[tokio::test]
async fn continue_program_falls_back_past_a_deleted_meditations_touch() {
    // The most recently touched meditation has no membership at all (as if
    // its program had been deleted and the meditation later removed too,
    // or the membership row otherwise vanished); the query must not give up
    // and must resolve to the next most-recently-touched live one instead.
    let deps = TestDeps::new();
    let program = deps.seed_program("Evening").await;
    let live = deps.seed_meditation_in(program, "Live").await;
    deps.playback
        .upsert_position(user_a(), live.id(), 500)
        .await
        .expect("touch live");
    // A touch on a meditation id with no membership row anywhere.
    let orphan_id = live.id() + 999;
    deps.playback
        .upsert_position(user_a(), orphan_id, 900)
        .await
        .expect("touch orphan");

    let found = service(&deps)
        .handle(GetContinueProgramQuery { user_id: user_a() })
        .await
        .expect("query")
        .expect("some");
    assert_eq!(found.meditation_id, live.id());
}

#[tokio::test]
async fn a_finished_meditation_leads_to_the_next_unfinished_one() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Morning").await;
    let first = deps.seed_meditation_in(program, "M1").await;
    let second = deps.seed_meditation_in(program, "M2").await;
    let third = deps.seed_meditation_in(program, "M3").await;
    let query = || GetContinueProgramQuery { user_id: user_a() };
    let finish = |id| deps.playback.set_completed(user_a(), id, true);

    finish(second.id()).await.expect("finish second");
    let after_one = service(&deps).handle(query()).await.expect("query");
    finish(first.id()).await.expect("finish first");
    let after_two = service(&deps).handle(query()).await.expect("query");
    finish(third.id()).await.expect("finish third");
    let after_all = service(&deps).handle(query()).await.expect("query");

    let named = |found: Option<ContinueProgram>| found.expect("some").meditation_id;
    assert_eq!(named(after_one), first.id());
    assert_eq!(named(after_two), third.id());
    assert_eq!(named(after_all), first.id());
}
