use super::*;

#[test]
fn refuses_a_non_positive_id() {
    assert_eq!(
        DeleteTagCommandValidator.validate(&DeleteTagCommand { tag_id: 0 }),
        Err(ApplicationError::InvalidInput("tag id must be positive"))
    );
    assert_eq!(
        DeleteTagCommandValidator.validate(&DeleteTagCommand { tag_id: 1 }),
        Ok(())
    );
}
