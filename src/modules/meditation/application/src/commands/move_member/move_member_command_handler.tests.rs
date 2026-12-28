use crate::commands::move_member::{MoveMemberCommand, MoveMemberCommandHandler};
use crate::ports::{CommandHandler as _, MemberMove, MembershipRepository, MoveDirection};
use crate::test_support::TestDeps;
use crate::ApplicationError;

fn service(deps: &TestDeps) -> MoveMemberCommandHandler {
    MoveMemberCommandHandler::new(deps.programs.clone(), deps.memberships.clone())
}

fn down(program_id: i64, meditation_id: i64, neighbor_id: Option<i64>) -> MoveMemberCommand {
    MoveMemberCommand {
        program_id,
        step: MemberMove {
            meditation_id,
            direction: MoveDirection::Down,
            neighbor_id,
        },
    }
}

async fn order(deps: &TestDeps, program: i64) -> Vec<i64> {
    deps.memberships
        .list_by_program(program)
        .await
        .expect("members")
        .iter()
        .map(|member| member.meditation_id)
        .collect()
}

#[tokio::test]
async fn moves_one_place_also_after_an_unrelated_add() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Program").await;
    let first = deps.seed_meditation_in(program, "First").await.id();
    let second = deps.seed_meditation_in(program, "Second").await.id();
    let added = deps
        .seed_meditation_in(program, "Added meanwhile")
        .await
        .id();

    service(&deps)
        .handle(down(program, first, Some(second)))
        .await
        .expect("move");

    assert_eq!(order(&deps, program).await, [second, first, added]);
}

#[tokio::test]
async fn both_refusals_leave_the_order_unchanged() {
    let deps = TestDeps::new();
    let program = deps.seed_program("Program").await;
    let first = deps.seed_meditation_in(program, "First").await.id();
    let second = deps.seed_meditation_in(program, "Second").await.id();
    let third = deps.seed_meditation_in(program, "Third").await.id();

    let gone = service(&deps)
        .handle(down(program, 999, Some(second)))
        .await;
    let changed = service(&deps)
        .handle(down(program, first, Some(third)))
        .await;

    assert_eq!(gone, Err(ApplicationError::MemberGone));
    assert_eq!(changed, Err(ApplicationError::NeighborChanged));
    assert_eq!(order(&deps, program).await, [first, second, third]);
}

#[tokio::test]
async fn unknown_program_is_not_found() {
    let deps = TestDeps::new();

    let result = service(&deps).handle(down(999, 1, None)).await;

    assert_eq!(result, Err(ApplicationError::NotFound));
}
