use super::{FavoriteProgramCommand, FavoriteProgramCommandHandler};
use crate::ports::CommandHandler;
use crate::test_support::{user_a, user_b, TestDeps};
use crate::ApplicationError;

fn service(deps: &TestDeps) -> FavoriteProgramCommandHandler {
    FavoriteProgramCommandHandler::new(
        deps.programs.clone(),
        deps.program_favorites.clone(),
        deps.clock.clone(),
    )
}

#[tokio::test]
async fn favorites_an_existing_program_for_the_caller_only() {
    let deps = TestDeps::new();
    let program_id = deps.seed_program("Test Program").await;

    service(&deps)
        .handle(FavoriteProgramCommand {
            user_id: user_a(),
            program_id,
        })
        .await
        .unwrap();

    let rows = deps.program_favorites.0.program_favorites.lock().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!((rows[0].0, rows[0].1), (user_a().value(), program_id));
    assert_ne!(rows[0].0, user_b().value());
}

#[tokio::test]
async fn favoriting_twice_keeps_one_row() {
    let deps = TestDeps::new();
    let program_id = deps.seed_program("Test Program").await;
    let command = || FavoriteProgramCommand {
        user_id: user_a(),
        program_id,
    };

    service(&deps).handle(command()).await.unwrap();
    service(&deps).handle(command()).await.unwrap();

    assert_eq!(
        deps.program_favorites
            .0
            .program_favorites
            .lock()
            .unwrap()
            .len(),
        1
    );
}

#[tokio::test]
async fn unknown_program_is_not_found_and_stores_nothing() {
    let deps = TestDeps::new();

    let error = service(&deps)
        .handle(FavoriteProgramCommand {
            user_id: user_a(),
            program_id: 999,
        })
        .await
        .unwrap_err();

    assert_eq!(error, ApplicationError::NotFound);
    assert!(deps
        .program_favorites
        .0
        .program_favorites
        .lock()
        .unwrap()
        .is_empty());
}
