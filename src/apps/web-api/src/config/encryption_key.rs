//! Encryption key configuration holding the server-wide protection key.

use data_protection::ServerKey;
use std::{fmt, path::PathBuf, sync::Arc};
use subtle::ConstantTimeEq;

use super::ConfigError;

const ENCRYPTION_KEY_VAR: &str = "MEDIOSS_ENCRYPTION_KEY";
const ENCRYPTION_KEY_FILE_VAR: &str = "MEDIOSS_ENCRYPTION_KEY_FILE";

#[derive(Clone)]
pub struct EncryptionKey(Arc<ServerKey>);

impl EncryptionKey {
    pub(super) fn parse(
        vars: &dyn Fn(&str) -> Option<String>,
        data_dir: &PathBuf,
    ) -> Result<Self, ConfigError> {
        let key_val = vars(ENCRYPTION_KEY_VAR)
            .map(|v| zeroize::Zeroizing::new(v.trim().to_owned()))
            .filter(|v| !v.is_empty());
        let key_file = vars(ENCRYPTION_KEY_FILE_VAR)
            .map(|v| v.trim().to_owned())
            .filter(|v| !v.is_empty());

        if key_val.is_some() && key_file.is_some() {
            return Err(ConfigError::EncryptionKeyConflict);
        }

        let server_key = if let Some(val) = key_val {
            ServerKey::parse(&val).map_err(|_| ConfigError::InvalidEncryptionKey {
                setting: ENCRYPTION_KEY_VAR,
            })?
        } else if let Some(file_path_str) = key_file {
            let path = PathBuf::from(file_path_str);
            let content =
                zeroize::Zeroizing::new(std::fs::read_to_string(&path).map_err(|_| {
                    ConfigError::EncryptionKeyFileUnreadable { path: path.clone() }
                })?);

            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                let metadata = std::fs::metadata(&path)
                    .map_err(|_| ConfigError::EncryptionKeyFileUnreadable { path: path.clone() })?;
                if metadata.nlink() > 1 {
                    return Err(ConfigError::EncryptionKeyFileLinked { path });
                }
            }

            // A path that cannot be resolved cannot be proven outside the data
            // directory, so it is refused too.
            if data_dir.exists() {
                let (Ok(canonical_data_dir), Ok(canonical_file_path)) = (
                    std::fs::canonicalize(data_dir),
                    std::fs::canonicalize(&path),
                ) else {
                    return Err(ConfigError::EncryptionKeyFileUnreadable { path });
                };
                if canonical_file_path.starts_with(&canonical_data_dir) {
                    return Err(ConfigError::EncryptionKeyFileInsideDataDir { path });
                }
            }

            ServerKey::parse(&content).map_err(|_| ConfigError::InvalidEncryptionKey {
                setting: ENCRYPTION_KEY_FILE_VAR,
            })?
        } else {
            return Err(ConfigError::MissingEncryptionKey);
        };

        Ok(Self(Arc::new(server_key)))
    }

    #[cfg(test)]
    pub fn new_for_tests(key: ServerKey) -> Self {
        Self(Arc::new(key))
    }

    pub fn server_key(&self) -> &ServerKey {
        &self.0
    }

    /// A shared handle for the components that seal and open user data.
    pub fn shared(&self) -> Arc<ServerKey> {
        Arc::clone(&self.0)
    }
}

impl fmt::Debug for EncryptionKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("EncryptionKey")
            .field("bytes", &"[REDACTED]")
            .finish()
    }
}

impl PartialEq for EncryptionKey {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_bytes().ct_eq(other.0.as_bytes()).into()
    }
}

impl Eq for EncryptionKey {}

#[cfg(test)]
#[path = "encryption_key.tests.rs"]
mod tests;
