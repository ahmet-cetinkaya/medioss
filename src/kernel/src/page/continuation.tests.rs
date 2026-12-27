use super::*;

#[test]
fn turkish_and_empty_fields_round_trip() {
    let key = Continuation::new([
        "Işık ve İyi uyku.".to_string(),
        String::new(),
        "7".to_string(),
    ]);

    let parsed = Continuation::parse(&key.encode()).expect("own text parses");

    assert_eq!(parsed.fields::<3>(), Ok(["Işık ve İyi uyku.", "", "7"]));
}

#[test]
fn the_text_is_safe_in_a_header() {
    let text = Continuation::new(["a b\r\n\"".to_string(), "ğ".to_string()]).encode();

    assert!(text
        .bytes()
        .all(|byte| byte.is_ascii_hexdigit() || byte == b'.'));
}

#[test]
fn damaged_text_is_refused() {
    for text in ["", "4", "zz", "4g", "+1", "41 ", "c3", "ff", "41.4"] {
        assert_eq!(
            Continuation::parse(text),
            Err(InvalidContinuation),
            "{text:?}"
        );
    }
}

#[test]
fn a_key_with_another_field_count_is_refused() {
    let key = Continuation::new(["Calm".to_string(), "3".to_string()]);

    assert_eq!(key.fields::<1>(), Err(InvalidContinuation));
    assert_eq!(key.fields::<4>(), Err(InvalidContinuation));
}
