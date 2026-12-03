/// Renames one category; the new name must stay case-insensitively unique.
#[derive(Debug, Clone)]
pub struct RenameCategoryCommand {
    pub id: i64,
    pub name: String,
}
