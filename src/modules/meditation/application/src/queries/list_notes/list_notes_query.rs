use kernel::{Continuation, PageLimit, UserId};
#[derive(Debug, Clone)]
pub struct ListNotesQuery {
    pub user_id: UserId,
    pub meditation_id: i64,
    pub after: Option<Continuation>,
    pub limit: PageLimit,
}
