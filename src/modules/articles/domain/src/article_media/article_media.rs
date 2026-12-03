use crate::error::DomainError;
use chrono::{DateTime, Utc};

/// The kind of an uploaded article medium. Stored as TEXT; the values are
/// the wire strings the upload API accepts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Image,
    Audio,
    Video,
}

impl MediaKind {
    pub fn as_str(self) -> &'static str {
        match self {
            MediaKind::Image => "image",
            MediaKind::Audio => "audio",
            MediaKind::Video => "video",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "image" => Some(MediaKind::Image),
            "audio" => Some(MediaKind::Audio),
            "video" => Some(MediaKind::Video),
            _ => None,
        }
    }
}

pub const MAX_MEDIA_KIND_LENGTH: usize = 5;

/// One uploaded blob (a cover or a body embed). `article_id` is `None`
/// until a save claims it; the claim is exclusive to one article.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArticleMedia {
    pub id: i64,
    pub article_id: Option<i64>,
    pub kind: MediaKind,
    pub storage_key: String,
    pub content_type: String,
    pub byte_size: i64,
    pub created_at: DateTime<Utc>,
}

impl ArticleMedia {
    pub fn new(
        id: i64,
        article_id: Option<i64>,
        kind: MediaKind,
        storage_key: &str,
        content_type: &str,
        byte_size: i64,
        created_at: DateTime<Utc>,
    ) -> Result<Self, DomainError> {
        let storage_key = storage_key.trim();
        if storage_key.is_empty() {
            return Err(DomainError::InvalidStorageKey);
        }
        let content_type = content_type.trim();
        if content_type.is_empty() {
            return Err(DomainError::InvalidContentType);
        }
        if byte_size <= 0 {
            return Err(DomainError::InvalidByteSize);
        }
        Ok(Self {
            id,
            article_id,
            kind,
            storage_key: storage_key.to_owned(),
            content_type: content_type.to_owned(),
            byte_size,
            created_at,
        })
    }
}

#[cfg(test)]
#[path = "article_media.tests.rs"]
mod tests;
