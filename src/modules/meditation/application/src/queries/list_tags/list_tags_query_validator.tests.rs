use kernel::Continuation;

use super::ListTagsQueryValidator;
use crate::queries::list_tags::ListTagsQuery;

#[test]
fn accepts_the_first_batch_and_refuses_an_unreadable_continuation() {
    assert!(ListTagsQueryValidator
        .validate(&ListTagsQuery::default())
        .is_ok());

    let damaged = ListTagsQuery {
        after: Some(Continuation::new(["only".to_owned()])),
        ..Default::default()
    };
    assert!(ListTagsQueryValidator.validate(&damaged).is_err());
}
