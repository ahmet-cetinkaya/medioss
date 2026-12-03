/// Lists articles newest first, optionally filtered by category and an
/// ASCII case-insensitive title fragment (spec FR-010, US6).
#[derive(Debug, Clone, Default)]
pub struct ListArticlesQuery {
    pub category_id: Option<i64>,
    pub search: Option<String>,
}
