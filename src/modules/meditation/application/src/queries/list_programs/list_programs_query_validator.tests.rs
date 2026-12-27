use kernel::{Continuation, UserId};

use super::ListProgramsQueryValidator;
use crate::queries::list_programs::{ListProgramsQuery, ProgramOrder};
use crate::ApplicationError;

fn continuing(fields: &[&str], order: ProgramOrder) -> Result<(), ApplicationError> {
    let mut query = ListProgramsQuery::first_batch(UserId::new(1));
    query.order = order;
    query.after = Some(Continuation::new(
        fields.iter().map(|field| field.to_string()),
    ));
    ListProgramsQueryValidator.validate(&query)
}

#[test]
fn a_first_batch_is_valid() {
    let query = ListProgramsQuery::first_batch(UserId::new(1));

    assert!(ListProgramsQueryValidator.validate(&query).is_ok());
}

#[test]
fn a_continuation_of_this_list_is_valid() {
    assert!(continuing(&["", "", "Calm", "3"], ProgramOrder::Title).is_ok());
    assert!(continuing(&["Sleep", "2", "Calm", "3"], ProgramOrder::Category).is_ok());
}

#[test]
fn a_continuation_of_another_list_or_order_is_refused() {
    for (fields, order) in [
        (&["Calm", "3"][..], ProgramOrder::Title),
        (&["", "", "Calm", "x"][..], ProgramOrder::Title),
        (&["Sleep", "x", "Calm", "3"][..], ProgramOrder::Category),
        (&["Sleep", "2", "Calm", "3"][..], ProgramOrder::Title),
    ] {
        assert!(continuing(fields, order).is_err(), "{fields:?}");
    }
}
