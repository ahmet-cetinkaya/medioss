/// Deletes one category. Refused while the category holds articles
/// (spec FR-003); no validator is needed beyond the id being an id.
#[derive(Debug, Clone)]
pub struct DeleteCategoryCommand {
    pub id: i64,
}
