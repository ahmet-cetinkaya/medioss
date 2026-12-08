use std::str::FromStr;

use chrono::{Duration, Utc};
use kernel::UserId;
use sea_orm::{DatabaseConnection, SqlxSqliteConnector};
use soundscape_application::ports::{MixRepository, NewMix, NewSound, SoundRepository};
use soundscape_domain::{MixItem, STORED_CONTENT_TYPE};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};

use super::SeaOrmMixRepository;
use crate::migrations::migrate;
use crate::persistence::SeaOrmSoundRepository;

const OWNER: i64 = 7;
const OTHER: i64 = 8;

async fn open() -> (tempfile::TempDir, DatabaseConnection) {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("soundscape.sqlite");
    let options = SqliteConnectOptions::from_str(&format!("sqlite://{}", path.display()))
        .unwrap()
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect_with(options)
        .await
        .unwrap();
    let connection = SqlxSqliteConnector::from_sqlx_sqlite_pool(pool);
    migrate(&connection).await.unwrap();
    data_protection::migrate_data_protection(&connection)
        .await
        .unwrap();
    (directory, connection)
}

async fn protector_for(
    connection: &DatabaseConnection,
    key_byte: u8,
) -> data_protection::Protector {
    let server_key =
        data_protection::ServerKey::parse(&format!("{key_byte:02x}").repeat(32)).unwrap();
    data_protection::Protector::load(
        std::sync::Arc::new(data_protection::KeyRing::new()),
        std::sync::Arc::new(server_key),
        connection.clone(),
    )
    .await
    .unwrap()
}

async fn repository_on(connection: DatabaseConnection) -> SeaOrmMixRepository {
    let protector = protector_for(&connection, 1).await;
    SeaOrmMixRepository::new(connection, protector)
}

async fn make_sound(db: &DatabaseConnection, name: &str) -> i64 {
    SeaOrmSoundRepository::new(db.clone())
        .create(NewSound {
            name: name.into(),
            category_id: 1,
            content_type: STORED_CONTENT_TYPE.to_owned(),
            size_bytes: 1,
            storage_key: format!("soundscape/{name}.opus"),
            duration_ms: 1000,
            created_at: Utc::now(),
            icon_key: None,
        })
        .await
        .unwrap()
        .id
}

fn new_mix(user: i64, name: &str, sound_ids: &[i64], now: chrono::DateTime<Utc>) -> NewMix {
    NewMix {
        user_id: UserId::new(user),
        name: name.into(),
        items: sound_ids
            .iter()
            .enumerate()
            .map(|(position, sound_id)| MixItem {
                sound_id: *sound_id,
                volume: 50,
                position: position as i64,
            })
            .collect(),
        now,
    }
}

#[tokio::test]
async fn create_then_find_roundtrips_items_in_order() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let b = make_sound(&db, "b").await;
    let repo = repository_on(db).await;

    let created = repo
        .create(new_mix(OWNER, "Calm", &[a, b], Utc::now()))
        .await
        .unwrap();
    let found = repo
        .find_for(created.id, UserId::new(OWNER))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(found.name, "Calm");
    assert_eq!(
        found.items.iter().map(|i| i.sound_id).collect::<Vec<_>>(),
        [a, b]
    );
    assert_eq!(found, created);
}

#[tokio::test]
async fn mixes_are_invisible_to_other_users() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let repo = repository_on(db).await;
    let created = repo
        .create(new_mix(OWNER, "Mine", &[a], Utc::now()))
        .await
        .unwrap();

    assert_eq!(
        repo.find_for(created.id, UserId::new(OTHER)).await.unwrap(),
        None
    );
    assert!(repo.list_for(UserId::new(OTHER)).await.unwrap().is_empty());
    assert!(!repo
        .delete_for(created.id, UserId::new(OTHER))
        .await
        .unwrap());
    assert!(repo
        .find_for(created.id, UserId::new(OWNER))
        .await
        .unwrap()
        .is_some());
}

#[tokio::test]
async fn list_for_orders_by_name_in_turkish_alphabet_then_id() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let repo = repository_on(db).await;
    let base = Utc::now();
    // Created in the opposite order of the alphabet, updated newest last.
    for (index, name) in ["Zeki", "Şifa", "Sakin", "Çay", "Cam", "ılık", "Işık", "Cam"]
        .into_iter()
        .enumerate()
    {
        repo.create(new_mix(
            OWNER,
            name,
            &[a],
            base + Duration::seconds(index as i64),
        ))
        .await
        .unwrap();
    }

    let names: Vec<String> = repo
        .list_for(UserId::new(OWNER))
        .await
        .unwrap()
        .into_iter()
        .map(|m| m.name)
        .collect();

    assert_eq!(
        names,
        ["Cam", "Cam", "Çay", "ılık", "Işık", "Sakin", "Şifa", "Zeki"]
    );
}

#[tokio::test]
async fn replace_swaps_name_and_items_for_the_owner_only() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let b = make_sound(&db, "b").await;
    let repo = repository_on(db).await;
    let created = repo
        .create(new_mix(OWNER, "v1", &[a], Utc::now()))
        .await
        .unwrap();

    let replaced = repo
        .replace(created.id, new_mix(OWNER, "v2", &[b], Utc::now()))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(replaced.name, "v2");
    assert_eq!(
        replaced
            .items
            .iter()
            .map(|i| i.sound_id)
            .collect::<Vec<_>>(),
        [b]
    );
    assert_eq!(
        repo.replace(created.id, new_mix(OTHER, "hijack", &[a], Utc::now()))
            .await
            .unwrap(),
        None
    );
    assert_eq!(
        repo.find_for(created.id, UserId::new(OWNER))
            .await
            .unwrap()
            .unwrap()
            .name,
        "v2"
    );
    assert_eq!(
        repo.replace(999, new_mix(OWNER, "x", &[a], Utc::now()))
            .await
            .unwrap(),
        None
    );
}

#[tokio::test]
async fn delete_for_removes_an_owned_mix_once() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let repo = repository_on(db).await;
    let created = repo
        .create(new_mix(OWNER, "gone", &[a], Utc::now()))
        .await
        .unwrap();

    assert!(repo
        .delete_for(created.id, UserId::new(OWNER))
        .await
        .unwrap());
    assert!(!repo
        .delete_for(created.id, UserId::new(OWNER))
        .await
        .unwrap());
    assert_eq!(
        repo.find_for(created.id, UserId::new(OWNER)).await.unwrap(),
        None
    );
}

#[tokio::test]
async fn delete_all_for_user_counts_and_spares_other_users() {
    let (_dir, db) = open().await;
    let a = make_sound(&db, "a").await;
    let repo = repository_on(db).await;
    repo.create(new_mix(OWNER, "one", &[a], Utc::now()))
        .await
        .unwrap();
    repo.create(new_mix(OWNER, "two", &[a], Utc::now()))
        .await
        .unwrap();
    repo.create(new_mix(OTHER, "keep", &[a], Utc::now()))
        .await
        .unwrap();

    assert_eq!(
        repo.delete_all_for_user(UserId::new(OWNER)).await.unwrap(),
        2
    );

    assert!(repo.list_for(UserId::new(OWNER)).await.unwrap().is_empty());
    assert_eq!(repo.list_for(UserId::new(OTHER)).await.unwrap().len(), 1);
    assert_eq!(
        repo.delete_all_for_user(UserId::new(OWNER)).await.unwrap(),
        0
    );
}

const SECRET_NAME: &str = "Rain for grief 😊";

async fn stored_names(db: &DatabaseConnection) -> Vec<String> {
    use sea_orm::ConnectionTrait;
    db.query_all_raw(sea_orm::Statement::from_string(
        db.get_database_backend(),
        "SELECT name FROM soundscape_mixes ORDER BY id",
    ))
    .await
    .unwrap()
    .iter()
    .map(|row| row.try_get("", "name").unwrap())
    .collect()
}

#[tokio::test]
async fn a_name_is_stored_sealed_and_read_back_equal() {
    let (_dir, db) = open().await;
    let repo = repository_on(db.clone()).await;
    let sound = make_sound(&db, "rain").await;

    let created = repo
        .create(new_mix(OWNER, SECRET_NAME, &[sound], Utc::now()))
        .await
        .unwrap();

    let stored = stored_names(&db).await.remove(0);
    assert!(stored.starts_with("enc1:"));
    assert!(!stored.contains("grief"));
    assert_eq!(created.name, SECRET_NAME);
    assert_eq!(
        repo.list_for(UserId::new(OWNER)).await.unwrap()[0].name,
        SECRET_NAME
    );
}

#[tokio::test]
async fn saving_the_same_name_twice_and_replacing_store_different_bytes() {
    let (_dir, db) = open().await;
    let repo = repository_on(db.clone()).await;
    let sound = make_sound(&db, "rain").await;
    let now = Utc::now();
    let first = repo
        .create(new_mix(OWNER, SECRET_NAME, &[sound], now))
        .await
        .unwrap();
    repo.create(new_mix(OWNER, SECRET_NAME, &[sound], now))
        .await
        .unwrap();
    let before = stored_names(&db).await;

    repo.replace(first.id, new_mix(OWNER, SECRET_NAME, &[sound], now))
        .await
        .unwrap();

    let after = stored_names(&db).await;
    assert_ne!(before[0], before[1]);
    assert_ne!(before[0], after[0]);
}

#[tokio::test]
async fn a_name_moved_to_another_mix_or_user_reads_as_unreadable() {
    use sea_orm::ConnectionTrait;
    let (_dir, db) = open().await;
    let repo = repository_on(db.clone()).await;
    let sound = make_sound(&db, "rain").await;
    let now = Utc::now();
    for (user, name) in [(OWNER, SECRET_NAME), (OWNER, "other"), (OTHER, "theirs")] {
        repo.create(new_mix(user, name, &[sound], now))
            .await
            .unwrap();
    }
    let sealed = stored_names(&db).await.remove(0);
    for target in [2, 3] {
        db.execute_raw(sea_orm::Statement::from_sql_and_values(
            db.get_database_backend(),
            "UPDATE soundscape_mixes SET name = ? WHERE id = ?",
            [sealed.clone().into(), target.into()],
        ))
        .await
        .unwrap();
    }

    let owner = repo.list_for(UserId::new(OWNER)).await.unwrap();
    let other = repo.list_for(UserId::new(OTHER)).await.unwrap();

    // The readable name comes first; the moved one is listed last.
    assert_eq!(owner[0].name, SECRET_NAME);
    assert_eq!(owner[1].name, data_protection::Unreadable::NAME);
    assert_eq!(other[0].name, data_protection::Unreadable::NAME);
}

#[tokio::test]
async fn a_plain_name_injected_after_the_conversion_reads_as_unreadable() {
    use sea_orm::ConnectionTrait;
    let (_dir, db) = open().await;
    let protector = protector_for(&db, 1).await;
    protector.mark_converted();
    let repo = SeaOrmMixRepository::new(db.clone(), protector);
    let sound = make_sound(&db, "rain").await;
    repo.create(new_mix(OWNER, "kept", &[sound], Utc::now()))
        .await
        .unwrap();
    db.execute_raw(sea_orm::Statement::from_string(
        db.get_database_backend(),
        "UPDATE soundscape_mixes SET name = 'planted'",
    ))
    .await
    .unwrap();

    let listed = repo.list_for(UserId::new(OWNER)).await.unwrap();

    assert_eq!(listed[0].name, data_protection::Unreadable::NAME);
}

#[tokio::test]
async fn one_unreadable_name_does_not_fail_the_whole_list() {
    let (_dir, db) = open().await;
    let repo = repository_on(db.clone()).await;
    let sound = make_sound(&db, "rain").await;
    repo.create(new_mix(OWNER, "fine", &[sound], Utc::now()))
        .await
        .unwrap();
    let other = SeaOrmMixRepository::new(db.clone(), protector_for(&db, 2).await);

    let listed = other.list_for(UserId::new(OWNER)).await.unwrap();
    let refused = other
        .create(new_mix(OWNER, "new", &[sound], Utc::now()))
        .await;

    assert_eq!(listed[0].name, data_protection::Unreadable::NAME);
    assert!(refused.is_err());
}
