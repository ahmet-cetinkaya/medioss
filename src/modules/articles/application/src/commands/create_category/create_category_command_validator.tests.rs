use super::*;

#[test]
fn rejects_empty_and_overlong_names() {
    let validator = CreateCategoryCommandValidator;
    assert_eq!(
        validator.validate(&CreateCategoryCommand { name: "  ".into() }),
        Err(ApplicationError::InvalidInput("category name"))
    );
    let long = "a".repeat(81);
    assert!(validator
        .validate(&CreateCategoryCommand { name: long })
        .is_err());
}

#[test]
fn accepts_valid_name() {
    let validator = CreateCategoryCommandValidator;
    assert!(validator
        .validate(&CreateCategoryCommand {
            name: "Uyku".into()
        })
        .is_ok());
}
