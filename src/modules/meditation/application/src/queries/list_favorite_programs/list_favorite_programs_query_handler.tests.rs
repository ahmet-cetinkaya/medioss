use chrono::Utc;

use super::{ListFavoriteProgramsQuery, ListFavoriteProgramsQueryHandler};
use crate::ports::{ProgramFavoriteRepository, QueryHandler};
use crate::test_support::{user_a, user_b, TestDeps};

fn service(deps: &TestDeps) -> ListFavoriteProgramsQueryHandler {
    ListFavoriteProgramsQueryHandler::new(
        deps.programs.clone(),
        deps.program_favorites.clone(),
        deps.memberships.clone(),
        deps.playback.clone(),
    )
}

#[tokio::test]
async fn lists_favorite_programs_in_name_order_and_only_the_callers() {
    let deps = TestDeps::new();
    let p1 = deps.seed_program("Beta Program").await;
    let p2 = deps.seed_program("Alpha Program").await;
    let p3 = deps.seed_program("Gamma Program").await;
    let now = Utc::now();

    deps.program_favorites.add(user_a(), p1, now).await.unwrap();
    deps.program_favorites.add(user_a(), p2, now).await.unwrap();
    deps.program_favorites.add(user_b(), p3, now).await.unwrap();

    let listed = service(&deps)
        .handle(ListFavoriteProgramsQuery {
            user_id: user_a(),
            limit: Default::default(),
            after: None,
        })
        .await
        .unwrap();

    let titles: Vec<&str> = listed
        .items
        .iter()
        .map(|p| p.program.title.as_str())
        .collect();
    assert_eq!(titles, vec!["Alpha Program", "Beta Program"]);
}
