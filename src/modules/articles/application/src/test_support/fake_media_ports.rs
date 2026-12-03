use crate::ports::media::{ImageNormalizationError, ImageNormalizer, MediaSniffer, SniffedMedia};
use async_trait::async_trait;
use std::sync::Mutex;

/// Sniffer whose answer tests set per instance.
pub struct FakeSniffer(pub Mutex<Option<SniffedMedia>>);

impl Default for FakeSniffer {
    fn default() -> Self {
        Self(Mutex::new(Some(SniffedMedia::Mp3)))
    }
}

#[async_trait]
impl MediaSniffer for FakeSniffer {
    async fn sniff(&self, _bytes: &[u8]) -> Option<SniffedMedia> {
        *self.0.lock().unwrap()
    }
}

/// Normalizer that returns its input unchanged.
#[derive(Default)]
pub struct FakeImageNormalizer;

#[async_trait]
impl ImageNormalizer for FakeImageNormalizer {
    async fn normalize(&self, bytes: Vec<u8>) -> Result<Vec<u8>, ImageNormalizationError> {
        Ok(bytes)
    }
}
