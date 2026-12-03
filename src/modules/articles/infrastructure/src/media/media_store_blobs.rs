use articles_application::ports::media::{BlobReader, BlobStore};
use articles_application::ports::staged_upload::StagedMedia;
use async_trait::async_trait;

use super::staged_upload::resolve_staged_path;

pub struct MediaStoreBlobs {
    store: media_store::MediaStore,
    staging_root: std::path::PathBuf,
}

impl MediaStoreBlobs {
    /// Builds an adapter over the media root; staged files named by
    /// `put_staged` live in `staging_root`.
    pub fn new(store: media_store::MediaStore, staging_root: std::path::PathBuf) -> Self {
        Self {
            store,
            staging_root,
        }
    }
}

#[async_trait]
impl BlobStore for MediaStoreBlobs {
    async fn put_staged(
        &self,
        media: &StagedMedia,
        folder: &str,
        stem: &str,
        ext: &str,
    ) -> Result<String, String> {
        let staged_path = resolve_staged_path(&self.staging_root, &media.address)
            .map_err(|error| error.to_string())?;
        self.store
            .move_in(&staged_path, folder, stem, ext)
            .await
            .map(|key| key.as_str().to_owned())
            .map_err(|error| error.to_string())
    }

    async fn put_bytes(
        &self,
        folder: &str,
        stem: &str,
        ext: &str,
        bytes: &[u8],
    ) -> Result<String, String> {
        self.store
            .put(folder, stem, ext, bytes)
            .await
            .map(|key| key.as_str().to_owned())
            .map_err(|error| error.to_string())
    }

    async fn open(&self, key: &str) -> Result<BlobReader, String> {
        let key = media_store::StorageKey::parse_with_separator(key).map_err(|e| e.to_string())?;
        let stream = self.store.open(&key).await.map_err(|e| e.to_string())?;
        use tokio_util::compat::TokioAsyncReadCompatExt;
        Ok(BlobReader(Box::new(stream.compat())))
    }

    async fn open_range(
        &self,
        key: &str,
        start: u64,
        length: u64,
    ) -> Result<(BlobReader, u64), String> {
        let key = media_store::StorageKey::parse_with_separator(key).map_err(|e| e.to_string())?;
        let size = self.store.size(&key).await.map_err(|e| e.to_string())?;
        let stream = self
            .store
            .open_range(&key, start, length)
            .await
            .map_err(|e| e.to_string())?;
        use tokio_util::compat::TokioAsyncReadCompatExt;
        Ok((BlobReader(Box::new(stream.compat())), size))
    }

    async fn size(&self, key: &str) -> Result<u64, String> {
        let key = media_store::StorageKey::parse_with_separator(key).map_err(|e| e.to_string())?;
        self.store.size(&key).await.map_err(|e| e.to_string())
    }

    async fn delete(&self, key: &str) -> Result<(), String> {
        let storage_key =
            media_store::StorageKey::parse_with_separator(key).map_err(|e| e.to_string())?;
        match self.store.delete(&storage_key).await {
            // A file already gone is the goal state; retries stay idempotent.
            Ok(()) | Err(media_store::MediaStoreError::NotFound { .. }) => Ok(()),
            Err(error) => {
                // Callers may treat a failed delete as non-fatal; the log keeps
                // the leaked file visible.
                tracing::warn!(%key, %error, "article blob delete failed");
                Err(error.to_string())
            }
        }
    }
}

#[cfg(test)]
#[path = "media_store_blobs.tests.rs"]
mod tests;
