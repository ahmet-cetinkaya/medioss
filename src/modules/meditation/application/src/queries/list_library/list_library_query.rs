#[derive(Debug, Clone)]
pub struct ListLibraryQuery {
    pub query: Option<String>,
    /// Tag ids the member chose; unknown or unoffered ids are ignored.
    pub tag_ids: Vec<i64>,
}
