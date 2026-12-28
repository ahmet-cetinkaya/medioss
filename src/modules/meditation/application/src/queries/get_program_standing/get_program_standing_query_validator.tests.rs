use super::GetProgramStandingQueryValidator;
use crate::queries::get_program_standing::GetProgramStandingQuery;
use crate::test_support::user_a;

#[test]
fn accepts_the_query() {
    let query = GetProgramStandingQuery {
        user_id: user_a(),
        program_id: 1,
    };

    assert!(GetProgramStandingQueryValidator.validate(&query).is_ok());
}
