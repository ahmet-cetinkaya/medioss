use kernel::UserId;

#[derive(Debug, Clone)]
pub struct UnfavoriteArticleCommand {
    pub user_id: UserId,
    pub article_id: i64,
}
