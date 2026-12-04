use super::*;

#[test]
fn refuses_a_blank_name_and_accepts_a_valid_one() {
    let command = |name: &str| RenameTagCommand {
        tag_id: 1,
        name: name.into(),
    };
    assert_eq!(
        RenameTagCommandValidator
            .validate(&command(" "))
            .unwrap_err(),
        ApplicationError::InvalidInput("tag name must not be empty")
    );
    assert_eq!(
        RenameTagCommandValidator
            .validate(&command("Evening"))
            .unwrap()
            .as_str(),
        "Evening"
    );
}
