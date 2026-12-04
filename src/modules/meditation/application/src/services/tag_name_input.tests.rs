use super::parse_tag_name;
use crate::ApplicationError;

#[test]
fn accepts_a_plain_name() {
    assert_eq!(parse_tag_name(" Sleep ").unwrap().as_str(), "Sleep");
}

#[test]
fn names_the_reason_for_each_refusal() {
    let cases = [
        ("  ", "tag name must not be empty"),
        (&"a".repeat(41), "tag name must be at most 40 characters"),
        (
            "a\u{7}b",
            "tag name must not contain control or invisible characters",
        ),
    ];
    for (raw, reason) in cases {
        assert_eq!(
            parse_tag_name(raw).err(),
            Some(ApplicationError::InvalidInput(reason))
        );
    }
}
