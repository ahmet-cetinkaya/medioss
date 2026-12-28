use super::MoveMemberCommandValidator;
use crate::commands::move_member::MoveMemberCommand;
use crate::ports::{MemberMove, MoveDirection};

#[test]
fn accepts_the_command() {
    let command = MoveMemberCommand {
        program_id: 1,
        step: MemberMove {
            meditation_id: 2,
            direction: MoveDirection::Up,
            neighbor_id: None,
        },
    };

    assert!(MoveMemberCommandValidator.validate(&command).is_ok());
}
