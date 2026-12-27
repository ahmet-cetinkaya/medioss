/// Which category's programs a list holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryFilter {
    Category(i64),
    /// Programs without a category.
    Uncategorized,
}
