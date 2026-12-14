/// Replaces one article whole (last save wins, spec edge case) and runs the
/// article-scoped media claim/cleanup: removed embeds and a replaced cover
/// are deleted; another article's media is never touched (spec FR-018).
#[derive(Debug, Clone)]
pub struct UpdateArticleCommand {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub category_id: i64,
    pub cover_media_id: Option<i64>,
    pub body: String,
}
