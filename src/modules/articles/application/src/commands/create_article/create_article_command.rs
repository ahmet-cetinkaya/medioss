/// Creates one article. The save claims every referenced medium
/// (`media://` ids in the body plus the cover) and deletes this article's
/// media that fell outside the referenced set (spec FR-018).
#[derive(Debug, Clone)]
pub struct CreateArticleCommand {
    pub title: String,
    pub description: String,
    pub category_id: i64,
    pub cover_media_id: Option<i64>,
    pub body: String,
}
