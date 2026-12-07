use std::path::PathBuf;

use async_trait::async_trait;
use data_protection::{Protector, Purpose};
use identity_application::ports::{AvatarStore, AvatarStoreError};
use identity_domain::AvatarRef;
use kernel::UserId;
use rand::RngExt;

pub struct FileAvatarStore {
    media_root: PathBuf,
    protector: Protector,
}

const MAX_AVATAR_DIMENSION: u32 = 256;
const MAX_AVATAR_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

impl FileAvatarStore {
    pub fn new(media_root: PathBuf, protector: Protector) -> Self {
        Self {
            media_root,
            protector,
        }
    }

    fn path_for(&self, id: UserId, avatar: &AvatarRef) -> PathBuf {
        self.media_root
            .join(id.value().to_string())
            .join(avatar.key())
    }

    fn new_avatar(extension: &'static str) -> Result<AvatarRef, AvatarStoreError> {
        let key = format!("avatar-{:016x}.{extension}", rand::rng().random::<u64>());
        AvatarRef::new(key, extension).map_err(|_| AvatarStoreError::Storage)
    }
}

/// Writes next to the final name, flushes it, renames it into place and
/// flushes the folder, so a crash leaves the whole file or none of it. A
/// failed write removes its partial file, so no half file stays behind.
pub(crate) async fn write_durably(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    let folder = path.parent().unwrap_or(std::path::Path::new("."));
    tokio::fs::create_dir_all(folder).await?;
    let partial = path.with_extension("sealing");
    let written = write_partial_then_rename(&partial, path, bytes).await;
    if written.is_err() {
        let _ = tokio::fs::remove_file(&partial).await;
        return written;
    }
    tokio::fs::File::open(folder).await?.sync_all().await
}

async fn write_partial_then_rename(
    partial: &std::path::Path,
    path: &std::path::Path,
    bytes: &[u8],
) -> std::io::Result<()> {
    use tokio::io::AsyncWriteExt;
    let mut file = tokio::fs::File::create(partial).await?;
    file.write_all(bytes).await?;
    file.sync_all().await?;
    drop(file);
    tokio::fs::rename(partial, path).await
}

#[async_trait]
impl AvatarStore for FileAvatarStore {
    async fn normalize(&self, bytes: Vec<u8>) -> Result<(Vec<u8>, &'static str), AvatarStoreError> {
        let normalized = crate::image_normalization::normalize(
            bytes,
            crate::image_normalization::ImageSpec {
                maximum_dimension: MAX_AVATAR_DIMENSION,
                maximum_output_bytes: MAX_AVATAR_OUTPUT_BYTES,
                square: true,
            },
        )
        .await
        .map_err(AvatarStoreError::from)?;
        Ok((normalized, "webp"))
    }

    async fn write(
        &self,
        id: UserId,
        extension: &'static str,
        bytes: &[u8],
    ) -> Result<AvatarRef, AvatarStoreError> {
        let avatar = Self::new_avatar(extension)?;
        let path = self.path_for(id, &avatar);
        let sealed = self
            .protector
            .sealer_for(id.value() as u64)
            .await
            .map_err(|_| AvatarStoreError::Storage)?
            .seal_file(Purpose::Avatar, id.value() as u64, bytes)
            .map_err(|_| AvatarStoreError::Storage)?;
        write_durably(&path, &sealed)
            .await
            .map_err(|_| AvatarStoreError::Storage)?;
        Ok(avatar)
    }

    async fn read(&self, id: UserId, avatar: &AvatarRef) -> Result<Vec<u8>, AvatarStoreError> {
        let stored = tokio::fs::read(self.path_for(id, avatar))
            .await
            .map_err(|_| AvatarStoreError::Storage)?;
        // A file that does not open reads as missing, so the page shows the
        // default picture.
        self.protector
            .open_file(
                Purpose::Avatar,
                id.value() as u64,
                id.value() as u64,
                &stored,
            )
            .await
            .ok_or(AvatarStoreError::Storage)
    }

    async fn remove(&self, id: UserId, avatar: &AvatarRef) -> Result<(), AvatarStoreError> {
        let path = self.path_for(id, avatar);
        match tokio::fs::remove_file(&path).await {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(_) => Err(AvatarStoreError::Storage),
        }
    }
}

#[cfg(test)]
#[path = "avatar_store.tests.rs"]
mod tests;
