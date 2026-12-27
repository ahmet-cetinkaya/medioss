use kernel::Continuation;

use super::ListOfferedTagsQueryValidator;
use crate::queries::list_offered_tags::ListOfferedTagsQuery;

#[test]
fn accepts_the_first_batch_and_refuses_an_unreadable_continuation() {
    assert!(ListOfferedTagsQueryValidator
        .validate(&ListOfferedTagsQuery::default())
        .is_ok());

    let damaged = ListOfferedTagsQuery {
        after: Some(Continuation::new(["only".to_owned()])),
        ..Default::default()
    };
    assert!(ListOfferedTagsQueryValidator.validate(&damaged).is_err());
}
