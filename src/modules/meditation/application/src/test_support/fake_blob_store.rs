use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};

use super::FakeUploadStaging;
use crate::ports::{BlobReader, BlobStore, StagedMedia, StoredBlob};

/// An owned buffer read through `futures_io`, which has no cursor of its own.
struct OwnedBytes {
    bytes: Vec<u8>,
    position: usize,
}

impl futures_io::AsyncRead for OwnedBytes {
    fn poll_read(
        mut self: Pin<&mut Self>,
        _context: &mut Context<'_>,
        buffer: &mut [u8],
    ) -> Poll<std::io::Result<usize>> {
        let remaining = &self.bytes[self.position..];
        let length = remaining.len().min(buffer.len());
        buffer[..length].copy_from_slice(&remaining[..length]);
        self.position += length;
        Poll::Ready(Ok(length))
    }
}

/// In-memory blob store recording every put and delete.
#[derive(Clone, Default)]
pub struct FakeBlobStore {
    state: Arc<Mutex<std::collections::HashMap<String, Vec<u8>>>>,
    counter: Arc<Mutex<u64>>,
    pub failures: Arc<Mutex<bool>>,
    /// The staging area `put_staged` moves files out of.
    pub staging: FakeUploadStaging,
    whole_reads: Arc<Mutex<u64>>,
    opened_windows: Arc<Mutex<Vec<(u64, u64)>>>,
}

impl FakeBlobStore {
    /// A store that starts empty and succeeds.
    pub fn new() -> Self {
        Self::default()
    }

    /// Number of stored blobs.
    pub fn len(&self) -> usize {
        self.state.lock().unwrap().len()
    }

    /// Whether the store holds no blobs.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether a blob exists at this exact key.
    /// Contents of every stored blob, in no particular order.
    pub fn stored_contents(&self) -> Vec<Vec<u8>> {
        self.state.lock().unwrap().values().cloned().collect()
    }

    /// How many times a blob was read into memory as a whole.
    pub fn whole_reads(&self) -> u64 {
        *self.whole_reads.lock().unwrap()
    }

    /// Every `(start, length)` window that was opened for streaming.
    pub fn opened_windows(&self) -> Vec<(u64, u64)> {
        self.opened_windows.lock().unwrap().clone()
    }

    pub fn contains_key(&self, key: &str) -> bool {
        self.state.lock().unwrap().contains_key(key)
    }
}

#[async_trait::async_trait]
impl BlobStore for FakeBlobStore {
    async fn put(
        &self,
        folder: &str,
        stem: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<StoredBlob, String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        let key = format!(
            "{folder}/{stem}-{}.{}",
            {
                let mut counter = self.counter.lock().unwrap();
                *counter += 1;
                *counter
            },
            ext
        );
        self.state
            .lock()
            .unwrap()
            .insert(key.clone(), bytes.to_vec());
        Ok(StoredBlob {
            storage_key: key,
            size_bytes: bytes.len() as i64,
        })
    }

    async fn put_staged(
        &self,
        media: StagedMedia,
        folder: &str,
        stem: &str,
        ext: &str,
    ) -> Result<StoredBlob, String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        let bytes = self
            .staging
            .take(&media)
            .ok_or_else(|| "no such staged file".to_owned())?;
        self.put(folder, stem, ext, &bytes).await
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        self.state.lock().unwrap().remove(key);
        Ok(())
    }

    async fn read(&self, key: &str) -> Result<Vec<u8>, String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        *self.whole_reads.lock().unwrap() += 1;
        self.state
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or_else(|| "no blob".to_owned())
    }

    async fn open_range(
        &self,
        key: &str,
        start: u64,
        length: u64,
    ) -> Result<(BlobReader, u64), String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        let bytes = self
            .state
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or_else(|| "no blob".to_owned())?;
        self.opened_windows.lock().unwrap().push((start, length));
        let total = bytes.len() as u64;
        let from = start.min(total) as usize;
        let to = start.saturating_add(length).min(total) as usize;
        let window = OwnedBytes {
            bytes: bytes[from..to].to_vec(),
            position: 0,
        };
        Ok((BlobReader(Box::new(window)), total))
    }

    async fn relocate(
        &self,
        key: &str,
        folder: &str,
        stem: &str,
        ext: &str,
    ) -> Result<String, String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        let bytes = self
            .state
            .lock()
            .unwrap()
            .get(key)
            .cloned()
            .ok_or_else(|| "no blob".to_owned())?;
        let new_key = format!("{folder}/{stem}-moved.{ext}");
        let mut state = self.state.lock().unwrap();
        state.remove(key);
        state.insert(new_key.clone(), bytes);
        Ok(new_key)
    }

    async fn delete_folder(&self, folder: &str) -> Result<(), String> {
        if *self.failures.lock().unwrap() {
            return Err("store down".to_owned());
        }
        self.state
            .lock()
            .unwrap()
            .retain(|key, _| !key.starts_with(&format!("{folder}/")));
        Ok(())
    }
}
