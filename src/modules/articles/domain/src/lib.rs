//! Articles domain entities and invariants.

// Each topic folder holds its type in a file of the same name
// (`article/article.rs`); that nesting is the layout convention.
#![allow(clippy::module_inception)]

pub mod article;
pub mod article_category;
pub mod article_media;
pub mod error;
pub mod text;

pub use article::{embedded_media_ids, Article};
pub use article_category::ArticleCategory;
pub use article_media::{ArticleMedia, MediaKind};
pub use error::DomainError;
pub use text::{
    excerpt, valid_body, valid_category_name, valid_description, valid_title,
    EXCERPT_SOURCE_LENGTH, MAX_BODY_LENGTH, MAX_CATEGORY_NAME_LENGTH, MAX_DESCRIPTION_LENGTH,
    MAX_EXCERPT_LENGTH, MAX_TITLE_LENGTH,
};
