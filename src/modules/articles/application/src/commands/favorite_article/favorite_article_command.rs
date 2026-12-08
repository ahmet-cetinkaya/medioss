use kernel::UserId;

#[derive(Debug, Clone)]
pub struct FavoriteArticleCommand {
    pub user_id: UserId,
    pub article_id: i64,
}
