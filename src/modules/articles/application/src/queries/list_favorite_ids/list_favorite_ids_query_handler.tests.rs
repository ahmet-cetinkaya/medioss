use super::{ListFavoriteIdsQuery, ListFavoriteIdsQueryHandler};
use crate::ports::{ArticleFavoriteRepository, QueryHandler};
use crate::test_support::{user_a, user_b, FakeRepositories};
use chrono::Utc;
use std::sync::Arc;

#[tokio::test]
async fn returns_only_the_callers_favorite_ids() {
    let repo = FakeRepositories::default();
    repo.add(user_a(), 10, Utc::now()).await.unwrap();
    repo.add(user_a(), 20, Utc::now()).await.unwrap();
    repo.add(user_b(), 30, Utc::now()).await.unwrap();
    let handler = ListFavoriteIdsQueryHandler::new(Arc::new(repo));

    let ids = handler
        .handle(ListFavoriteIdsQuery { user_id: user_a() })
        .await
        .unwrap();

    assert_eq!(ids, [10, 20].into_iter().collect());
}
