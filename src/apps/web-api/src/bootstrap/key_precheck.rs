use std::{path::Path, sync::Arc};

use data_protection::{KeyCheckVerdict, KeyRing, KeyRingError, Protector, ServerKey};
use sea_orm::DatabaseConnection;

use crate::config::EncryptionKey;

const DATABASE_FILE_NAME: &str = "medioss.db";

/// Refuses a start with the wrong server key before anything writes to the
/// data directory. It only reads, so a refused start leaves the files as they
/// were. Only a missing database, or one without key tables yet, passes; a
/// database that cannot be read is refused too, because writing before the key
/// is proven would break the promise above. The locked `check_or_init` after
/// the migrations then stores the check on a first start.
pub fn refuse_wrong_key(data_dir: &Path, server_key: &ServerKey) -> Result<(), KeyRingError> {
    let database_path = data_dir.join(DATABASE_FILE_NAME);
    if !database_path.exists() {
        return Ok(());
    }
    match KeyRing::peek_key_check(&database_path, server_key)? {
        KeyCheckVerdict::Mismatch => Err(KeyRingError::KeyMismatch),
        KeyCheckVerdict::Fresh | KeyCheckVerdict::Matches => Ok(()),
    }
}

/// Creates the key tables, then stores the key check on the first start or
/// proves the key matches it on every later one. Returns the handle that the
/// modules use to seal and open user data.
pub async fn confirm_key(
    connection: &DatabaseConnection,
    encryption_key: &EncryptionKey,
) -> Result<Protector, KeyRingError> {
    data_protection::migrate_data_protection(connection).await?;
    let ring = Arc::new(KeyRing::new());
    ring.check_or_init(encryption_key.server_key(), connection)
        .await?;
    let protector = Protector::load(ring, encryption_key.shared(), connection.clone()).await?;
    protector.finish_pending_checkpoint().await?;
    Ok(protector)
}

#[cfg(test)]
#[path = "key_precheck.tests.rs"]
mod tests;
