use kernel::{Continuation, PageLimit};

#[derive(Debug, Clone)]
pub struct ListProgramMembersQuery {
    pub program_id: i64,
    pub after: Option<Continuation>,
    pub limit: PageLimit,
}
