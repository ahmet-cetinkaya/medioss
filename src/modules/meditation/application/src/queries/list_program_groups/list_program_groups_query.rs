use kernel::{Continuation, PageLimit, UserId};

use crate::queries::list_programs::ProgramState;

/// How many category rows one batch of the overview holds.
pub const DEFAULT_ROWS: usize = 6;
/// How many programs each row starts with.
pub const DEFAULT_ROW_PROGRAMS: usize = 12;

#[derive(Debug, Clone)]
pub struct ListProgramGroupsQuery {
    pub user_id: UserId,
    pub limit: PageLimit,
    pub row_limit: PageLimit,
    pub after: Option<Continuation>,
    pub state: Option<ProgramState>,
}
