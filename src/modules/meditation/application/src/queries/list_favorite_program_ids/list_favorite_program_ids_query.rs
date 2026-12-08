use kernel::UserId;

#[derive(Debug, Clone)]
pub struct ListFavoriteProgramIdsQuery {
    pub user_id: UserId,
}
