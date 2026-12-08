use kernel::UserId;

#[derive(Debug, Clone)]
pub struct FavoriteProgramCommand {
    pub user_id: UserId,
    pub program_id: i64,
}
