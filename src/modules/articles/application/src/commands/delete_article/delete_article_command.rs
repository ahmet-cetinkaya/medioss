/// Deletes one article with all of its media rows and blobs
/// (spec FR-017). Idempotent on retry after a partial failure.
#[derive(Debug, Clone)]
pub struct DeleteArticleCommand {
    pub id: i64,
}
