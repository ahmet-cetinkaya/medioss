use kernel::UserId;

#[derive(Debug, Clone)]
pub struct ListFavoriteProgramsQuery {
    pub user_id: UserId,
}
