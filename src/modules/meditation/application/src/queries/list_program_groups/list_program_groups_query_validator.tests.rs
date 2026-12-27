use kernel::{Continuation, PageLimit, UserId};

use super::ListProgramGroupsQueryValidator;
use crate::queries::list_program_groups::ListProgramGroupsQuery;

fn query(after: Option<&[&str]>) -> ListProgramGroupsQuery {
    ListProgramGroupsQuery {
        user_id: UserId::new(1),
        limit: PageLimit::default(),
        row_limit: PageLimit::default(),
        after: after.map(|fields| Continuation::new(fields.iter().map(|field| field.to_string()))),
        state: None,
    }
}

#[test]
fn a_first_batch_and_a_continuation_of_this_list_are_valid() {
    assert!(ListProgramGroupsQueryValidator
        .validate(&query(None))
        .is_ok());
    assert!(ListProgramGroupsQueryValidator
        .validate(&query(Some(&["Sleep", "2"])))
        .is_ok());
}

#[test]
fn a_continuation_of_another_list_is_refused() {
    for fields in [
        &["Sleep"][..],
        &["Sleep", "x"][..],
        &["", "", "Calm", "3"][..],
    ] {
        assert!(
            ListProgramGroupsQueryValidator
                .validate(&query(Some(fields)))
                .is_err(),
            "{fields:?}"
        );
    }
}
