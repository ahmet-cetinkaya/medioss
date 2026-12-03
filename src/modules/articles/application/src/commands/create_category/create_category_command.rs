/// Creates a flat article category with a case-insensitively unique name.
#[derive(Debug, Clone)]
pub struct CreateCategoryCommand {
    pub name: String,
}
