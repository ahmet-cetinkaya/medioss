use data_protection::ServerKey;
use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};

use super::{run_encryption_command, EncryptionCommand, EncryptionCommandError};
use crate::bootstrap::{
    database, encryption_conversion::ConversionReport, migrations::migrate_all, try_acquire,
};
use crate::config::EncryptionKey;

const MARKER: &str = "ZXQV-command-marker-4421";
const LOCK_RETRY_ATTEMPTS: u32 = 50;
const LOCK_RETRY_DELAY: std::time::Duration = std::time::Duration::from_millis(20);

fn encryption_key(byte: u8) -> EncryptionKey {
    EncryptionKey::new_for_tests(ServerKey::parse(&format!("{byte:02x}").repeat(32)).unwrap())
}

/// The first command's lock can look held for a moment after it is dropped:
/// a process another test starts at that instant carries a copy of the lock
/// file until it runs its program. A second call on the same directory then
/// retries instead of failing on that race.
async fn run_when_unlocked(
    command: EncryptionCommand,
    data_dir: &std::path::Path,
    encryption_key: &EncryptionKey,
) -> Result<ConversionReport, EncryptionCommandError> {
    let mut attempts_left = LOCK_RETRY_ATTEMPTS;
    loop {
        match run_encryption_command(command, data_dir, encryption_key).await {
            Err(EncryptionCommandError::Lock(_)) if attempts_left > 0 => {
                attempts_left -= 1;
                tokio::time::sleep(LOCK_RETRY_DELAY).await;
            }
            outcome => return outcome,
        }
    }
}

async fn data_dir_with_a_plain_note() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    let database = database::open(&directory.path().join("medioss.db"))
        .await
        .unwrap();
    migrate_all(&database).await;
    database
        .connection
        .execute_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            format!(
                "INSERT INTO meditation_notes (id, user_id, meditation_id, text, created_at, updated_at)
                 VALUES (1, 5, 1, '{MARKER}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
            ),
        ))
        .await
        .unwrap();
    database.pool.close().await;
    directory
}

async fn stored_note(directory: &std::path::Path) -> String {
    let database = database::open(&directory.join("medioss.db")).await.unwrap();
    let row = database
        .connection
        .query_one_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "SELECT text FROM meditation_notes WHERE id = 1",
        ))
        .await
        .unwrap()
        .unwrap();
    database.pool.close().await;
    row.try_get_by_index(0).unwrap()
}

#[tokio::test]
async fn decrypt_after_encrypt_gives_every_value_back() {
    let directory = data_dir_with_a_plain_note().await;
    let key = encryption_key(1);

    let encrypted = run_when_unlocked(EncryptionCommand::Encrypt, directory.path(), &key)
        .await
        .unwrap();
    let sealed = stored_note(directory.path()).await;
    let decrypted = run_when_unlocked(EncryptionCommand::Decrypt, directory.path(), &key)
        .await
        .unwrap();

    assert_eq!(encrypted.rows_changed, 1);
    assert!(sealed.starts_with("enc1:"), "{sealed}");
    assert_eq!(decrypted.rows_changed, 1);
    assert_eq!(stored_note(directory.path()).await, MARKER);
}

#[tokio::test]
async fn encrypt_again_converts_a_plain_value_planted_after_the_conversion() {
    let directory = data_dir_with_a_plain_note().await;
    let key = encryption_key(1);
    run_when_unlocked(EncryptionCommand::Encrypt, directory.path(), &key)
        .await
        .unwrap();
    let database = database::open(&directory.path().join("medioss.db"))
        .await
        .unwrap();
    database
        .connection
        .execute_raw(Statement::from_string(
            DatabaseBackend::Sqlite,
            "UPDATE meditation_notes SET text = 'planted' WHERE id = 1",
        ))
        .await
        .unwrap();
    database.pool.close().await;

    let report = run_when_unlocked(EncryptionCommand::Encrypt, directory.path(), &key)
        .await
        .unwrap();

    assert_eq!(report.rows_changed, 1);
    assert!(stored_note(directory.path()).await.starts_with("enc1:"));
}

#[tokio::test]
async fn both_commands_refuse_while_a_server_holds_the_lock_and_change_nothing() {
    let directory = data_dir_with_a_plain_note().await;
    let _server_lock = try_acquire(directory.path()).unwrap();

    for command in [EncryptionCommand::Encrypt, EncryptionCommand::Decrypt] {
        let error = run_encryption_command(command, directory.path(), &encryption_key(1))
            .await
            .unwrap_err();
        assert!(matches!(error, EncryptionCommandError::Lock(_)), "{error}");
    }

    assert_eq!(stored_note(directory.path()).await, MARKER);
}

#[tokio::test]
async fn the_commands_refuse_a_wrong_key_and_a_missing_database() {
    let directory = data_dir_with_a_plain_note().await;
    run_when_unlocked(
        EncryptionCommand::Encrypt,
        directory.path(),
        &encryption_key(1),
    )
    .await
    .unwrap();

    let wrong = run_when_unlocked(
        EncryptionCommand::Decrypt,
        directory.path(),
        &encryption_key(2),
    )
    .await
    .unwrap_err();
    let missing = run_when_unlocked(
        EncryptionCommand::Encrypt,
        tempfile::tempdir().unwrap().path(),
        &encryption_key(1),
    )
    .await
    .unwrap_err();

    assert!(matches!(wrong, EncryptionCommandError::Key(_)), "{wrong}");
    assert!(
        matches!(missing, EncryptionCommandError::NoDatabase(_)),
        "{missing}"
    );
    assert!(stored_note(directory.path()).await.starts_with("enc1:"));
}
