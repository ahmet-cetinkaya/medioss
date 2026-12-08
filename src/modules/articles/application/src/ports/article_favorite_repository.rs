use std::collections::HashSet;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use kernel::UserId;

/// Persists each user's favorite articles. Every read and write is
/// user-scoped: one user's favorites are invisible to every other user.
#[async_trait]
pub trait ArticleFavoriteRepository: Send + Sync {
    /// Marks an article as a favorite; a repeat call keeps the original
    /// favorited-at time and still succeeds.
    async fn add(
        &self,
        user_id: UserId,
        article_id: i64,
        created_at: DateTime<Utc>,
    ) -> Result<(), String>;

    /// Removes a favorite; `false` when it was not a favorite.
    async fn remove(&self, user_id: UserId, article_id: i64) -> Result<bool, String>;

    /// Lists the user's favorite article identifiers, most recently
    /// favorited first (`created_at` DESC, then article id DESC).
    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<i64>, String>;

    /// The user's favorite article identifiers as a set, for decorating
    /// many articles with one read.
    async fn ids_for_user(&self, user_id: UserId) -> Result<HashSet<i64>, String>;

    /// Deletes every favorite of one article (article delete);
    /// returns the number removed.
    async fn delete_for_article(&self, article_id: i64) -> Result<u64, String>;

    /// Deletes every favorite of one user (account deletion path); returns
    /// the number removed.
    async fn delete_all_for_user(&self, user_id: UserId) -> Result<u64, String>;
}
