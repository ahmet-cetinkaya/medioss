use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};

use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement};
use zeroize::Zeroizing;

use crate::{
    key_material::KEY_LENGTH, key_ring::KeyRing, key_ring_error::KeyRingError, purpose::Purpose,
    sealer::Sealer, sealer_error::SealerError, server_key::ServerKey, unreadable::Unreadable,
};

const TEXT_PREFIX: &str = "enc1:";
const FILE_MAGIC: &[u8] = b"MOSSENC1";
const CONVERTED_STATE_KEY: &str = "converted";
const WIPED_STATE_KEY: &str = "wiped";
const CHECKPOINT_PENDING_STATE_KEY: &str = "checkpoint_pending";
const CHECKPOINT_ATTEMPTS: u32 = 5;
const CHECKPOINT_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(100);

/// What the repositories of the modules use to seal what they write and open
/// what they read. It owns the key ring, so a module never sees a key.
#[derive(Clone)]
pub struct Protector {
    ring: Arc<KeyRing>,
    server_key: Arc<ServerKey>,
    database: DatabaseConnection,
    converted: Arc<AtomicBool>,
}

/// One user's data key, fetched before a transaction starts. Sealing inside a
/// transaction then needs no key table write, so it cannot wait on the
/// transaction's own write lock.
pub struct UserSealer {
    key: Zeroizing<[u8; KEY_LENGTH]>,
    user_id: u64,
}

impl UserSealer {
    pub fn seal_text(
        &self,
        purpose: Purpose,
        record_id: u64,
        plain: &str,
    ) -> Result<String, SealerError> {
        Sealer::seal_text(&self.key, purpose, self.user_id, record_id, plain)
    }
}

impl UserSealer {
    pub fn seal_file(
        &self,
        purpose: Purpose,
        record_id: u64,
        plain: &[u8],
    ) -> Result<Vec<u8>, SealerError> {
        Sealer::seal_file(&self.key, purpose, self.user_id, record_id, plain)
    }
}

impl Protector {
    /// Reads the conversion marker once. After the marker is set, a stored
    /// value that is not sealed is never accepted as plain (FR-020).
    pub async fn load(
        ring: Arc<KeyRing>,
        server_key: Arc<ServerKey>,
        database: DatabaseConnection,
    ) -> Result<Self, KeyRingError> {
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT 1 FROM data_protection_state WHERE key = ? LIMIT 1",
            vec![CONVERTED_STATE_KEY.into()],
        );
        let converted = database.query_one_raw(statement).await?.is_some();
        Ok(Self {
            ring,
            server_key,
            database,
            converted: Arc::new(AtomicBool::new(converted)),
        })
    }

    /// Called by the conversion after it wrote the marker.
    pub fn mark_converted(&self) {
        self.converted.store(true, Ordering::SeqCst);
    }

    pub fn is_converted(&self) -> bool {
        self.converted.load(Ordering::SeqCst)
    }

    /// Stores the conversion marker. From now on a value that is not sealed
    /// is never accepted as plain (FR-020).
    pub async fn record_converted(&self) -> Result<(), KeyRingError> {
        self.set_state(CONVERTED_STATE_KEY).await?;
        self.mark_converted();
        Ok(())
    }

    /// `true` once the conversion also wiped the free pages and the journal.
    pub async fn is_wiped(&self) -> Result<bool, KeyRingError> {
        self.has_state(WIPED_STATE_KEY).await
    }

    pub async fn record_wiped(&self) -> Result<(), KeyRingError> {
        self.set_state(WIPED_STATE_KEY).await
    }

    /// Removes both markers, so plain values are accepted again. The reverse
    /// conversion calls this before it writes the first plain value: a run
    /// that stops part way then leaves every value readable in its own form.
    pub async fn clear_conversion_markers(&self) -> Result<(), KeyRingError> {
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM data_protection_state WHERE key IN (?, ?)",
            vec![CONVERTED_STATE_KEY.into(), WIPED_STATE_KEY.into()],
        );
        self.database.execute_raw(statement).await?;
        self.converted.store(false, Ordering::SeqCst);
        Ok(())
    }

    pub fn is_sealed_text(stored: &str) -> bool {
        stored.starts_with(TEXT_PREFIX)
    }

    /// A stored value that has the shape of a whole sealed envelope, whether
    /// or not it opens. A plain note that only starts with the prefix is not.
    pub fn has_sealed_shape(stored: &str) -> bool {
        Sealer::is_well_formed_text(stored)
    }

    pub fn is_sealed_file(stored: &[u8]) -> bool {
        stored.starts_with(FILE_MAGIC)
    }

    /// The readable text of a sealed value, or `None` when it is not sealed or
    /// does not open. Unlike `open_text` it never accepts a plain value and
    /// logs nothing: the conversion uses it to tell the two forms apart.
    pub async fn open_sealed_text(
        &self,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        stored: &str,
    ) -> Option<String> {
        if !Self::is_sealed_text(stored) {
            return None;
        }
        let key = self.existing_key(user_id).await?;
        Sealer::open_text(&key, purpose, user_id, record_id, stored).ok()
    }

    /// The readable bytes of a sealed file; see `open_sealed_text`.
    pub async fn open_sealed_file(
        &self,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        stored: &[u8],
    ) -> Option<Vec<u8>> {
        if !Self::is_sealed_file(stored) {
            return None;
        }
        let key = self.existing_key(user_id).await?;
        Sealer::open_file(&key, purpose, user_id, record_id, stored).ok()
    }

    async fn existing_key(&self, user_id: u64) -> Option<Zeroizing<[u8; KEY_LENGTH]>> {
        self.ring
            .existing_key_for(user_id, &self.database, &self.server_key)
            .await
            .ok()
            .flatten()
    }

    /// The user's key for sealing, created on the first write. Refuses for a
    /// deleted user and for a key that does not open (FR-018).
    pub async fn sealer_for(&self, user_id: u64) -> Result<UserSealer, KeyRingError> {
        let key = self
            .ring
            .key_for(user_id, &self.database, &self.server_key)
            .await?;
        Ok(UserSealer { key, user_id })
    }

    /// The readable text of a stored value, or the fixed unreadable marker
    /// when it does not open. Logs the ids and never the content (FR-005,
    /// FR-015).
    pub async fn open_text(
        &self,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        stored: &str,
    ) -> String {
        if !stored.starts_with(TEXT_PREFIX) {
            if self.converted.load(Ordering::SeqCst) {
                return Self::unreadable(purpose, user_id, record_id, "value is not sealed");
            }
            return stored.to_owned();
        }
        let key = match self
            .ring
            .existing_key_for(user_id, &self.database, &self.server_key)
            .await
        {
            Ok(Some(key)) => key,
            Ok(None) => return Self::unreadable(purpose, user_id, record_id, "user has no key"),
            Err(_) => return Self::unreadable(purpose, user_id, record_id, "user key unreadable"),
        };
        match Sealer::open_text(&key, purpose, user_id, record_id, stored) {
            Ok(plain) => plain,
            Err(_) => Self::unreadable(purpose, user_id, record_id, "value does not open"),
        }
    }

    /// Destroys the user's key and clears every copy of it from the database
    /// and its journal file. If the journal cannot be truncated right now (a
    /// reader holds it), the next start finishes it.
    pub async fn destroy_key(&self, user_id: u64) -> Result<(), KeyRingError> {
        self.ring.destroy(user_id, &self.database).await?;
        if !self.truncate_journal().await? {
            tracing::warn!(
                user_id,
                "journal not truncated yet; the next start finishes it"
            );
            self.set_state(CHECKPOINT_PENDING_STATE_KEY).await?;
        }
        Ok(())
    }

    /// Runs the journal truncation that a delete could not finish.
    pub async fn finish_pending_checkpoint(&self) -> Result<(), KeyRingError> {
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT 1 FROM data_protection_state WHERE key = ? LIMIT 1",
            vec![CHECKPOINT_PENDING_STATE_KEY.into()],
        );
        if self.database.query_one_raw(statement).await?.is_none() {
            return Ok(());
        }
        if !self.truncate_journal().await? {
            return Err(KeyRingError::Database(sea_orm::DbErr::Custom(
                "the database journal is busy and cannot be truncated".to_owned(),
            )));
        }
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM data_protection_state WHERE key = ?",
            vec![CHECKPOINT_PENDING_STATE_KEY.into()],
        );
        self.database.execute_raw(statement).await?;
        Ok(())
    }

    /// `true` once `wal_checkpoint(TRUNCATE)` reports that nothing blocked it.
    pub async fn truncate_journal(&self) -> Result<bool, KeyRingError> {
        for attempt in 0..CHECKPOINT_ATTEMPTS {
            let statement =
                Statement::from_string(DatabaseBackend::Sqlite, "PRAGMA wal_checkpoint(TRUNCATE)");
            let busy: i64 = match self.database.query_one_raw(statement).await? {
                Some(row) => row.try_get_by_index(0)?,
                None => 0,
            };
            if busy == 0 {
                return Ok(true);
            }
            if attempt + 1 < CHECKPOINT_ATTEMPTS {
                tokio::time::sleep(CHECKPOINT_RETRY_DELAY).await;
            }
        }
        Ok(false)
    }

    async fn has_state(&self, key: &str) -> Result<bool, KeyRingError> {
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT 1 FROM data_protection_state WHERE key = ? LIMIT 1",
            vec![key.into()],
        );
        Ok(self.database.query_one_raw(statement).await?.is_some())
    }

    async fn set_state(&self, key: &str) -> Result<(), KeyRingError> {
        let statement = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO data_protection_state (key, value) VALUES (?, '1')
             ON CONFLICT(key) DO NOTHING",
            vec![key.into()],
        );
        self.database.execute_raw(statement).await?;
        Ok(())
    }

    /// The readable bytes of a stored file, or `None` when it does not open.
    /// Like text, a file without the sealed header is accepted only before the
    /// conversion marker exists.
    pub async fn open_file(
        &self,
        purpose: Purpose,
        user_id: u64,
        record_id: u64,
        stored: &[u8],
    ) -> Option<Vec<u8>> {
        if !stored.starts_with(FILE_MAGIC) {
            if self.converted.load(Ordering::SeqCst) {
                Self::log_unreadable(purpose, user_id, record_id, "file is not sealed");
                return None;
            }
            return Some(stored.to_vec());
        }
        let key = match self
            .ring
            .existing_key_for(user_id, &self.database, &self.server_key)
            .await
        {
            Ok(Some(key)) => key,
            _ => {
                Self::log_unreadable(purpose, user_id, record_id, "user key unavailable");
                return None;
            }
        };
        let opened = Sealer::open_file(&key, purpose, user_id, record_id, stored).ok();
        if opened.is_none() {
            Self::log_unreadable(purpose, user_id, record_id, "file does not open");
        }
        opened
    }

    fn log_unreadable(purpose: Purpose, user_id: u64, record_id: u64, reason: &str) {
        tracing::warn!(
            purpose = purpose.as_str(),
            user_id,
            record_id,
            reason,
            "protected value is unreadable"
        );
    }

    fn unreadable(purpose: Purpose, user_id: u64, record_id: u64, reason: &str) -> String {
        Self::log_unreadable(purpose, user_id, record_id, reason);
        match purpose {
            Purpose::MixName => Unreadable::NAME,
            _ => Unreadable::NOTE,
        }
        .to_owned()
    }
}

#[cfg(test)]
#[path = "protector.tests.rs"]
mod tests;
