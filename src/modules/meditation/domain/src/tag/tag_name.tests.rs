use super::*;

fn folded(raw: &str) -> String {
    TagName::parse(raw).expect("valid").folded()
}

#[test]
fn trims_and_collapses_whitespace() {
    assert_eq!(
        TagName::parse("  Deep   sleep ").unwrap().as_str(),
        "Deep sleep"
    );
}

#[test]
fn rejects_empty_blank_long_and_control_names() {
    assert_eq!(TagName::parse(""), Err(TagNameError::Empty));
    assert_eq!(TagName::parse("   "), Err(TagNameError::Empty));
    assert_eq!(TagName::parse(&"a".repeat(41)), Err(TagNameError::TooLong));
    assert_eq!(
        TagName::parse("a\u{0007}b"),
        Err(TagNameError::ControlCharacter)
    );
    assert_eq!(TagName::parse("a\nb"), Err(TagNameError::ControlCharacter));
}

#[test]
fn accepts_exactly_the_maximum_length_and_counts_characters() {
    assert!(TagName::parse(&"a".repeat(40)).is_ok());
    assert!(TagName::parse(&"ş".repeat(40)).is_ok());
    assert!(TagName::parse("🙂 calm").is_ok());
}

#[test]
fn case_and_whitespace_do_not_make_a_new_tag() {
    assert_eq!(folded("Sleep"), folded("sleep"));
    assert_eq!(folded("Sleep"), folded(" SLEEP "));
}

#[test]
fn diacritics_do_not_make_a_new_tag() {
    assert_eq!(folded("Sleep"), folded("Sleép"));
}

#[test]
fn turkish_dotted_and_dotless_i_are_the_same_as_i() {
    assert_eq!(folded("ISIK"), folded("ışık"));
    assert_eq!(folded("İyi"), folded("iyi"));
    assert_eq!(folded("ıslak"), folded("ISLAK"));
}

#[test]
fn different_words_stay_different() {
    assert_ne!(folded("Sleep"), folded("Focus"));
}

#[test]
fn invisible_characters_are_refused() {
    for raw in [
        "Sle\u{200B}ep",
        "Sle\u{00AD}ep",
        "\u{202E}Sleep",
        "\u{FEFF}Sleep",
    ] {
        assert_eq!(TagName::parse(raw), Err(TagNameError::ControlCharacter));
    }
}
