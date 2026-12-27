use super::*;

#[test]
fn a_size_from_one_to_the_maximum_is_accepted() {
    assert_eq!(PageLimit::new(1).map(PageLimit::get), Some(1));
    assert_eq!(PageLimit::new(100).map(PageLimit::get), Some(100));
}

#[test]
fn a_size_outside_the_range_is_refused() {
    assert_eq!(PageLimit::new(0), None);
    assert_eq!(PageLimit::new(101), None);
}

#[test]
fn a_request_without_a_size_gets_the_default() {
    assert_eq!(PageLimit::default().get(), 50);
}
