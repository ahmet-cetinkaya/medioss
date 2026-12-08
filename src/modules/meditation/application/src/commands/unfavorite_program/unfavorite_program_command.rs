use kernel::UserId;

#[derive(Debug, Clone)]
pub struct UnfavoriteProgramCommand {
    pub user_id: UserId,
    pub program_id: i64,
}
