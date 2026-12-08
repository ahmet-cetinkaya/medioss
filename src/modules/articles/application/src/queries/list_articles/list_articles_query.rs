use kernel::UserId;

/// Lists articles newest first, optionally filtered by category and an
/// ASCII case-insensitive title fragment (spec FR-010, US6). With
/// `favorites_of` set, only that user's favorite articles are listed
/// (spec 0016 FR-009).
#[derive(Debug, Clone, Default)]
pub struct ListArticlesQuery {
    pub category_id: Option<i64>,
    pub search: Option<String>,
    pub favorites_of: Option<UserId>,
}
