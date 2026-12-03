use super::*;

#[test]
fn accepts_unit_query() {
    assert!(ListCategoriesQueryValidator
        .validate(&ListCategoriesQuery)
        .is_ok());
}
