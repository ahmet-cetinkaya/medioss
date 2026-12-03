use super::*;

#[test]
fn rejects_nonpositive_id() {
    assert_eq!(
        DeleteArticleCommandValidator.validate(&DeleteArticleCommand { id: 0 }),
        Err(ApplicationError::InvalidInput("id"))
    );
    assert!(DeleteArticleCommandValidator
        .validate(&DeleteArticleCommand { id: 1 })
        .is_ok());
}
