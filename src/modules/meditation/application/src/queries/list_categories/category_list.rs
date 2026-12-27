use kernel::Page;

use super::CategoryWithCount;

/// One batch of categories, with the number of programs in none of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryList {
    pub page: Page<CategoryWithCount>,
    pub uncategorized_count: usize,
}
