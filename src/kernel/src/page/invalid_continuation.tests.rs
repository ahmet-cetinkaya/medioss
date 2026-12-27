use super::*;

#[test]
fn it_says_what_was_wrong_without_repeating_the_text() {
    assert_eq!(
        InvalidContinuation.to_string(),
        "unreadable list continuation"
    );
}
