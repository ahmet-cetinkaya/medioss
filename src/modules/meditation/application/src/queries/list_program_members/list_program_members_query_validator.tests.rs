use kernel::PageLimit;

use super::ListProgramMembersQueryValidator;
use crate::queries::list_program_members::ListProgramMembersQuery;

#[test]
fn accepts_the_query() {
    let query = ListProgramMembersQuery {
        program_id: 1,
        after: None,
        limit: PageLimit::default(),
    };

    assert!(ListProgramMembersQueryValidator.validate(&query).is_ok());
}
