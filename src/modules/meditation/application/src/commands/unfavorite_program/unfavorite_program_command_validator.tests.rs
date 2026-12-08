use super::UnfavoriteProgramCommandValidator;
use crate::commands::unfavorite_program::UnfavoriteProgramCommand;
use crate::test_support::user_a;

#[test]
fn accepts_any_command_because_there_is_no_input_rule() {
    let command = UnfavoriteProgramCommand {
        user_id: user_a(),
        program_id: 1,
    };

    assert!(UnfavoriteProgramCommandValidator.validate(&command).is_ok());
}
