use articles_domain::{Article, ArticleCategory, ArticleMedia};
use chrono::{DateTime, Utc};

/// New-article fields for `ArticleRepository::create`.
#[derive(Debug, Clone)]
pub struct ArticleRecord {
    pub title: String,
    pub description: String,
    pub category_id: i64,
    pub cover_media_id: Option<i64>,
    pub body: String,
    pub now: DateTime<Utc>,
}

/// New-media fields for `MediaRepository::create`.
#[derive(Debug, Clone)]
pub struct ArticleMediaRecord {
    pub kind: articles_domain::MediaKind,
    pub storage_key: String,
    pub content_type: String,
    pub byte_size: i64,
    pub now: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CategoryDelete {
    Deleted,
    NotFound,
    InUse,
}

/// Outcome of the article-scoped claim/cleanup that runs on every article
/// save (spec FR-018): what was claimed, and what was deleted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaClaim {
    pub claimed_ids: Vec<i64>,
    pub deleted_ids: Vec<i64>,
    /// Storage keys of the deleted rows, so the caller can remove the files.
    pub deleted_keys: Vec<String>,
}

/// Why a claim cannot proceed for one referenced medium.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ClaimObjection {
    UnknownMedia,
    ClaimedByOtherArticle,
}

/// Outcome of `ArticleRepository::save`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArticleSave {
    Saved {
        article: Article,
        /// Storage keys of media rows the save removed, for file cleanup.
        removed_keys: Vec<String>,
    },
    /// A referenced medium is unknown or belongs to another article; nothing
    /// was written.
    MediaRejected(Vec<(i64, ClaimObjection)>),
    /// `id` named an article that does not exist.
    NotFound,
}

#[async_trait::async_trait]
pub trait CategoryRepository: Send + Sync {
    /// Case-insensitive duplicate detection happens inside this call, in the
    /// same transaction as the insert, and reports `false` for a free name.
    async fn name_taken(&self, name: &str) -> Result<bool, String>;
    async fn list(&self) -> Result<Vec<ArticleCategory>, String>;
    async fn find(&self, id: i64) -> Result<Option<ArticleCategory>, String>;
    async fn create(&self, name: &str) -> Result<ArticleCategory, String>;
    async fn rename(&self, id: i64, name: &str) -> Result<Option<ArticleCategory>, String>;
    async fn article_count(&self, id: i64) -> Result<i64, String>;
    async fn delete(&self, id: i64) -> Result<CategoryDelete, String>;
}

#[async_trait::async_trait]
pub trait ArticleRepository: Send + Sync {
    async fn find(&self, id: i64) -> Result<Option<Article>, String>;
    async fn create(&self, record: ArticleRecord) -> Result<Article, String>;
    async fn update(&self, id: i64, record: ArticleRecord) -> Result<Option<Article>, String>;
    /// Writes the article (a create when `id` is `None`) and claims or cleans
    /// its media in one transaction, so a failure leaves both untouched.
    async fn save(
        &self,
        id: Option<i64>,
        record: ArticleRecord,
        referenced_media: &[i64],
    ) -> Result<ArticleSave, String>;
    /// Deletes the article row; media rows are the caller's responsibility.
    async fn delete(&self, id: i64) -> Result<bool, String>;
    /// Newest first (spec FR-010); `category_id`/`search` filter when given.
    /// Listed articles carry an empty body; use `find` for the full text.
    /// `search` is an ASCII case-insensitive title substring (spec US6).
    async fn list(
        &self,
        category_id: Option<i64>,
        search: Option<&str>,
    ) -> Result<Vec<Article>, String>;
    /// How many articles exist.
    async fn count(&self) -> Result<u64, String>;
    /// The article at `index` when all articles are ordered by id, without
    /// reading the others; a summary like `list` (the body is cut short). `None` past the end.
    async fn nth_by_id(&self, index: u64) -> Result<Option<Article>, String>;
}

#[async_trait::async_trait]
pub trait MediaRepository: Send + Sync {
    async fn find(&self, id: i64) -> Result<Option<ArticleMedia>, String>;
    /// Media of one article, ordered by id.
    async fn list_for_article(&self, article_id: i64) -> Result<Vec<ArticleMedia>, String>;
    async fn create(&self, record: ArticleMediaRecord) -> Result<ArticleMedia, String>;
    /// Claims the given media for one article and deletes this article's
    /// media that fell outside `keep_ids`. `claim_ids` must be a subset of
    /// `keep_ids`. Runs in one transaction; reports per-id objections for
    /// media that are unknown or claimed by another article.
    async fn claim_and_cleanup(
        &self,
        article_id: i64,
        claim_ids: &[i64],
        keep_ids: &[i64],
    ) -> Result<Result<MediaClaim, Vec<(i64, ClaimObjection)>>, String>;
    /// Every unclaimed medium older than `before`; the TTL sweep's input.
    async fn unclaimed_before(&self, before: DateTime<Utc>) -> Result<Vec<ArticleMedia>, String>;
    async fn delete(&self, id: i64) -> Result<bool, String>;
    /// Deletes the medium only while no article has claimed it; false when it
    /// was claimed (or removed) in the meantime.
    async fn delete_unclaimed(&self, id: i64) -> Result<bool, String>;
}
