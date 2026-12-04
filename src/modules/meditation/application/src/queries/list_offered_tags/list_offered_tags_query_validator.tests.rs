use super::*;

#[test]
fn accepts_the_query() {
    assert_eq!(
        ListOfferedTagsQueryValidator.validate(&ListOfferedTagsQuery),
        Ok(())
    );
}
