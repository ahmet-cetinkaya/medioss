use kernel::{Continuation, PageLimit, UserId};

#[derive(Debug, Clone)]
pub struct ListFavoriteMeditationsQuery {
    pub user_id: UserId,
    pub limit: PageLimit,
    pub after: Option<Continuation>,
}
