use kernel::{Continuation, PageLimit};

#[derive(Debug, Clone, Default)]
pub struct ListCategoriesQuery {
    pub limit: PageLimit,
    pub after: Option<Continuation>,
}
