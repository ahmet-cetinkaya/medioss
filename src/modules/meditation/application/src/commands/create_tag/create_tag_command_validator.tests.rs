use super::*;

fn command(name: &str) -> CreateTagCommand {
    CreateTagCommand { name: name.into() }
}

#[test]
fn accepts_and_normalizes_a_name() {
    let name = CreateTagCommandValidator
        .validate(&command("  Deep   sleep "))
        .unwrap();
    assert_eq!(name.as_str(), "Deep sleep");
}

#[test]
fn names_the_reason_for_each_refusal() {
    let validator = CreateTagCommandValidator;
    assert_eq!(
        validator.validate(&command("  ")).unwrap_err(),
        ApplicationError::InvalidInput("tag name must not be empty")
    );
    assert_eq!(
        validator.validate(&command(&"a".repeat(41))).unwrap_err(),
        ApplicationError::InvalidInput("tag name must be at most 40 characters")
    );
    assert_eq!(
        validator.validate(&command("a\u{0007}")).unwrap_err(),
        ApplicationError::InvalidInput("tag name must not contain control or invisible characters")
    );
}
