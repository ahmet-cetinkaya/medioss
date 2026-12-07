use super::*;
use crate::ServerKey;
use base64::engine::general_purpose::STANDARD;

#[test]
fn test_sealer_text_round_trips_and_edge_cases() {
    let key1 = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let key2 = ServerKey::parse(&STANDARD.encode([2u8; 32])).unwrap();

    let large_str = "A".repeat(10_000);
    let texts = vec![
        "",
        "Hello ASCII",
        "Türkçe karakterler: şğüöçİI",
        "Emoji: 🧘🌿✨",
        "Newline:\nline2\r\nline3",
        &large_str,
    ];

    for text in texts {
        let sealed = Sealer::seal_text(&key1, Purpose::MoodNote, 123, 456, text).unwrap();
        assert!(sealed.starts_with("enc1:"));

        let sealed2 = Sealer::seal_text(&key1, Purpose::MoodNote, 123, 456, text).unwrap();
        assert_ne!(sealed, sealed2);

        let opened = Sealer::open_text(&key1, Purpose::MoodNote, 123, 456, &sealed).unwrap();
        assert_eq!(opened, text);

        let opened2 = Sealer::open_text(&key1, Purpose::MoodNote, 123, 456, &sealed2).unwrap();
        assert_eq!(opened2, text);

        assert!(Sealer::open_text(&key2, Purpose::MoodNote, 123, 456, &sealed).is_err());
        assert!(Sealer::open_text(&key1, Purpose::PracticeNote, 123, 456, &sealed).is_err());
        assert!(Sealer::open_text(&key1, Purpose::MoodNote, 999, 456, &sealed).is_err());
        assert!(Sealer::open_text(&key1, Purpose::MoodNote, 123, 999, &sealed).is_err());
    }
}

#[test]
fn test_sealer_bytes_and_file_round_trip() {
    let key = ServerKey::parse(&STANDARD.encode([42u8; 32])).unwrap();
    let random_bytes = vec![0u8, 15, 255, 128, 64, 32, 16, 8];

    let sealed_bytes = Sealer::seal_bytes(&key, Purpose::Avatar, 1, 1, &random_bytes).unwrap();
    let opened_bytes = Sealer::open_bytes(&key, Purpose::Avatar, 1, 1, &sealed_bytes).unwrap();
    assert_eq!(opened_bytes, random_bytes);

    let sealed_file = Sealer::seal_file(&key, Purpose::Avatar, 1, 1, &random_bytes).unwrap();
    assert!(sealed_file.starts_with(b"MOSSENC1"));
    let opened_file = Sealer::open_file(&key, Purpose::Avatar, 1, 1, &sealed_file).unwrap();
    assert_eq!(opened_file, random_bytes);
}

#[test]
fn test_rewrap_user_key_sc010() {
    let server_key_1 = ServerKey::parse(&STANDARD.encode([10u8; 32])).unwrap();
    let server_key_2 = ServerKey::parse(&STANDARD.encode([20u8; 32])).unwrap();

    let user_data_key = vec![99u8; 32];
    let user_id = 77u64;

    let wrapped_key_1 =
        Sealer::seal_bytes(&server_key_1, Purpose::Key, user_id, 0, &user_data_key).unwrap();

    let opened_user_key =
        Sealer::open_bytes(&server_key_1, Purpose::Key, user_id, 0, &wrapped_key_1).unwrap();
    assert_eq!(opened_user_key, user_data_key);

    let unwrapped =
        Sealer::open_bytes(&server_key_1, Purpose::Key, user_id, 0, &wrapped_key_1).unwrap();
    let wrapped_key_2 =
        Sealer::seal_bytes(&server_key_2, Purpose::Key, user_id, 0, &unwrapped).unwrap();

    let opened_user_key_2 =
        Sealer::open_bytes(&server_key_2, Purpose::Key, user_id, 0, &wrapped_key_2).unwrap();
    assert_eq!(opened_user_key_2, user_data_key);
}

#[test]
fn a_flipped_bit_in_sealed_text_or_bytes_fails_to_open() {
    let key = ServerKey::parse(&"07".repeat(32)).unwrap();
    let sealed = Sealer::seal_bytes(&key, Purpose::MoodNote, 1, 2, b"hello").unwrap();

    for position in [0, 1, 24, sealed.len() - 1] {
        let mut flipped = sealed.clone();
        flipped[position] ^= 0x01;
        assert!(
            Sealer::open_bytes(&key, Purpose::MoodNote, 1, 2, &flipped).is_err(),
            "flipping byte {position} must fail"
        );
    }

    let text = Sealer::seal_text(&key, Purpose::MoodNote, 1, 2, "hello").unwrap();
    let mut characters: Vec<char> = text.chars().collect();
    let last = characters.len() - 3;
    characters[last] = if characters[last] == 'A' { 'B' } else { 'A' };
    let flipped: String = characters.into_iter().collect();
    assert!(Sealer::open_text(&key, Purpose::MoodNote, 1, 2, &flipped).is_err());
}

#[test]
fn only_a_whole_envelope_has_the_sealed_shape() {
    let key = ServerKey::parse(&STANDARD.encode([1u8; 32])).unwrap();
    let sealed = Sealer::seal_text(&key, Purpose::MoodNote, 1, 1, "secret").unwrap();

    assert!(Sealer::is_well_formed_text(&sealed));
    assert!(!Sealer::is_well_formed_text("enc1:AAAA not a sealed value"));
    assert!(!Sealer::is_well_formed_text("enc1:AAAA"));
    assert!(!Sealer::is_well_formed_text("plain note"));
    assert!(!Sealer::is_well_formed_text("enc1:"));
}
