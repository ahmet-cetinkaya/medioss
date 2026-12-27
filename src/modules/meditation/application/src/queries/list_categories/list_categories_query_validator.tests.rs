use kernel::Continuation;

use super::ListCategoriesQueryValidator;
use crate::queries::list_categories::ListCategoriesQuery;

fn continuing(fields: &[&str]) -> ListCategoriesQuery {
    ListCategoriesQuery {
        after: Some(Continuation::new(
            fields.iter().map(|field| field.to_string()),
        )),
        ..ListCategoriesQuery::default()
    }
}

#[test]
fn a_first_batch_and_a_continuation_of_this_list_are_valid() {
    assert!(ListCategoriesQueryValidator
        .validate(&ListCategoriesQuery::default())
        .is_ok());
    assert!(ListCategoriesQueryValidator
        .validate(&continuing(&["Sleep", "2"]))
        .is_ok());
}

#[test]
fn a_continuation_of_another_list_is_refused() {
    for fields in [&["Sleep"][..], &["Sleep", "x"][..]] {
        assert!(
            ListCategoriesQueryValidator
                .validate(&continuing(fields))
                .is_err(),
            "{fields:?}"
        );
    }
}
