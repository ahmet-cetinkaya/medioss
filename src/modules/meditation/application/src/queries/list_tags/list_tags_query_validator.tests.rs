use super::*;

#[test]
fn accepts_the_query() {
    assert_eq!(ListTagsQueryValidator.validate(&ListTagsQuery), Ok(()));
}
