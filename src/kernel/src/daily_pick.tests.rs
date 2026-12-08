use super::daily_index;

#[test]
fn an_empty_list_has_no_pick() {
    assert_eq!(daily_index(739_000, 0), None);
}

#[test]
fn the_pick_moves_one_step_per_day_and_wraps() {
    assert_eq!(daily_index(9, 3), Some(0));
    assert_eq!(daily_index(10, 3), Some(1));
    assert_eq!(daily_index(11, 3), Some(2));
    assert_eq!(daily_index(12, 3), Some(0));
}

#[test]
fn a_single_item_is_picked_every_day() {
    assert_eq!(daily_index(739_000, 1), Some(0));
    assert_eq!(daily_index(739_001, 1), Some(0));
}

#[test]
fn days_before_the_common_era_still_give_an_index_in_range() {
    assert_eq!(daily_index(-1, 3), Some(2));
}
