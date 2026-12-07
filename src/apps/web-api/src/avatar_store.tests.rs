use super::*;

fn png_bytes(width: u32, height: u32) -> Vec<u8> {
    let image = if width * height > 1_000_000 {
        image::DynamicImage::new_luma8(width, height)
    } else {
        image::DynamicImage::new_rgb8(width, height)
    };
    let mut bytes = Vec::new();
    image
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

async fn store() -> FileAvatarStore {
    let (store, _database_dir) = store_with_protector().await;
    // The database file is kept for the whole test process.
    std::mem::forget(_database_dir);
    store
}

async fn store_with_protector() -> (FileAvatarStore, tempfile::TempDir) {
    let database_dir = tempfile::tempdir().unwrap();
    let options = sqlx::sqlite::SqliteConnectOptions::new()
        .filename(database_dir.path().join("avatar.sqlite"))
        .create_if_missing(true);
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(2)
        .connect_with(options)
        .await
        .unwrap();
    let connection = sea_orm::SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    let protector = crate::test_support::test_protector(&connection).await;
    let store = FileAvatarStore::new(
        std::env::temp_dir().join(format!("medioss-avatar-test-{}", std::process::id())),
        protector,
    );
    (store, database_dir)
}

#[tokio::test]
async fn normalizes_to_bounded_square_webp() {
    let _lock = crate::image_normalization::NORMALIZATION_TEST_LOCK
        .lock()
        .await;
    let (encoded, ext) = store().await.normalize(png_bytes(400, 200)).await.unwrap();
    let reloaded = image::load_from_memory(&encoded).unwrap();
    assert_eq!(ext, "webp");
    assert_eq!(reloaded.width(), 256);
    assert_eq!(reloaded.height(), 256);
}

#[tokio::test]
async fn rejects_non_raster_payloads() {
    let _lock = crate::image_normalization::NORMALIZATION_TEST_LOCK
        .lock()
        .await;
    let store = store().await;
    assert_eq!(
        store.normalize(b"<svg/>".to_vec()).await.unwrap_err(),
        AvatarStoreError::InvalidPayload
    );
    assert_eq!(
        store.normalize(b"plain text".to_vec()).await.unwrap_err(),
        AvatarStoreError::InvalidPayload
    );
    assert_eq!(
        store
            .normalize(vec![0x89, 0x50, 0x4E, 0x47, 0x00, 0x00, 0x00])
            .await
            .unwrap_err(),
        AvatarStoreError::InvalidPayload
    );
}

#[tokio::test]
async fn rejects_dimension_bombs_before_allocating() {
    let _lock = crate::image_normalization::NORMALIZATION_TEST_LOCK
        .lock()
        .await;
    let bomb = png_bytes(9_000, 9_000);
    assert_eq!(
        store().await.normalize(bomb).await.unwrap_err(),
        AvatarStoreError::InvalidPayload
    );
}

#[tokio::test]
async fn write_read_remove_round_trip() {
    let store = store().await;
    let id = UserId::new(9_999_001);

    let avatar = store.write(id, "webp", b"bytes").await.unwrap();
    assert_eq!(store.read(id, &avatar).await.unwrap(), b"bytes");

    store.remove(id, &avatar).await.unwrap();
    store.remove(id, &avatar).await.unwrap();
    assert!(store.read(id, &avatar).await.is_err());
}

#[tokio::test]
async fn write_mints_a_fresh_key_and_never_overwrites_an_existing_avatar() {
    let store = store().await;
    let id = UserId::new(9_999_002);

    let first = store.write(id, "webp", b"first").await.unwrap();
    let second = store.write(id, "webp", b"second").await.unwrap();

    assert_ne!(first.key(), second.key());
    // The still-referenced first avatar keeps its bytes after a new write.
    assert_eq!(store.read(id, &first).await.unwrap(), b"first");
    assert_eq!(store.read(id, &second).await.unwrap(), b"second");
}

#[tokio::test]
async fn reads_still_resolve_the_legacy_avatar_png_reference() {
    let store = store().await;
    let id = UserId::new(9_999_003);
    let legacy = AvatarRef::from_extension("png").unwrap();

    let legacy_dir = store.media_root.join(id.value().to_string());
    tokio::fs::create_dir_all(&legacy_dir).await.unwrap();
    tokio::fs::write(legacy_dir.join("avatar.png"), b"legacy-bytes")
        .await
        .unwrap();

    // References persisted before per-avatar keys existed keep reading.
    assert_eq!(store.read(id, &legacy).await.unwrap(), b"legacy-bytes");
    store.remove(id, &legacy).await.unwrap();
    assert!(store.read(id, &legacy).await.is_err());
}

#[tokio::test]
async fn the_file_on_disk_is_sealed_and_holds_no_image_bytes() {
    let (store, _database_dir) = store_with_protector().await;
    let id = UserId::new(9_999_004);
    let secret = b"RIFF-not-really-webp-but-recognisable".to_vec();

    let avatar = store.write(id, "webp", &secret).await.unwrap();

    let on_disk = tokio::fs::read(store.path_for(id, &avatar)).await.unwrap();
    assert!(on_disk.starts_with(b"MOSSENC1"));
    assert!(!on_disk.windows(secret.len()).any(|window| window == secret));
    assert_eq!(store.read(id, &avatar).await.unwrap(), secret);
}

#[tokio::test]
async fn a_corrupt_or_moved_avatar_file_does_not_read() {
    let (store, _database_dir) = store_with_protector().await;
    let owner = UserId::new(9_999_005);
    let other = UserId::new(9_999_006);
    let avatar = store.write(owner, "webp", b"mine").await.unwrap();
    let other_avatar = store.write(other, "webp", b"theirs").await.unwrap();
    let path = store.path_for(owner, &avatar);

    let mut bytes = tokio::fs::read(&path).await.unwrap();
    *bytes.last_mut().unwrap() ^= 0x01;
    tokio::fs::write(&path, &bytes).await.unwrap();
    assert!(store.read(owner, &avatar).await.is_err());

    // The other user's sealed file copied into the owner's folder.
    let theirs = tokio::fs::read(store.path_for(other, &other_avatar))
        .await
        .unwrap();
    tokio::fs::write(&path, theirs).await.unwrap();
    assert!(store.read(owner, &avatar).await.is_err());
}

#[tokio::test]
async fn a_plain_file_planted_after_the_conversion_does_not_read() {
    let (store, _database_dir) = store_with_protector().await;
    let id = UserId::new(9_999_007);
    let avatar = store.write(id, "webp", b"mine").await.unwrap();
    store.protector.mark_converted();

    tokio::fs::write(store.path_for(id, &avatar), b"planted")
        .await
        .unwrap();

    assert!(store.read(id, &avatar).await.is_err());
}

#[tokio::test]
async fn a_failed_write_leaves_no_partial_file() {
    let folder = tempfile::tempdir().unwrap();
    // The final name is a folder, so the rename fails after the partial file was written.
    let target = folder.path().join("avatar-0000000000000001.webp");
    tokio::fs::create_dir(&target).await.unwrap();

    let result = super::write_durably(&target, b"bytes").await;

    assert!(result.is_err());
    assert!(!target.with_extension("sealing").exists());
}
