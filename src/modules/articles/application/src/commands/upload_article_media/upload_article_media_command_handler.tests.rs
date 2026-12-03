use super::*;
use crate::ports::media::ImageNormalizationError;
use crate::ports::staged_upload::{StagedMedia, StagedSink, StagingError};
use crate::test_support::{FakeBlobStore, FakeRepositories};
use articles_domain::MediaKind;
use async_trait::async_trait;
use std::sync::Mutex;

struct FakeStaging {
    discarded: Mutex<Vec<StagedMedia>>,
}

#[async_trait]
impl UploadStaging for FakeStaging {
    async fn free_bytes(&self) -> Result<u64, StagingError> {
        Ok(1 << 40)
    }
    async fn open(&self) -> Result<Box<dyn StagedSink>, StagingError> {
        unimplemented!()
    }
    async fn read_prefix(&self, _: &StagedMedia, _: usize) -> Result<Vec<u8>, StagingError> {
        unimplemented!()
    }
    async fn read_all(&self, _: &StagedMedia, _: usize) -> Result<Vec<u8>, StagingError> {
        unimplemented!()
    }
    async fn discard(&self, media: &StagedMedia) -> Result<(), StagingError> {
        self.discarded.lock().unwrap().push(media.clone());
        Ok(())
    }
}

struct FakeSniffer(SniffedMedia);
#[async_trait]
impl MediaSniffer for FakeSniffer {
    async fn sniff(&self, _bytes: &[u8]) -> Option<SniffedMedia> {
        Some(self.0)
    }
}

struct FakeNormalizer;
#[async_trait]
impl ImageNormalizer for FakeNormalizer {
    async fn normalize(&self, bytes: Vec<u8>) -> Result<Vec<u8>, ImageNormalizationError> {
        Ok(bytes)
    }
}

fn handler(
    sniffed: SniffedMedia,
) -> (
    UploadArticleMediaCommandHandler,
    FakeRepositories,
    Arc<FakeBlobStore>,
    Arc<FakeStaging>,
) {
    let staging = Arc::new(FakeStaging {
        discarded: Mutex::new(Vec::new()),
    });
    let blobs = std::sync::Arc::new(FakeBlobStore::new());
    let media = FakeRepositories::default();
    let handler = UploadArticleMediaCommandHandler::new(
        staging.clone(),
        Arc::new(FakeSniffer(sniffed)),
        Arc::new(FakeNormalizer),
        blobs.clone(),
        Arc::new(media.clone()),
    );
    (handler, media, blobs, staging)
}

fn command(
    kind: MediaKind,
    _sniff: SniffedMedia,
    image: Option<Vec<u8>>,
) -> UploadArticleMediaCommand {
    UploadArticleMediaCommand {
        staged: StagedMedia {
            address: "upload-1".into(),
            size_bytes: 16,
        },
        declared_kind: kind,
        sniff_bytes: vec![0; 8],
        image_bytes: image,
    }
}

#[tokio::test]
async fn audio_upload_stores_passthrough_and_creates_row() {
    let (handler, media, _blobs, staging) = handler(SniffedMedia::Mp3);
    let stored = handler
        .handle(command(MediaKind::Audio, SniffedMedia::Mp3, None))
        .await
        .unwrap();
    assert_eq!(stored.content_type, "audio/mpeg");
    assert_eq!(stored.article_id, None);
    assert_eq!(staging.discarded.lock().unwrap().len(), 1);
    assert_eq!(media.state.lock().unwrap().media.len(), 1);
}

#[tokio::test]
async fn declared_kind_mismatch_is_unsupported() {
    let (handler, media, _blobs, _staging) = handler(SniffedMedia::Mp3);
    assert_eq!(
        handler
            .handle(command(MediaKind::Video, SniffedMedia::Mp3, None))
            .await,
        Err(ApplicationError::UnsupportedMedia)
    );
    assert!(media.state.lock().unwrap().media.is_empty());
}

#[tokio::test]
async fn unknown_magic_is_unsupported() {
    let staging = Arc::new(FakeStaging {
        discarded: Mutex::new(Vec::new()),
    });
    struct NoneSniffer;
    #[async_trait]
    impl MediaSniffer for NoneSniffer {
        async fn sniff(&self, _bytes: &[u8]) -> Option<SniffedMedia> {
            None
        }
    }
    let handler = UploadArticleMediaCommandHandler::new(
        staging.clone(),
        Arc::new(NoneSniffer),
        Arc::new(FakeNormalizer),
        std::sync::Arc::new(FakeBlobStore::new()),
        Arc::new(FakeRepositories::default()),
    );
    assert_eq!(
        handler
            .handle(command(MediaKind::Audio, SniffedMedia::Mp3, None))
            .await,
        Err(ApplicationError::UnsupportedMedia)
    );
}

#[tokio::test]
async fn image_upload_normalizes_and_stores_webp() {
    let (handler, media, blobs, staging) = handler(SniffedMedia::Image);
    let stored = handler
        .handle(command(
            MediaKind::Image,
            SniffedMedia::Image,
            Some(vec![1, 2, 3]),
        ))
        .await
        .unwrap();
    assert_eq!(stored.content_type, "image/webp");
    assert_eq!(stored.kind, MediaKind::Image);
    assert_eq!(staging.discarded.lock().unwrap().len(), 1);
    assert_eq!(media.state.lock().unwrap().media.len(), 1);
    assert_eq!(blobs.blobs.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_failed_row_insert_removes_the_stored_blob() {
    let (handler, media, blobs, _staging) = handler(SniffedMedia::Mp3);
    media
        .fail_media_create
        .store(true, std::sync::atomic::Ordering::SeqCst);

    let result = handler
        .handle(command(MediaKind::Audio, SniffedMedia::Mp3, None))
        .await;

    assert!(matches!(result, Err(ApplicationError::Repository(_))));
    assert!(blobs.blobs.lock().unwrap().is_empty());
    assert_eq!(blobs.deleted.lock().unwrap().len(), 1);
}
