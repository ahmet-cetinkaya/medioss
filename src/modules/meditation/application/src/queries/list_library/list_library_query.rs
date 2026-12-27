use kernel::{Continuation, PageLimit};

use super::LibraryMembership;

#[derive(Debug, Clone, Default)]
pub struct ListLibraryQuery {
    pub query: Option<String>,
    /// Tag ids the member chose; unknown or unoffered ids are ignored.
    pub tag_ids: Vec<i64>,
    pub membership: LibraryMembership,
    pub limit: PageLimit,
    pub after: Option<Continuation>,
}
