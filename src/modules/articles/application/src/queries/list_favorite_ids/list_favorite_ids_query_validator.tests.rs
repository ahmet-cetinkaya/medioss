use super::ListFavoriteIdsQueryValidator;
use crate::queries::list_favorite_ids::ListFavoriteIdsQuery;
use kernel::UserId;

#[test]
fn accepts_the_query() {
    let query = ListFavoriteIdsQuery {
        user_id: UserId::new(1),
    };

    assert!(ListFavoriteIdsQueryValidator.validate(&query).is_ok());
}
