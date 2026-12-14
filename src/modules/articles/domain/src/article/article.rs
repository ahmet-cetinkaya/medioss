use crate::error::DomainError;
use crate::text::{valid_body, valid_description, valid_title};
use chrono::{DateTime, Utc};

/// One published article. Saved articles are visible (no draft state,
/// spec FR-009); ordering is newest first by `created_at` (FR-010).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Article {
    pub id: i64,
    pub title: String,
    pub description: String,
    pub category_id: i64,
    pub cover_media_id: Option<i64>,
    pub body: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Article {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: i64,
        title: &str,
        description: &str,
        category_id: i64,
        cover_media_id: Option<i64>,
        body: &str,
        created_at: DateTime<Utc>,
        updated_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        Ok(Self {
            id,
            title: valid_title(title)?,
            description: valid_description(description)?,
            category_id,
            cover_media_id,
            body: valid_body(body)?,
            created_at,
            updated_at,
        })
    }
}

/// Every `media://<id>` referenced by a markdown body, in order of first
/// appearance. The claim/cleanup rule on save works over this set plus the
/// cover id (spec FR-018).
pub fn embedded_media_ids(body: &str) -> Vec<i64> {
    let mut ids: Vec<i64> = Vec::new();
    let mut rest = body;
    while let Some(start) = rest.find("media://") {
        rest = &rest[start + "media://".len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            continue;
        }
        let id: i64 = digits.parse().unwrap_or(0);
        if id > 0 && !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

#[cfg(test)]
#[path = "article.tests.rs"]
mod tests;
