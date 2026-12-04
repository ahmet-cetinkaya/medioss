use std::collections::HashMap;

use async_trait::async_trait;

/// A label the admin puts on meditations. `folded_name` is the unique
/// comparison form (see `meditation_domain::TagName::folded`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tag {
    pub id: i64,
    pub name: String,
    pub folded_name: String,
}

/// A failure while writing a tag name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TagWriteError {
    Duplicate,
    Repository(String),
}

/// Persists tags and their links to meditations.
#[async_trait]
pub trait TagRepository: Send + Sync {
    /// Inserts a tag; `Duplicate` when another tag has the same folded name.
    async fn insert(&self, name: String, folded_name: String) -> Result<Tag, TagWriteError>;

    /// Renames a tag; `Ok(false)` when the identifier is unknown.
    async fn rename(
        &self,
        id: i64,
        name: String,
        folded_name: String,
    ) -> Result<bool, TagWriteError>;

    async fn find_by_id(&self, id: i64) -> Result<Option<Tag>, String>;

    /// Lists every tag, ordered by folded name.
    async fn list_all(&self) -> Result<Vec<Tag>, String>;

    /// Deletes a tag row (links are removed first by the caller); `false`
    /// when the identifier is unknown.
    async fn delete(&self, id: i64) -> Result<bool, String>;

    /// Replaces the tags of one meditation with exactly `tag_ids`.
    async fn set_for_meditation(&self, meditation_id: i64, tag_ids: &[i64]) -> Result<(), String>;

    /// Every link as `meditation_id -> tag ids`, for decorating a list with
    /// one read.
    async fn links_by_meditation(&self) -> Result<HashMap<i64, Vec<i64>>, String>;

    /// Removes every link of one meditation; returns the number removed.
    async fn delete_links_for_meditation(&self, meditation_id: i64) -> Result<u64, String>;

    /// Removes every link of one tag; returns the number removed.
    async fn delete_links_for_tag(&self, tag_id: i64) -> Result<u64, String>;
}
