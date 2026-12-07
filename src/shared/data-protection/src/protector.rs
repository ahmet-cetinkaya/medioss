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
const CONVERTED_STATE_KEY: &str = "converted";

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

    fn unreadable(purpose: Purpose, user_id: u64, record_id: u64, reason: &str) -> String {
        tracing::warn!(
            purpose = purpose.as_str(),
            user_id,
            record_id,
            reason,
            "protected value is unreadable"
        );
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
