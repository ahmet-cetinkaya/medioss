use crate::server_key_error::ServerKeyError;
use base64::{engine::general_purpose::STANDARD, Engine as _};
use zeroize::Zeroizing;

pub struct ServerKey {
    bytes: Zeroizing<[u8; 32]>,
}

impl ServerKey {
    pub fn parse(raw: &str) -> Result<Self, ServerKeyError> {
        let trimmed = raw.trim_end_matches(['\r', '\n']);
        // 64 hex characters are also valid base64, so hex is tried first.
        let is_hex = trimmed.len() == 64 && trimmed.chars().all(|c| c.is_ascii_hexdigit());
        let decoded = Zeroizing::new(if is_hex {
            hex::decode(trimmed)?
        } else {
            STANDARD.decode(trimmed.as_bytes())?
        });
        let mut bytes = Zeroizing::new([0u8; 32]);
        if decoded.len() != bytes.len() {
            return Err(ServerKeyError::InvalidLength);
        }
        bytes.copy_from_slice(&decoded);
        Ok(Self { bytes })
    }

    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.bytes
    }
}

impl std::fmt::Debug for ServerKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ServerKey")
            .field("bytes", &"[REDACTED]")
            .finish()
    }
}

#[cfg(test)]
#[path = "server_key.tests.rs"]
mod tests;
