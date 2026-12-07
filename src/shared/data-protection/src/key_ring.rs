use crate::{
    key_material::KEY_LENGTH, key_ring_error::KeyRingError, purpose::Purpose, sealer::Sealer,
    server_key::ServerKey,
};
use sea_orm::{
    ConnectionTrait, DatabaseBackend, DatabaseConnection, DbErr, RuntimeErr, SqlxSqliteConnector,
    Statement, TransactionTrait,
};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    sync::RwLock,
};
use zeroize::Zeroizing;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyCheckVerdict {
    Fresh,
    Matches,
    Mismatch,
}

#[derive(Default)]
pub struct KeyRing {
    cache: RwLock<CacheState>,
}

#[derive(Default)]
struct CacheState {
    keys: HashMap<u64, Zeroizing<[u8; KEY_LENGTH]>>,
    order: VecDeque<u64>,
    /// Users whose key was destroyed in this process. A request that read the
    /// key just before the destroy must not put it back in the cache.
    destroyed: HashSet<u64>,
}

const MAX_CACHE_SIZE: usize = 1024;
const KEY_TABLE_COUNT: i64 = 2;

impl KeyRing {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(CacheState {
                keys: HashMap::new(),
                order: VecDeque::new(),
                destroyed: HashSet::new(),
            }),
        }
    }

    pub async fn key_for(
        &self,
        user_id: u64,
        db: &DatabaseConnection,
        server_key: &ServerKey,
    ) -> Result<Zeroizing<[u8; KEY_LENGTH]>, KeyRingError> {
        // 1. Check cache
        {
            let guard = self.cache.read().unwrap();
            if let Some(key) = guard.keys.get(&user_id) {
                return Ok(Zeroizing::new(**key));
            }
        }

        // 2. Check tombstone in db
        let tombstone_key = format!("deleted:{}", user_id);
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT 1 FROM data_protection_state WHERE key = ? LIMIT 1",
            vec![tombstone_key.clone().into()],
        );
        let res = db.query_one_raw(stmt).await?;
        if res.is_some() {
            return Err(KeyRingError::UserDeleted);
        }

        // 3. Open the stored key, or create it (a race is settled by the read-back).
        let data_key = match Self::stored_user_key(db, user_id).await? {
            Some(sealed) => Self::open_user_key(server_key, user_id, &sealed)?,
            None => {
                Self::insert_user_key(db, user_id, server_key, &tombstone_key).await?;
                let sealed = Self::stored_user_key(db, user_id)
                    .await?
                    .ok_or(KeyRingError::UserDeleted)?;
                Self::open_user_key(server_key, user_id, &sealed)?
            }
        };

        self.remember(user_id, &data_key)?;
        Ok(data_key)
    }

    /// The user's key when one is stored; never creates one, so a read does
    /// not write.
    pub async fn existing_key_for(
        &self,
        user_id: u64,
        db: &DatabaseConnection,
        server_key: &ServerKey,
    ) -> Result<Option<Zeroizing<[u8; KEY_LENGTH]>>, KeyRingError> {
        {
            let guard = self.cache.read().unwrap();
            if let Some(key) = guard.keys.get(&user_id) {
                return Ok(Some(Zeroizing::new(**key)));
            }
        }
        let Some(sealed) = Self::stored_user_key(db, user_id).await? else {
            return Ok(None);
        };
        let data_key = Self::open_user_key(server_key, user_id, &sealed)?;
        self.remember(user_id, &data_key)?;
        Ok(Some(data_key))
    }

    fn remember(
        &self,
        user_id: u64,
        data_key: &Zeroizing<[u8; KEY_LENGTH]>,
    ) -> Result<(), KeyRingError> {
        {
            let mut guard = self.cache.write().unwrap();
            if guard.destroyed.contains(&user_id) {
                return Err(KeyRingError::UserDeleted);
            }
            if guard.keys.len() >= MAX_CACHE_SIZE {
                if let Some(old_id) = guard.order.pop_front() {
                    guard.keys.remove(&old_id);
                }
            }
            if guard
                .keys
                .insert(user_id, Zeroizing::new(**data_key))
                .is_none()
            {
                guard.order.push_back(user_id);
            }
        }
        Ok(())
    }

    async fn insert_user_key(
        db: &DatabaseConnection,
        user_id: u64,
        server_key: &ServerKey,
        tombstone_key: &str,
    ) -> Result<(), KeyRingError> {
        // OS RNG (getrandom): the data key is never derived from anything.
        let mut data_key = Zeroizing::new([0u8; KEY_LENGTH]);
        getrandom::getrandom(data_key.as_mut_slice()).map_err(|_| KeyRingError::KeyUnreadable)?;
        let sealed = Sealer::seal_bytes(server_key, Purpose::Key, user_id, 0, data_key.as_slice())?;
        // The tombstone check is in the same statement, so a request that races
        // a deletion cannot create a new key for the deleted user.
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO data_protection_user_keys (user_id, sealed, created_at)
             SELECT ?, ?, datetime('now')
             WHERE NOT EXISTS (SELECT 1 FROM data_protection_state WHERE key = ?)
             ON CONFLICT(user_id) DO NOTHING",
            vec![user_id.into(), sealed.into(), tombstone_key.into()],
        );
        db.execute_raw(stmt).await?;
        Ok(())
    }

    fn open_user_key(
        server_key: &ServerKey,
        user_id: u64,
        sealed: &[u8],
    ) -> Result<Zeroizing<[u8; KEY_LENGTH]>, KeyRingError> {
        let bytes = Sealer::open_bytes(server_key, Purpose::Key, user_id, 0, sealed)
            .map_err(|_| KeyRingError::KeyUnreadable)?;
        let array: [u8; KEY_LENGTH] = bytes.try_into().map_err(|_| KeyRingError::KeyUnreadable)?;
        Ok(Zeroizing::new(array))
    }

    async fn stored_user_key(
        db: &DatabaseConnection,
        user_id: u64,
    ) -> Result<Option<Vec<u8>>, KeyRingError> {
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT sealed FROM data_protection_user_keys WHERE user_id = ? LIMIT 1",
            vec![user_id.into()],
        );
        match db.query_one_raw(stmt).await? {
            Some(row) => Ok(Some(row.try_get("", "sealed")?)),
            None => Ok(None),
        }
    }

    pub async fn destroy(&self, user_id: u64, db: &DatabaseConnection) -> Result<(), KeyRingError> {
        let tombstone_key = format!("deleted:{}", user_id);

        // Marked first, so a request that is reading the key right now cannot
        // cache it again after the delete below.
        self.cache.write().unwrap().destroyed.insert(user_id);
        let result = self.destroy_stored(user_id, &tombstone_key, db).await;
        if result.is_err() {
            self.cache.write().unwrap().destroyed.remove(&user_id);
        }
        result
    }

    async fn destroy_stored(
        &self,
        user_id: u64,
        tombstone_key: &str,
        db: &DatabaseConnection,
    ) -> Result<(), KeyRingError> {
        let txn = db.begin().await?;

        // Write tombstone
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT OR REPLACE INTO data_protection_state (key, value) VALUES (?, '1')",
            vec![tombstone_key.into()],
        );
        txn.execute_raw(stmt).await?;

        // Delete user key
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM data_protection_user_keys WHERE user_id = ?",
            vec![user_id.into()],
        );
        txn.execute_raw(stmt).await?;

        txn.commit().await?;

        // Clear cache
        {
            let mut guard = self.cache.write().unwrap();
            guard.keys.remove(&user_id);
            guard.order.retain(|&id| id != user_id);
        }

        Ok(())
    }

    pub async fn check_or_init(
        &self,
        server_key: &ServerKey,
        db: &DatabaseConnection,
    ) -> Result<(), KeyRingError> {
        let verdict = Self::evaluate_key_check_db(db, server_key).await?;
        match verdict {
            KeyCheckVerdict::Fresh => {
                let sealed_check =
                    Sealer::seal_text(server_key, Purpose::KeyCheck, 0, 0, "medioss-key-check-v1")?;
                let stmt = Statement::from_sql_and_values(
                    DatabaseBackend::Sqlite,
                    "INSERT INTO data_protection_state (key, value) VALUES ('key_check', ?)
                     ON CONFLICT(key) DO NOTHING",
                    vec![sealed_check.into()],
                );
                db.execute_raw(stmt).await?;

                // Verify round trip
                let verify_verdict = Self::evaluate_key_check_db(db, server_key).await?;
                if verify_verdict != KeyCheckVerdict::Matches {
                    return Err(KeyRingError::KeyMismatch);
                }
            }
            KeyCheckVerdict::Matches => {}
            KeyCheckVerdict::Mismatch => {
                return Err(KeyRingError::KeyMismatch);
            }
        }
        Ok(())
    }

    async fn evaluate_key_check_db(
        db: &DatabaseConnection,
        server_key: &ServerKey,
    ) -> Result<KeyCheckVerdict, KeyRingError> {
        // Check if key_check row exists
        let stmt = Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "SELECT value FROM data_protection_state WHERE key = 'key_check' LIMIT 1",
            vec![],
        );
        let row = db.query_one_raw(stmt).await?;

        if let Some(row) = row {
            let sealed: String = row.try_get("", "value")?;
            match Sealer::open_text(server_key, Purpose::KeyCheck, 0, 0, &sealed) {
                Ok(text) if text == "medioss-key-check-v1" => Ok(KeyCheckVerdict::Matches),
                _ => Ok(KeyCheckVerdict::Mismatch),
            }
        } else {
            // Check if any user keys exist
            let stmt = Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "SELECT sealed FROM data_protection_user_keys LIMIT 1",
                vec![],
            );
            let user_row = db.query_one_raw(stmt).await?;

            // User keys without a check row cannot be told from a swapped key,
            // so they are refused rather than adopted.
            if user_row.is_none() {
                Ok(KeyCheckVerdict::Fresh)
            } else {
                Ok(KeyCheckVerdict::Mismatch)
            }
        }
    }

    /// Reads the key check without writing anything. A database that has no
    /// key tables yet gives `Fresh`; every other failure is an error, so the
    /// caller refuses to start instead of writing before the key is proven.
    pub fn peek_key_check(
        db_path: &Path,
        server_key: &ServerKey,
    ) -> Result<KeyCheckVerdict, KeyRingError> {
        // With no write-ahead log the file is opened immutable, which creates
        // no `-wal` or `-shm` file. With one, a read-only open is the least
        // that SQLite allows.
        let has_write_ahead_log = db_path.with_extension("db-wal").exists();
        let options = SqliteConnectOptions::new()
            .filename(db_path)
            .read_only(true)
            .immutable(!has_write_ahead_log);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| KeyRingError::KeyUnreadable)?;
        runtime.block_on(async {
            let pool = SqlitePoolOptions::new()
                .max_connections(1)
                .connect_with(options)
                .await
                .map_err(|error| DbErr::Conn(RuntimeErr::SqlxError(error.into())))?;
            let database = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
            match Self::count_key_tables(&database).await? {
                0 => return Ok(KeyCheckVerdict::Fresh),
                KEY_TABLE_COUNT => {}
                _ => return Err(KeyRingError::KeyUnreadable),
            }
            Self::evaluate_key_check_db(&database, server_key).await
        })
    }

    /// How many of the key tables exist. Half of them is a damaged database.
    async fn count_key_tables(db: &DatabaseConnection) -> Result<i64, KeyRingError> {
        let statement = Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT COUNT(*) AS found FROM sqlite_master WHERE type = 'table' \
             AND name IN ('data_protection_state', 'data_protection_user_keys')",
        );
        let row = db.query_one_raw(statement).await?;
        let found: i64 = match row {
            Some(row) => row.try_get("", "found")?,
            None => 0,
        };
        Ok(found)
    }
}

#[cfg(test)]
#[path = "key_ring.tests.rs"]
mod tests;
