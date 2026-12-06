use super::*;

#[test]
fn test_server_key_parsing() {
    let raw_bytes = [42u8; 32];
    let b64 = STANDARD.encode(raw_bytes);
    let key = ServerKey::parse(&b64).unwrap();
    assert_eq!(key.as_bytes(), &raw_bytes);

    let b64_newline = format!("{}\n", b64);
    let key_nl = ServerKey::parse(&b64_newline).unwrap();
    assert_eq!(key_nl.as_bytes(), &raw_bytes);

    let hex_str = hex::encode(raw_bytes);
    let key_hex = ServerKey::parse(&hex_str).unwrap();
    assert_eq!(key_hex.as_bytes(), &raw_bytes);

    let short_b64 = STANDARD.encode([1u8; 16]);
    assert!(ServerKey::parse(&short_b64).is_err());

    let debug_str = format!("{:?}", key);
    assert!(debug_str.contains("REDACTED"));
    assert!(!debug_str.contains(&b64));
}
