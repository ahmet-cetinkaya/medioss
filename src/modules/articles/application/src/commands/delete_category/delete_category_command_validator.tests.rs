use super::*;

#[test]
fn rejects_nonpositive_id() {
    assert_eq!(
        DeleteCategoryCommandValidator.validate(&DeleteCategoryCommand { id: 0 }),
        Err(ApplicationError::InvalidInput("id"))
    );
    assert!(DeleteCategoryCommandValidator
        .validate(&DeleteCategoryCommand { id: 1 })
        .is_ok());
}
