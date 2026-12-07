use super::*;

#[test]
fn test_unreadable_markers() {
    assert!(Unreadable::NOTE.starts_with('\0'));
    assert!(Unreadable::NAME.starts_with('\0'));
    assert!(Unreadable::is_unreadable(Unreadable::NOTE));
    assert!(Unreadable::is_unreadable(Unreadable::NAME));
    assert!(!Unreadable::is_unreadable("\0some text"));
    assert!(!Unreadable::is_unreadable("normal note"));
}
