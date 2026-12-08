use super::{UnfavoriteProgramCommand, UnfavoriteProgramCommandHandler};
use crate::ports::{CommandHandler, ProgramFavoriteRepository};
use crate::test_support::{user_a, TestDeps};
use crate::ApplicationError;
use chrono::Utc;

fn service(deps: &TestDeps) -> UnfavoriteProgramCommandHandler {
    UnfavoriteProgramCommandHandler::new(deps.programs.clone(), deps.program_favorites.clone())
}

#[tokio::test]
async fn unfavoriting_removes_the_row_and_is_idempotent() {
    let deps = TestDeps::new();
    let program_id = deps.seed_program("Test Program").await;
    deps.program_favorites
        .add(user_a(), program_id, Utc::now())
        .await
        .unwrap();

    service(&deps)
        .handle(UnfavoriteProgramCommand {
            user_id: user_a(),
            program_id,
        })
        .await
        .unwrap();

    assert!(deps
        .program_favorites
        .0
        .program_favorites
        .lock()
        .unwrap()
        .is_empty());

    // Second call succeeds (idempotent)
    service(&deps)
        .handle(UnfavoriteProgramCommand {
            user_id: user_a(),
            program_id,
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn unknown_program_is_not_found_on_unfavorite() {
    let deps = TestDeps::new();

    let error = service(&deps)
        .handle(UnfavoriteProgramCommand {
            user_id: user_a(),
            program_id: 999,
        })
        .await
        .unwrap_err();

    assert_eq!(error, ApplicationError::NotFound);
}
