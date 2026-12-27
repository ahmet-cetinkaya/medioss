use kernel::Continuation;

use super::{name_continuation, name_cursor};

#[test]
fn reads_back_what_it_hands_out() {
    let continuation = name_continuation("Sakin.Nefes", 7);

    let cursor = name_cursor(Some(&continuation)).unwrap();

    assert_eq!(cursor, Some(("Sakin.Nefes".to_owned(), 7)));
}

#[test]
fn refuses_the_continuation_of_another_list() {
    for fields in [
        vec!["only"],
        vec!["name", "not a number"],
        vec!["a", "1", "b"],
    ] {
        let continuation = Continuation::new(fields.iter().map(|field| (*field).to_owned()));

        assert!(name_cursor(Some(&continuation)).is_err(), "{fields:?}");
    }
}
