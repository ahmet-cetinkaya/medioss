use chrono::Utc;

use super::{ListFavoriteProgramIdsQuery, ListFavoriteProgramIdsQueryHandler};
use crate::ports::{ProgramFavoriteRepository, QueryHandler};
use crate::test_support::{user_a, TestDeps};

#[tokio::test]
async fn returns_favorite_program_ids_for_user() {
    let deps = TestDeps::new();
    deps.program_favorites
        .add(user_a(), 10, Utc::now())
        .await
        .unwrap();
    deps.program_favorites
        .add(user_a(), 20, Utc::now())
        .await
        .unwrap();

    let handler = ListFavoriteProgramIdsQueryHandler::new(deps.program_favorites.clone());
    let ids = handler
        .handle(ListFavoriteProgramIdsQuery { user_id: user_a() })
        .await
        .unwrap();

    assert_eq!(ids, std::collections::HashSet::from([10, 20]));
}
