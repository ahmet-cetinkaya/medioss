use super::*;

#[test]
fn rejects_nonpositive_category_filter() {
    assert_eq!(
        ListArticlesQueryValidator.validate(&ListArticlesQuery {
            category_id: Some(0),
            search: None,
        }),
        Err(ApplicationError::InvalidInput("category id"))
    );
    assert!(ListArticlesQueryValidator
        .validate(&ListArticlesQuery {
            category_id: None,
            search: None
        })
        .is_ok());
}
