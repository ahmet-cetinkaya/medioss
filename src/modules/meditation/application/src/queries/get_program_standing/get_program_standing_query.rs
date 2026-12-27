use kernel::UserId;

#[derive(Debug, Clone, Copy)]
pub struct GetProgramStandingQuery {
    pub user_id: UserId,
    pub program_id: i64,
}
