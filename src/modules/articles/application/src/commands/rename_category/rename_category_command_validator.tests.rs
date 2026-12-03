use super::*;

#[test]
fn rejects_empty_name() {
    assert_eq!(
        RenameCategoryCommandValidator.validate(&RenameCategoryCommand {
            id: 1,
            name: "".into()
        }),
        Err(ApplicationError::InvalidInput("category name"))
    );
}
