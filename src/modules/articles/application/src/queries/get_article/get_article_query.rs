/// One article's reading view: the article, its media index, and the
/// `media://` ids the body references that no longer resolve (spec FR-011,
/// FR-015 adjacency).
#[derive(Debug, Clone)]
pub struct GetArticleQuery {
    pub id: i64,
}
