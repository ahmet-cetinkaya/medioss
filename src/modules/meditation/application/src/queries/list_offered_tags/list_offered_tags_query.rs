use kernel::{Continuation, PageLimit};

#[derive(Debug, Clone, Default)]
pub struct ListOfferedTagsQuery {
    pub limit: PageLimit,
    pub after: Option<Continuation>,
}
