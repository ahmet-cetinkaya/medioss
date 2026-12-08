use super::ListFavoriteProgramIdsQueryValidator;
use crate::queries::list_favorite_program_ids::ListFavoriteProgramIdsQuery;
use crate::test_support::user_a;

#[test]
fn accepts_the_query() {
    let query = ListFavoriteProgramIdsQuery { user_id: user_a() };

    assert!(ListFavoriteProgramIdsQueryValidator
        .validate(&query)
        .is_ok());
}
