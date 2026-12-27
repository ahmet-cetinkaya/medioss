use super::ListFavoriteProgramsQueryValidator;
use crate::queries::list_favorite_programs::ListFavoriteProgramsQuery;
use crate::test_support::user_a;

#[test]
fn accepts_the_query() {
    let query = ListFavoriteProgramsQuery {
        user_id: user_a(),
        limit: Default::default(),
        after: None,
    };

    assert!(ListFavoriteProgramsQueryValidator.validate(&query).is_ok());
}
