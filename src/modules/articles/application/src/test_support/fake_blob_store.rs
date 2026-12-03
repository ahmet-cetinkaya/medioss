use crate::ports::media::{BlobReader, BlobStore};
use crate::ports::staged_upload::StagedMedia;
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Mutex;

/// A reader over owned bytes, for the in-memory fake.
struct OwnedBytes(Vec<u8>, usize);

impl futures_io::AsyncRead for OwnedBytes {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        _cx: &mut std::task::Context<'_>,
        buf: &mut [u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        let remaining = self.0.len().saturating_sub(self.1);
        if remaining == 0 {
            return std::task::Poll::Ready(Ok(0));
        }
        let n = remaining.min(buf.len());
        buf[..n].copy_from_slice(&self.0[self.1..self.1 + n]);
        self.1 += n;
        std::task::Poll::Ready(Ok(n))
    }
}

/// In-memory blob store recording deletions, for handler tests.
#[derive(Default)]
pub struct FakeBlobStore {
    pub blobs: Mutex<HashMap<String, Vec<u8>>>,
    pub deleted: Mutex<Vec<String>>,
}

impl FakeBlobStore {
    pub fn new() -> Self {
        Self::default()
    }
}

#[async_trait]
impl BlobStore for FakeBlobStore {
    async fn put_staged(
        &self,
        media: &StagedMedia,
        folder: &str,
        stem: &str,
        ext: &str,
    ) -> Result<String, String> {
        // The fake cannot read staged bytes; it stores a placeholder of the
        // staged size, which is all handler tests assert against.
        let key = format!("{folder}/{stem}-{}.{}", media.size_bytes, ext);
        self.blobs
            .lock()
            .unwrap()
            .insert(key.clone(), vec![0; media.size_bytes as usize]);
        Ok(key)
    }

    async fn put_bytes(
        &self,
        folder: &str,
        stem: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<String, String> {
        let key = format!("{folder}/{stem}-{}.{}", bytes.len(), ext);
        self.blobs
            .lock()
            .unwrap()
            .insert(key.clone(), bytes.to_vec());
        Ok(key)
    }

    async fn open(&self, key: &str) -> Result<BlobReader, String> {
        let bytes = self
            .blobs
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or_else(|| "missing".to_string())?;
        Ok(BlobReader(Box::new(OwnedBytes(bytes, 0))))
    }

    async fn open_range(
        &self,
        key: &str,
        start: u64,
        length: u64,
    ) -> Result<(BlobReader, u64), String> {
        let bytes = self
            .blobs
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or_else(|| "missing".to_string())?;
        let start = start as usize;
        let end = bytes.len().min(start + length as usize);
        let slice = bytes[start..end].to_vec();
        // The second value is the blob's total size, as the real store reports it.
        let total = bytes.len() as u64;
        Ok((BlobReader(Box::new(OwnedBytes(slice, 0))), total))
    }

    async fn size(&self, key: &str) -> Result<u64, String> {
        self.blobs
            .lock()
            .unwrap()
            .get(key)
            .map(|b| b.len() as u64)
            .ok_or_else(|| "missing".to_string())
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        self.blobs.lock().unwrap().remove(key);
        self.deleted.lock().unwrap().push(key.to_owned());
        Ok(())
    }
}
