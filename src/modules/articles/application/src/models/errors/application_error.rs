use crate::ports::media::ImageNormalizationError;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ApplicationError {
    #[error("input is invalid: {0}")]
    InvalidInput(&'static str),
    #[error("the requested resource was not found")]
    NotFound,
    #[error("a category with that name already exists")]
    DuplicateCategory,
    #[error("the category still contains articles")]
    CategoryInUse,
    #[error("media is claimed by another article")]
    MediaClaimedByOther,
    #[error("the uploaded bytes are not a supported media kind")]
    UnsupportedMedia,
    #[error("the payload exceeds the allowed size")]
    PayloadTooLarge,
    #[error("media processing is temporarily unavailable")]
    Busy,
    #[error("free storage is insufficient for this upload")]
    InsufficientStorage,
    #[error("media storage operation failed: {0}")]
    Storage(String),
    #[error("repository operation failed: {0}")]
    Repository(String),
}

impl From<ImageNormalizationError> for ApplicationError {
    fn from(error: ImageNormalizationError) -> Self {
        match error {
            ImageNormalizationError::InvalidPayload => Self::UnsupportedMedia,
            ImageNormalizationError::OutputTooLarge => Self::PayloadTooLarge,
            ImageNormalizationError::WorkerFailed => {
                Self::Storage("image processing failed".to_owned())
            }
            ImageNormalizationError::Busy => Self::Busy,
        }
    }
}

#[cfg(test)]
#[path = "application_error.tests.rs"]
mod tests;
