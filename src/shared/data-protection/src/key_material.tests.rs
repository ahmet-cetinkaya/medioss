use zeroize::Zeroizing;

use super::{KeyMaterial, KEY_LENGTH};
use crate::ServerKey;

#[test]
fn a_user_data_key_exposes_its_own_bytes() {
    let key = Zeroizing::new([7u8; KEY_LENGTH]);

    assert_eq!(key.key_bytes(), &[7u8; KEY_LENGTH]);
}

#[test]
fn the_server_key_exposes_the_bytes_it_was_parsed_from() {
    let key = ServerKey::parse(&"09".repeat(KEY_LENGTH)).unwrap();

    assert_eq!(key.key_bytes(), &[9u8; KEY_LENGTH]);
}
