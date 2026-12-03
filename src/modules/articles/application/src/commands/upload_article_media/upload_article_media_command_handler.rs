use std::sync::Arc;

use super::upload_article_media_command::UploadArticleMediaCommand;
use super::upload_article_media_command_validator::UploadArticleMediaCommandValidator;
use crate::ports::media::{BlobStore, ImageNormalizer, MediaSniffer, SniffedMedia};
use crate::ports::staged_upload::UploadStaging;
use crate::ports::{ArticleMediaRecord, CommandHandler, MediaRepository};
use crate::ApplicationError;
use articles_domain::ArticleMedia;

/// Where article media lives in the blob store.
pub const MEDIA_FOLDER: &str = "articles";

pub struct UploadArticleMediaCommandHandler {
    staging: Arc<dyn UploadStaging>,
    sniffer: Arc<dyn MediaSniffer>,
    normalizer: Arc<dyn ImageNormalizer>,
    blobs: Arc<dyn BlobStore>,
    media: Arc<dyn MediaRepository>,
    validator: UploadArticleMediaCommandValidator,
}

impl UploadArticleMediaCommandHandler {
    pub fn new(
        staging: Arc<dyn UploadStaging>,
        sniffer: Arc<dyn MediaSniffer>,
        normalizer: Arc<dyn ImageNormalizer>,
        blobs: Arc<dyn BlobStore>,
        media: Arc<dyn MediaRepository>,
    ) -> Self {
        Self {
            staging,
            sniffer,
            normalizer,
            blobs,
            media,
            validator: Default::default(),
        }
    }
}

#[async_trait::async_trait]
impl CommandHandler<UploadArticleMediaCommand> for UploadArticleMediaCommandHandler {
    type Output = ArticleMedia;

    async fn handle(
        &self,
        command: UploadArticleMediaCommand,
    ) -> Result<Self::Output, ApplicationError> {
        self.validator.validate(&command)?;
        let sniffed = self
            .sniffer
            .sniff(&command.sniff_bytes)
            .await
            .ok_or(ApplicationError::UnsupportedMedia)?;
        if sniffed.kind() != command.declared_kind {
            return Err(ApplicationError::UnsupportedMedia);
        }
        let stored = if sniffed == SniffedMedia::Image {
            let raw = command
                .image_bytes
                .clone()
                .ok_or(ApplicationError::InvalidInput("image bytes"))?;
            let normalized = self.normalizer.normalize(raw).await?;
            self.blobs
                .put_bytes(MEDIA_FOLDER, "media", sniffed.extension(), &normalized)
                .await
                .map_err(ApplicationError::Storage)?
        } else {
            self.blobs
                .put_staged(&command.staged, MEDIA_FOLDER, "media", sniffed.extension())
                .await
                .map_err(ApplicationError::Storage)?
        };
        // The staged file either promoted (audio/video) or was replaced by
        // normalized bytes (image); it is never read again, so discard it on
        // both paths.
        self.staging
            .discard(&command.staged.clone())
            .await
            .map_err(|e| ApplicationError::Storage(e.to_string()))?;
        let recorded = self.record_stored(&stored, sniffed).await;
        if recorded.is_err() {
            // The blob exists but has no row, so nothing would ever reference
            // or sweep it; remove it. A failure here only leaks the file.
            let _ = self.blobs.delete(&stored).await;
        }
        recorded
    }
}

impl UploadArticleMediaCommandHandler {
    async fn record_stored(
        &self,
        stored: &str,
        sniffed: SniffedMedia,
    ) -> Result<ArticleMedia, ApplicationError> {
        let byte_size = self
            .blobs
            .size(stored)
            .await
            .map_err(ApplicationError::Storage)? as i64;
        self.media
            .create(ArticleMediaRecord {
                kind: sniffed.kind(),
                storage_key: stored.to_owned(),
                content_type: sniffed.content_type().to_owned(),
                byte_size,
                now: chrono::Utc::now(),
            })
            .await
            .map_err(ApplicationError::Repository)
    }
}

#[cfg(test)]
#[path = "upload_article_media_command_handler.tests.rs"]
mod tests;
