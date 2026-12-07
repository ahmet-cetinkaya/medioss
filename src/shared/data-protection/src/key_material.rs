use crate::server_key::ServerKey;
use zeroize::Zeroizing;

/// Length of every key in this crate: the server key and each user data key.
pub const KEY_LENGTH: usize = 32;

/// A 256-bit key the sealer can use. The server key seals user data keys and
/// the key check; a user data key seals that user's values.
pub trait KeyMaterial {
    fn key_bytes(&self) -> &[u8; KEY_LENGTH];
}

impl KeyMaterial for ServerKey {
    fn key_bytes(&self) -> &[u8; KEY_LENGTH] {
        self.as_bytes()
    }
}

impl KeyMaterial for Zeroizing<[u8; KEY_LENGTH]> {
    fn key_bytes(&self) -> &[u8; KEY_LENGTH] {
        self
    }
}

#[cfg(test)]
#[path = "key_material.tests.rs"]
mod tests;
