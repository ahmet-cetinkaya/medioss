use super::*;

#[test]
fn rejects_nonpositive_category_filter() {
    assert_eq!(
        ListArticlesQueryValidator.validate(&ListArticlesQuery {
            category_id: Some(0),
            search: None,
            ..Default::default()
        }),
        Err(ApplicationError::InvalidInput("category id"))
    );
    assert!(ListArticlesQueryValidator
        .validate(&ListArticlesQuery {
            category_id: None,
            search: None,
            ..Default::default()
        })
        .is_ok());
}

#[test]
fn rejects_a_search_longer_than_a_title_can_be() {
    let query = |search: String| ListArticlesQuery {
        category_id: None,
        search: Some(search),
        ..Default::default()
    };
    // Spaces around the text do not count; a long word does.
    assert!(ListArticlesQueryValidator
        .validate(&query(format!("  {}  ", "a".repeat(MAX_TITLE_LENGTH))))
        .is_ok());
    assert_eq!(
        ListArticlesQueryValidator.validate(&query("a".repeat(MAX_TITLE_LENGTH + 1))),
        Err(ApplicationError::InvalidInput("search"))
    );
    // The limit counts characters, not bytes.
    assert!(ListArticlesQueryValidator
        .validate(&query("ğ".repeat(MAX_TITLE_LENGTH)))
        .is_ok());
}
