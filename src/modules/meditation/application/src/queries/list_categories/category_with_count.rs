use crate::ports::Category;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CategoryWithCount {
    pub category: Category,
    pub program_count: usize,
}
