use super::FavoriteProgramCommandValidator;
use crate::commands::favorite_program::FavoriteProgramCommand;
use crate::test_support::user_a;

#[test]
fn accepts_any_command_because_there_is_no_input_rule() {
    let command = FavoriteProgramCommand {
        user_id: user_a(),
        program_id: 1,
    };

    assert!(FavoriteProgramCommandValidator.validate(&command).is_ok());
}
