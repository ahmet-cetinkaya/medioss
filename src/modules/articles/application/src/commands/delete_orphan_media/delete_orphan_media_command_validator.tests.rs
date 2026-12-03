use super::*;

#[test]
fn rejects_nonpositive_id() {
    assert_eq!(
        DeleteOrphanMediaCommandValidator.validate(&DeleteOrphanMediaCommand { id: -1 }),
        Err(ApplicationError::InvalidInput("id"))
    );
}
