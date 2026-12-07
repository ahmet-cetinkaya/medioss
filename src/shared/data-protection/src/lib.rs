//! Shared data protection crate (encryption at rest, key ring, server key).

pub mod key_material;
pub mod key_ring;
pub mod key_ring_error;
pub mod migrations;
pub mod protector;
pub mod purpose;
pub mod sealer;
pub mod sealer_error;
pub mod server_key;
pub mod server_key_error;
pub mod unreadable;

pub use key_material::{KeyMaterial, KEY_LENGTH};
pub use key_ring::{KeyCheckVerdict, KeyRing};
pub use key_ring_error::KeyRingError;
pub use migrations::migrate as migrate_data_protection;
pub use protector::{Protector, UserSealer};
pub use purpose::Purpose;
pub use sealer::Sealer;
pub use sealer_error::SealerError;
pub use server_key::ServerKey;
pub use server_key_error::ServerKeyError;
pub use unreadable::Unreadable;
