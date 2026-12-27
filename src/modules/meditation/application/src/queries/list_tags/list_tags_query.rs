use kernel::{Continuation, PageLimit};

#[derive(Debug, Clone, Default)]
pub struct ListTagsQuery {
    pub limit: PageLimit,
    pub after: Option<Continuation>,
}
