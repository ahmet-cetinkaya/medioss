use crate::article_media::MAX_MEDIA_KIND_LENGTH;
use crate::text::{
    MAX_BODY_LENGTH, MAX_CATEGORY_NAME_LENGTH, MAX_DESCRIPTION_LENGTH, MAX_TITLE_LENGTH,
};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("category name must be non-empty and at most {MAX_CATEGORY_NAME_LENGTH} characters")]
    InvalidCategoryName,
    #[error("title must be non-empty and at most {MAX_TITLE_LENGTH} characters")]
    InvalidTitle,
    #[error("description must be at most {MAX_DESCRIPTION_LENGTH} characters")]
    InvalidDescription,
    #[error("body must be at most {MAX_BODY_LENGTH} characters")]
    InvalidBody,
    #[error("media kind must be one of image, audio, video (at most {MAX_MEDIA_KIND_LENGTH} characters)")]
    InvalidMediaKind,
    #[error("storage key must be non-empty")]
    InvalidStorageKey,
    #[error("content type must be non-empty")]
    InvalidContentType,
    #[error("media byte size must be positive")]
    InvalidByteSize,
}
