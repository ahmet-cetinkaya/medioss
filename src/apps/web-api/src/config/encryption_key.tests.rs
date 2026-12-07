use super::*;

fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let map: std::collections::HashMap<String, String> = pairs
        .iter()
        .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
        .collect();
    move |key| map.get(key).cloned()
}

#[test]
fn missing_key_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(&vars(&[]), &dir.path().to_path_buf());
    assert_eq!(result, Err(ConfigError::MissingEncryptionKey));
}

#[test]
fn conflict_key_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(
        &vars(&[
            (
                "MEDIOSS_ENCRYPTION_KEY",
                "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=",
            ),
            ("MEDIOSS_ENCRYPTION_KEY_FILE", "/some/path"),
        ]),
        &dir.path().to_path_buf(),
    );
    assert_eq!(result, Err(ConfigError::EncryptionKeyConflict));
}

#[test]
fn invalid_key_length_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY", "short")]),
        &dir.path().to_path_buf(),
    );
    assert_eq!(
        result,
        Err(ConfigError::InvalidEncryptionKey {
            setting: "MEDIOSS_ENCRYPTION_KEY"
        })
    );
}

#[test]
fn passphrase_key_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY", "my-secret-passphrase")]),
        &dir.path().to_path_buf(),
    );
    assert_eq!(
        result,
        Err(ConfigError::InvalidEncryptionKey {
            setting: "MEDIOSS_ENCRYPTION_KEY"
        })
    );
}

#[test]
fn invalid_key_encoding_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY", "not-base64-or-hex-at-all-!!!!!!!")]),
        &dir.path().to_path_buf(),
    );
    assert_eq!(
        result,
        Err(ConfigError::InvalidEncryptionKey {
            setting: "MEDIOSS_ENCRYPTION_KEY"
        })
    );
}

#[test]
fn key_file_unreadable_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let non_existent = dir.path().join("non-existent-key-file");
    let result = EncryptionKey::parse(
        &vars(&[(
            "MEDIOSS_ENCRYPTION_KEY_FILE",
            non_existent.to_str().unwrap(),
        )]),
        &dir.path().to_path_buf(),
    );
    assert!(matches!(
        result,
        Err(ConfigError::EncryptionKeyFileUnreadable { .. })
    ));
}

#[test]
fn key_file_inside_data_dir_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let key_file = dir.path().join("key.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=").unwrap();
    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY_FILE", key_file.to_str().unwrap())]),
        &dir.path().to_path_buf(),
    );
    assert!(matches!(
        result,
        Err(ConfigError::EncryptionKeyFileInsideDataDir { .. })
    ));
}

#[test]
fn valid_key_value_parses() {
    let dir = tempfile::tempdir().unwrap();
    let result = EncryptionKey::parse(
        &vars(&[(
            "MEDIOSS_ENCRYPTION_KEY",
            "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=",
        )]),
        &dir.path().to_path_buf(),
    );
    assert!(result.is_ok());
}

#[test]
#[cfg(unix)]
fn symlink_inside_data_dir_pointing_inside_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();
    let key_file = data_dir.join("key.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=").unwrap();
    let symlink = data_dir.join("sym.txt");
    std::os::unix::fs::symlink(&key_file, &symlink).unwrap();

    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY_FILE", symlink.to_str().unwrap())]),
        &data_dir,
    );
    assert!(matches!(
        result,
        Err(ConfigError::EncryptionKeyFileInsideDataDir { .. })
    ));
}

#[test]
#[cfg(unix)]
fn symlink_outside_data_dir_pointing_into_it_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    std::fs::create_dir_all(&data_dir).unwrap();
    let key_file = data_dir.join("key.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=").unwrap();
    let symlink = dir.path().join("sym_outside.txt");
    std::os::unix::fs::symlink(&key_file, &symlink).unwrap();

    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY_FILE", symlink.to_str().unwrap())]),
        &data_dir,
    );
    assert!(matches!(
        result,
        Err(ConfigError::EncryptionKeyFileInsideDataDir { .. })
    ));
}

#[test]
#[cfg(unix)]
fn key_file_linked_returns_error() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let key_file = dir.path().join("key.txt");
    let link_file = dir.path().join("key_hard.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=").unwrap();
    std::fs::hard_link(&key_file, &link_file).unwrap();

    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY_FILE", link_file.to_str().unwrap())]),
        &data_dir,
    );
    assert!(matches!(
        result,
        Err(ConfigError::EncryptionKeyFileLinked { .. })
    ));
}

#[test]
fn key_file_outside_data_dir_with_trailing_newline_parses() {
    let dir = tempfile::tempdir().unwrap();
    let data_dir = dir.path().join("data");
    let key_file = dir.path().join("key.txt");
    std::fs::write(&key_file, "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=\n").unwrap();

    let result = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY_FILE", key_file.to_str().unwrap())]),
        &data_dir,
    );
    assert!(result.is_ok());
}

#[test]
fn hex_and_base64_parse_to_same_key() {
    let dir = tempfile::tempdir().unwrap();
    let base64_val = "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=";
    let hex_val = "4242424242424242424242424242424242424242424242424242424242424242";

    let key1 = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY", base64_val)]),
        &dir.path().to_path_buf(),
    )
    .unwrap();

    let key2 = EncryptionKey::parse(
        &vars(&[("MEDIOSS_ENCRYPTION_KEY", hex_val)]),
        &dir.path().to_path_buf(),
    )
    .unwrap();

    assert_eq!(key1, key2);
}

#[test]
fn error_messages_never_contain_key_text() {
    let base64_key = "QkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkJCQkI=";
    let hex_key = "4242424242424242424242424242424242424242424242424242424242424242";

    let errors = vec![
        ConfigError::MissingEncryptionKey,
        ConfigError::EncryptionKeyConflict,
        ConfigError::InvalidEncryptionKey {
            setting: "MEDIOSS_ENCRYPTION_KEY",
        },
        ConfigError::EncryptionKeyFileUnreadable {
            path: std::path::PathBuf::from("/some/path"),
        },
        ConfigError::EncryptionKeyFileInsideDataDir {
            path: std::path::PathBuf::from("/some/path"),
        },
        ConfigError::EncryptionKeyFileLinked {
            path: std::path::PathBuf::from("/some/path"),
        },
    ];

    for err in errors {
        let display = format!("{err}");
        let debug = format!("{err:?}");
        assert!(
            !display.contains(base64_key),
            "Display contains base64 key: {display}"
        );
        assert!(
            !display.contains(hex_key),
            "Display contains hex key: {display}"
        );
        assert!(
            !debug.contains(base64_key),
            "Debug contains base64 key: {debug}"
        );
        assert!(!debug.contains(hex_key), "Debug contains hex key: {debug}");
    }
}
