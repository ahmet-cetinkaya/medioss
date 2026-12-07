use data_protection::{Protector, Purpose};
use sea_orm::{ConnectionTrait, DatabaseBackend, Statement};

use super::{convert_all, revert_all, ConversionError, ConversionReport};
use crate::bootstrap::database::{self, Database};

const MARKER: &str = "ZXQV-plain-marker-9917";
const FIRST_USER: i64 = 7;
const SECOND_USER: i64 = 8;
const AVATAR_BYTES: &[u8] = b"RIFF-plain-avatar-bytes";

struct Fixture {
    directory: tempfile::TempDir,
    database: Database,
    protector: Protector,
}

impl Fixture {
    async fn open() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let database = database::open(&directory.path().join("medioss.db"))
            .await
            .unwrap();
        let connection = &database.connection;
        meditation_infrastructure::migrations::migrate(connection)
            .await
            .unwrap();
        soundscape_infrastructure::migrations::migrate(connection)
            .await
            .unwrap();
        mood_tracker_infrastructure::migrations::migrate(connection)
            .await
            .unwrap();
        let protector = crate::test_support::test_protector(connection).await;
        Self {
            directory,
            database,
            protector,
        }
    }

    async fn run(&self, sql: &str) {
        self.database
            .connection
            .execute_raw(Statement::from_string(DatabaseBackend::Sqlite, sql))
            .await
            .unwrap();
    }

    async fn insert_plain_rows(&self) {
        for (id, user) in [(1, FIRST_USER), (2, SECOND_USER)] {
            self.run(&format!(
                "INSERT INTO mood_tracker_entries (id, user_id, score, note, recorded_at, updated_at)
                 VALUES ({id}, {user}, 3, '{MARKER} mood {id}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
            ))
            .await;
            self.run(&format!(
                "INSERT INTO meditation_notes (id, user_id, meditation_id, text, created_at, updated_at)
                 VALUES ({id}, {user}, 1, '{MARKER} note {id}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
            ))
            .await;
            self.run(&format!(
                "INSERT INTO soundscape_mixes (id, user_id, name, created_at, updated_at)
                 VALUES ({id}, {user}, '{MARKER} mix {id}', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
            ))
            .await;
        }
        self.run(&format!(
            "INSERT INTO mood_tracker_entries (id, user_id, score, note, recorded_at, updated_at)
             VALUES (3, {FIRST_USER}, 4, NULL, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')"
        ))
        .await;
    }

    fn avatar_path(&self, user: i64, name: &str) -> std::path::PathBuf {
        let folder = self
            .directory
            .path()
            .join("media")
            .join("identity")
            .join(user.to_string());
        std::fs::create_dir_all(&folder).unwrap();
        folder.join(name)
    }

    fn plant_avatar(&self, user: i64) -> std::path::PathBuf {
        let path = self.avatar_path(user, "avatar-0000000000000001.webp");
        std::fs::write(&path, AVATAR_BYTES).unwrap();
        path
    }

    async fn stored(&self, table: &str, column: &str, id: i64) -> Option<String> {
        let statement = Statement::from_string(
            DatabaseBackend::Sqlite,
            format!("SELECT {column} FROM {table} WHERE id = {id}"),
        );
        let row = self
            .database
            .connection
            .query_one_raw(statement)
            .await
            .unwrap()
            .unwrap();
        row.try_get_by_index::<Option<String>>(0).unwrap()
    }

    async fn convert(&self) -> Result<ConversionReport, ConversionError> {
        convert_all(&self.database, &self.protector, self.directory.path()).await
    }

    async fn revert(&self) -> Result<ConversionReport, ConversionError> {
        revert_all(&self.database, &self.protector, self.directory.path()).await
    }

    /// The database file, its journal and the shared-memory file, as bytes.
    fn database_files(&self) -> Vec<Vec<u8>> {
        ["medioss.db", "medioss.db-wal", "medioss.db-shm"]
            .iter()
            .filter_map(|name| std::fs::read(self.directory.path().join(name)).ok())
            .collect()
    }
}

fn contains(bytes: &[u8], needle: &str) -> bool {
    bytes
        .windows(needle.len())
        .any(|window| window == needle.as_bytes())
}

#[tokio::test]
async fn conversion_seals_every_value_and_leaves_no_plain_copy_in_the_database_files() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    let avatar = fixture.plant_avatar(FIRST_USER);
    assert!(fixture
        .database_files()
        .iter()
        .any(|bytes| contains(bytes, MARKER)));

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.rows_changed, 6);
    assert_eq!(report.avatars_changed, 1);
    let stored = fixture.stored("meditation_notes", "text", 1).await.unwrap();
    assert!(Protector::is_sealed_text(&stored));
    assert_eq!(
        fixture
            .protector
            .open_text(Purpose::PracticeNote, FIRST_USER as u64, 1, &stored)
            .await,
        format!("{MARKER} note 1")
    );
    assert_eq!(
        fixture.stored("mood_tracker_entries", "note", 3).await,
        None
    );
    assert!(Protector::is_sealed_file(&std::fs::read(&avatar).unwrap()));
    for bytes in fixture.database_files() {
        assert!(
            !contains(&bytes, MARKER),
            "plain text left in a database file"
        );
    }
    assert!(!contains(&std::fs::read(&avatar).unwrap(), "plain-avatar"));
}

#[tokio::test]
async fn a_second_run_changes_nothing() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture.convert().await.unwrap();
    let before = fixture.stored("mood_tracker_entries", "note", 1).await;

    let report = fixture.convert().await.unwrap();

    assert!(report.already_done);
    assert_eq!(
        fixture.stored("mood_tracker_entries", "note", 1).await,
        before
    );
}

#[tokio::test]
async fn a_run_stopped_after_the_marker_finishes_the_wipe() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture.convert().await.unwrap();
    fixture
        .run("DELETE FROM data_protection_state WHERE key = 'wiped'")
        .await;

    let report = fixture.convert().await.unwrap();

    assert!(!report.already_done);
    assert_eq!(report.rows_changed, 0);
    assert!(fixture.protector.is_wiped().await.unwrap());
}

#[tokio::test]
async fn a_run_stopped_half_way_continues_and_keeps_every_value() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    let sealed = fixture
        .protector
        .sealer_for(FIRST_USER as u64)
        .await
        .unwrap()
        .seal_text(Purpose::MixName, 1, &format!("{MARKER} mix 1"))
        .unwrap();
    fixture
        .run(&format!(
            "UPDATE soundscape_mixes SET name = '{sealed}' WHERE id = 1"
        ))
        .await;
    let avatar = fixture.plant_avatar(FIRST_USER);
    std::fs::write(avatar.with_extension("sealing"), b"half a file").unwrap();

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.rows_changed, 5, "the sealed mix name is skipped");
    assert!(!avatar.with_extension("sealing").exists());
    let stored = fixture.stored("soundscape_mixes", "name", 1).await.unwrap();
    assert_eq!(
        fixture
            .protector
            .open_text(Purpose::MixName, FIRST_USER as u64, 1, &stored)
            .await,
        format!("{MARKER} mix 1")
    );
}

#[tokio::test]
async fn a_failing_row_stops_the_run_and_leaves_its_plain_value_and_the_marker_unset() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture
        .protector
        .destroy_key(SECOND_USER as u64)
        .await
        .unwrap();

    let error = fixture.convert().await.unwrap_err();

    assert!(matches!(error, ConversionError::Key(_)), "{error}");
    assert_eq!(
        fixture
            .stored("mood_tracker_entries", "note", 2)
            .await
            .as_deref(),
        Some(format!("{MARKER} mood 2").as_str())
    );
    assert!(!fixture.protector.is_converted());
    assert!(!fixture.protector.is_wiped().await.unwrap());
}

#[tokio::test]
async fn reverting_gives_back_every_plain_value_and_clears_the_markers() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    let avatar = fixture.plant_avatar(SECOND_USER);
    fixture.convert().await.unwrap();

    let report = fixture.revert().await.unwrap();

    assert_eq!(report.rows_changed, 6);
    assert_eq!(report.avatars_changed, 1);
    assert_eq!(
        fixture
            .stored("mood_tracker_entries", "note", 2)
            .await
            .as_deref(),
        Some(format!("{MARKER} mood 2").as_str())
    );
    assert_eq!(
        fixture
            .stored("soundscape_mixes", "name", 1)
            .await
            .as_deref(),
        Some(format!("{MARKER} mix 1").as_str())
    );
    assert_eq!(std::fs::read(&avatar).unwrap(), AVATAR_BYTES);
    assert!(!fixture.protector.is_converted());
    assert!(!fixture.protector.is_wiped().await.unwrap());
}

#[tokio::test]
async fn converting_again_after_a_revert_ends_with_the_same_values() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture.convert().await.unwrap();
    fixture.revert().await.unwrap();

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.rows_changed, 6);
    let stored = fixture
        .stored("mood_tracker_entries", "note", 1)
        .await
        .unwrap();
    assert_eq!(
        fixture
            .protector
            .open_text(Purpose::MoodNote, FIRST_USER as u64, 1, &stored)
            .await,
        format!("{MARKER} mood 1")
    );
}

#[tokio::test]
async fn a_revert_refuses_before_it_writes_when_one_value_does_not_open() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture.convert().await.unwrap();
    let mut tampered = fixture.stored("meditation_notes", "text", 2).await.unwrap();
    tampered.insert(tampered.len() - 2, 'A');
    fixture
        .run(&format!(
            "UPDATE meditation_notes SET text = '{tampered}' WHERE id = 2"
        ))
        .await;
    let before = fixture.stored("mood_tracker_entries", "note", 1).await;

    let error = fixture.revert().await.unwrap_err();

    assert!(
        matches!(error, ConversionError::UnopenableRow { .. }),
        "{error}"
    );
    assert_eq!(
        fixture.stored("mood_tracker_entries", "note", 1).await,
        before
    );
    assert!(
        fixture.protector.is_converted(),
        "markers stay when nothing was written"
    );
}
