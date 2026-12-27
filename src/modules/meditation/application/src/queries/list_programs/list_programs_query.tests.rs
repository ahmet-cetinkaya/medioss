use kernel::UserId;

use super::*;

#[test]
fn a_first_batch_narrows_nothing() {
    let query = ListProgramsQuery::first_batch(UserId::new(1));

    assert_eq!(query.limit.get(), 50);
    assert_eq!(query.order, ProgramOrder::Title);
    assert!(query.after.is_none() && query.state.is_none() && query.category.is_none());
    assert!(query.search.is_none() && query.not_containing.is_none());
}
