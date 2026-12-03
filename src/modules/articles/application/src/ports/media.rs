use super::staged_upload::StagedMedia;
use async_trait::async_trait;
use futures_io::AsyncRead;

/// The sniffed media format of an upload, with the stored extension and
/// content type the caller must persist for those bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SniffedMedia {
    /// JPEG/PNG/WebP raster input, accepted for image uploads.
    Image,
    Mp3,
    Ogg,
    Wav,
    Flac,
    Mp4,
    Webm,
}

impl SniffedMedia {
    pub fn extension(self) -> &'static str {
        match self {
            SniffedMedia::Image => "webp",
            SniffedMedia::Mp3 => "mp3",
            SniffedMedia::Ogg => "ogg",
            SniffedMedia::Wav => "wav",
            SniffedMedia::Flac => "flac",
            SniffedMedia::Mp4 => "mp4",
            SniffedMedia::Webm => "webm",
        }
    }

    /// The content type for stored bytes. Images are stored normalized to
    /// WebP, so an accepted image upload always stores `image/webp`.
    pub fn content_type(self) -> &'static str {
        match self {
            SniffedMedia::Image => "image/webp",
            SniffedMedia::Mp3 => "audio/mpeg",
            SniffedMedia::Ogg => "audio/ogg",
            SniffedMedia::Wav => "audio/wav",
            SniffedMedia::Flac => "audio/flac",
            SniffedMedia::Mp4 => "video/mp4",
            SniffedMedia::Webm => "video/webm",
        }
    }

    pub fn kind(self) -> articles_domain::MediaKind {
        match self {
            SniffedMedia::Image => articles_domain::MediaKind::Image,
            SniffedMedia::Mp3 | SniffedMedia::Ogg | SniffedMedia::Wav | SniffedMedia::Flac => {
                articles_domain::MediaKind::Audio
            }
            SniffedMedia::Mp4 | SniffedMedia::Webm => articles_domain::MediaKind::Video,
        }
    }
}

/// Magic-byte sniffing of the staged upload's first bytes.
#[async_trait]
pub trait MediaSniffer: Send + Sync {
    async fn sniff(&self, bytes: &[u8]) -> Option<SniffedMedia>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum ImageNormalizationError {
    #[error("image payload is invalid")]
    InvalidPayload,
    #[error("image output exceeds the allowed size")]
    OutputTooLarge,
    #[error("image processing worker failed")]
    WorkerFailed,
    #[error("image processing is busy")]
    Busy,
}

#[async_trait]
pub trait ImageNormalizer: Send + Sync {
    /// Convert validated raster input into bounded WebP bytes before any
    /// dependent storage or database writes occur.
    async fn normalize(&self, bytes: Vec<u8>) -> Result<Vec<u8>, ImageNormalizationError>;
}

pub struct BlobReader(pub Box<dyn AsyncRead + Send + Unpin>);

#[async_trait]
pub trait BlobStore: Send + Sync {
    /// Promotes a staged file into the store under `folder`/`stem`.`ext`,
    /// returning the opaque storage key.
    async fn put_staged(
        &self,
        media: &StagedMedia,
        folder: &str,
        stem: &str,
        ext: &str,
    ) -> Result<String, String>;
    /// Writes in-memory bytes (normalized images) into the store.
    async fn put_bytes(
        &self,
        folder: &str,
        stem: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<String, String>;
    async fn open(&self, key: &str) -> Result<BlobReader, String>;
    /// Length and a ranged read of the bytes at `key`.
    async fn open_range(
        &self,
        key: &str,
        start: u64,
        length: u64,
    ) -> Result<(BlobReader, u64), String>;
    async fn size(&self, key: &str) -> Result<u64, String>;
    async fn delete(&self, key: &str) -> Result<(), String>;
}

#[cfg(test)]
#[path = "media.tests.rs"]
mod tests;
