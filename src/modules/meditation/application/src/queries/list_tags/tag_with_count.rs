/// A tag with the number of meditations that carry it, for the admin list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagWithCount {
    pub id: i64,
    pub name: String,
    pub meditation_count: usize,
}
