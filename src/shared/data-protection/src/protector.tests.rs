use std::sync::Arc;

use sea_orm::{Database, DatabaseConnection};
use tempfile::tempdir;

use super::Protector;
use crate::{migrations, KeyRing, Purpose, ServerKey, Unreadable};

fn server_key(byte: u8) -> Arc<ServerKey> {
    Arc::new(ServerKey::parse(&format!("{byte:02x}").repeat(32)).unwrap())
}

async fn database() -> (DatabaseConnection, tempfile::TempDir) {
    let dir = tempdir().unwrap();
    let url = format!("sqlite://{}?mode=rwc", dir.path().join("t.db").display());
    let database = Database::connect(&url).await.unwrap();
    migrations::migrate(&database).await.unwrap();
    (database, dir)
}

async fn protector(database: &DatabaseConnection) -> Protector {
    Protector::load(Arc::new(KeyRing::new()), server_key(1), database.clone())
        .await
        .unwrap()
}

#[tokio::test]
async fn a_sealed_value_opens_for_its_user_record_and_purpose() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;
    let sealed = protector
        .sealer_for(7)
        .await
        .unwrap()
        .seal_text(Purpose::MoodNote, 3, "felt calm 😊")
        .unwrap();

    assert!(sealed.starts_with("enc1:"));
    assert_eq!(
        protector.open_text(Purpose::MoodNote, 7, 3, &sealed).await,
        "felt calm 😊"
    );
}

#[tokio::test]
async fn a_value_moved_to_another_record_field_or_user_is_unreadable() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;
    let sealed = protector
        .sealer_for(7)
        .await
        .unwrap()
        .seal_text(Purpose::MoodNote, 3, "secret")
        .unwrap();
    protector.sealer_for(8).await.unwrap();

    for (purpose, user, record) in [
        (Purpose::MoodNote, 7, 4),
        (Purpose::PracticeNote, 7, 3),
        (Purpose::MoodNote, 8, 3),
    ] {
        assert_eq!(
            protector.open_text(purpose, user, record, &sealed).await,
            Unreadable::NOTE
        );
    }
}

#[tokio::test]
async fn the_same_text_sealed_twice_gives_different_bytes() {
    let (database, _dir) = database().await;
    let sealer = protector(&database).await.sealer_for(7).await.unwrap();

    let first = sealer.seal_text(Purpose::MoodNote, 3, "same").unwrap();
    let second = sealer.seal_text(Purpose::MoodNote, 3, "same").unwrap();

    assert_ne!(first, second);
}

#[tokio::test]
async fn a_plain_value_passes_until_the_conversion_marker_exists() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;
    assert_eq!(
        protector
            .open_text(Purpose::MoodNote, 7, 3, "old note")
            .await,
        "old note"
    );

    protector.mark_converted();

    assert_eq!(
        protector
            .open_text(Purpose::MoodNote, 7, 3, "old note")
            .await,
        Unreadable::NOTE
    );
}

#[tokio::test]
async fn a_mix_name_that_does_not_open_gives_the_name_marker() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;
    protector.mark_converted();

    assert_eq!(
        protector
            .open_text(Purpose::MixName, 7, 3, "enc1:AAAA")
            .await,
        Unreadable::NAME
    );
}

#[tokio::test]
async fn a_value_sealed_under_another_server_key_is_unreadable() {
    let (database, _dir) = database().await;
    let sealed = protector(&database)
        .await
        .sealer_for(7)
        .await
        .unwrap()
        .seal_text(Purpose::MoodNote, 3, "secret")
        .unwrap();
    let other = Protector::load(Arc::new(KeyRing::new()), server_key(2), database.clone())
        .await
        .unwrap();

    assert_eq!(
        other.open_text(Purpose::MoodNote, 7, 3, &sealed).await,
        Unreadable::NOTE
    );
}

#[tokio::test]
async fn reading_never_creates_a_key() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;

    protector
        .open_text(Purpose::MoodNote, 9, 1, "enc1:AAAA")
        .await;

    assert!(protector
        .ring
        .existing_key_for(9, &database, &protector.server_key)
        .await
        .unwrap()
        .is_none());
}

#[tokio::test]
async fn a_deleted_user_gets_no_new_key() {
    let (database, _dir) = database().await;
    let protector = protector(&database).await;
    protector.sealer_for(7).await.unwrap();
    protector.ring.destroy(7, &database).await.unwrap();

    assert!(protector.sealer_for(7).await.is_err());
}
