use super::{UnfavoriteArticleCommand, UnfavoriteArticleCommandValidator};
use crate::test_support::user_a;

#[test]
fn accepts_any_command_because_there_is_no_input_rule() {
    let command = UnfavoriteArticleCommand {
        user_id: user_a(),
        article_id: 1,
    };

    assert!(UnfavoriteArticleCommandValidator.validate(&command).is_ok());
}
