use super::*;

#[test]
fn the_share_decides_the_state() {
    for (progress, state) in [
        (0.0, ProgramState::NotStarted),
        (0.01, ProgramState::InProgress),
        (0.99, ProgramState::InProgress),
        (1.0, ProgramState::Completed),
    ] {
        assert_eq!(ProgramState::of(progress), state, "{progress}");
    }
}
