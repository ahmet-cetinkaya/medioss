use super::*;

fn temp_root() -> std::path::PathBuf {
    std::env::temp_dir().join(format!(
        "articles-blobs-{}",
        u64::from(std::process::id()) * 1_000_000_000
            + u64::from(
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .subsec_nanos()
            )
    ))
}

#[tokio::test]
async fn put_bytes_size_open_range_and_delete_round_trip() {
    let root = temp_root();
    std::fs::create_dir_all(&root).unwrap();
    let store = media_store::MediaStore::new(root.clone());
    let blobs = MediaStoreBlobs::new(store, root.join("staging"));

    let key = blobs
        .put_bytes("articles", "media", "webp", &[1, 2, 3, 4, 5])
        .await
        .unwrap();
    assert!(key.starts_with("articles/"));

    assert_eq!(blobs.size(&key).await.unwrap(), 5);

    let (reader, size) = blobs.open_range(&key, 1, 2).await.unwrap();
    assert_eq!(size, 5);
    use tokio_util::compat::FuturesAsyncReadCompatExt;
    let mut reader = reader.0.compat();
    let mut buffer = Vec::new();
    tokio::io::AsyncReadExt::read_to_end(&mut reader, &mut buffer)
        .await
        .unwrap();
    assert_eq!(buffer, vec![2, 3]);

    blobs.delete(&key).await.unwrap();
    assert!(blobs.size(&key).await.is_err());
    let _ = std::fs::remove_dir_all(&root);
}
