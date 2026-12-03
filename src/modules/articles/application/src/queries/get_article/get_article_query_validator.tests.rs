use super::*;

#[test]
fn rejects_nonpositive_id() {
    assert_eq!(
        GetArticleQueryValidator.validate(&GetArticleQuery { id: 0 }),
        Err(ApplicationError::InvalidInput("id"))
    );
}
