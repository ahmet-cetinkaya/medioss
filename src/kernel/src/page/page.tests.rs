use super::*;

fn limit(size: usize) -> PageLimit {
    PageLimit::new(size).expect("valid size")
}

fn key_of(number: &u32) -> Continuation {
    Continuation::new([number.to_string()])
}

#[test]
fn a_batch_with_more_behind_it_continues_after_its_last_item() {
    let page = Page::take(1..=5, limit(2), key_of);

    assert_eq!(page.items, [1, 2]);
    assert_eq!(page.next, Some(key_of(&2)));
}

#[test]
fn a_list_that_ends_on_the_batch_boundary_has_no_next() {
    let page = Page::take(1..=2, limit(2), key_of);

    assert_eq!(page.items, [1, 2]);
    assert_eq!(page.next, None);
}

#[test]
fn an_empty_list_is_an_empty_last_batch() {
    let page = Page::take(Vec::<u32>::new(), limit(2), key_of);

    assert!(page.items.is_empty());
    assert_eq!(page.next, None);
}

#[test]
fn mapping_keeps_the_continuation() {
    let page = Page::take(1..=3, limit(1), key_of).map(|number| number * 10);

    assert_eq!(page.items, [10]);
    assert_eq!(page.next, Some(key_of(&1)));
}
