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
async fn a_plain_row_of_a_deleted_member_is_blanked_and_the_run_still_ends() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture
        .protector
        .destroy_key(SECOND_USER as u64)
        .await
        .unwrap();

    let report = fixture.convert().await.unwrap();

    assert!(report.blanked >= 1, "{report:?}");
    assert_eq!(report.left_plain, 0);
    assert_eq!(
        fixture
            .stored("mood_tracker_entries", "note", 2)
            .await
            .as_deref(),
        Some("")
    );
    let sealed = fixture
        .stored("mood_tracker_entries", "note", 1)
        .await
        .unwrap();
    assert!(
        Protector::is_sealed_text(&sealed),
        "a live member is sealed"
    );
    assert!(fixture.protector.is_wiped().await.unwrap());
    assert!(
        !fixture
            .database_files()
            .iter()
            .any(|bytes| contains(bytes, &format!("{MARKER} mood 2"))),
        "no plain copy of the blanked value stays in the database files"
    );
}

#[tokio::test]
async fn a_plain_row_of_a_member_whose_key_does_not_open_stays_plain() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    let other = crate::test_support::test_protector(&fixture.database.connection).await;
    other.sealer_for(SECOND_USER as u64).await.unwrap();
    fixture
        .run("UPDATE data_protection_user_keys SET sealed = x'00' WHERE user_id = 8")
        .await;

    let report = fixture.convert().await.unwrap();

    assert!(report.left_plain >= 1, "{report:?}");
    assert_eq!(report.blanked, 0);
    assert_eq!(
        fixture
            .stored("mood_tracker_entries", "note", 2)
            .await
            .unwrap(),
        format!("{MARKER} mood 2")
    );
    assert!(fixture.protector.is_wiped().await.unwrap());
}

#[tokio::test]
async fn a_sealed_row_of_a_deleted_member_is_left_alone_and_the_run_still_ends() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    let leftover = fixture
        .protector
        .sealer_for(SECOND_USER as u64)
        .await
        .unwrap()
        .seal_text(Purpose::MoodNote, 2, "left behind")
        .unwrap();
    fixture
        .run(&format!(
            "UPDATE mood_tracker_entries SET note = '{leftover}' WHERE id = 2"
        ))
        .await;
    fixture
        .protector
        .destroy_key(SECOND_USER as u64)
        .await
        .unwrap();
    fixture
        .run("DELETE FROM meditation_notes WHERE user_id = 8")
        .await;
    fixture
        .run("DELETE FROM soundscape_mixes WHERE user_id = 8")
        .await;

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.left_unreadable, 1);
    assert_eq!(
        fixture
            .stored("mood_tracker_entries", "note", 2)
            .await
            .as_deref(),
        Some(leftover.as_str())
    );
    assert!(fixture.protector.is_wiped().await.unwrap());
}

#[tokio::test]
async fn a_sealed_value_that_does_not_open_is_not_sealed_a_second_time() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture.convert().await.unwrap();
    let mut damaged = fixture.stored("meditation_notes", "text", 2).await.unwrap();
    damaged.insert(damaged.len() - 2, 'A');
    fixture
        .run(&format!(
            "UPDATE meditation_notes SET text = '{damaged}' WHERE id = 2"
        ))
        .await;
    fixture.protector.clear_conversion_markers().await.unwrap();

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.left_unreadable, 1);
    assert_eq!(report.rows_changed, 0);
    let stored = fixture.stored("meditation_notes", "text", 2).await.unwrap();
    assert_eq!(stored, damaged);
    assert!(matches!(
        fixture.revert().await.unwrap_err(),
        ConversionError::UnopenableRow { .. }
    ));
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

#[tokio::test]
async fn a_plain_note_that_starts_with_the_sealed_prefix_is_still_converted_and_reads_back() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture
        .run("UPDATE meditation_notes SET text = 'enc1:AAAA not a sealed value' WHERE id = 1")
        .await;

    let report = fixture.convert().await.unwrap();

    assert_eq!(report.rows_changed, 6, "the look-alike counts as plain");
    let stored = fixture.stored("meditation_notes", "text", 1).await.unwrap();
    assert_eq!(
        fixture
            .protector
            .open_text(Purpose::PracticeNote, FIRST_USER as u64, 1, &stored)
            .await,
        "enc1:AAAA not a sealed value"
    );
    fixture.revert().await.unwrap();
    assert_eq!(
        fixture
            .stored("meditation_notes", "text", 1)
            .await
            .as_deref(),
        Some("enc1:AAAA not a sealed value")
    );
}

#[tokio::test]
async fn a_second_revert_leaves_a_plain_look_alike_alone() {
    let fixture = Fixture::open().await;
    fixture.insert_plain_rows().await;
    fixture
        .run("UPDATE meditation_notes SET text = 'enc1:AAAA not a sealed value' WHERE id = 1")
        .await;
    fixture.convert().await.unwrap();
    fixture.revert().await.unwrap();

    let report = fixture.revert().await.unwrap();

    assert_eq!(report.rows_changed, 0);
    assert_eq!(
        fixture
            .stored("meditation_notes", "text", 1)
            .await
            .as_deref(),
        Some("enc1:AAAA not a sealed value")
    );
}

#[tokio::test]
async fn the_reference_data_set_converts_well_inside_the_time_budget() {
    const BUDGET: std::time::Duration = std::time::Duration::from_secs(60);
    let fixture = Fixture::open().await;
    // 1000 mood entries and 500 notes as in the performance reference set,
    // spread over four members.
    fixture
        .run(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 1000)
             INSERT INTO mood_tracker_entries (user_id, score, note, recorded_at, updated_at)
             SELECT i % 4 + 1, 3, '{MARKER} mood ' || i, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z' FROM n"
        ))
        .await;
    fixture
        .run(&format!(
            "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
             INSERT INTO meditation_notes (user_id, meditation_id, text, created_at, updated_at)
             SELECT i % 4 + 1, 1, '{MARKER} note ' || i, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z' FROM n"
        ))
        .await;

    let started = std::time::Instant::now();
    let report = fixture.convert().await.unwrap();
    let elapsed = started.elapsed();

    eprintln!("converted {} values in {elapsed:?}", report.rows_changed);
    assert_eq!(report.rows_changed, 1500);
    assert!(elapsed < BUDGET, "conversion took {elapsed:?}");
    for bytes in fixture.database_files() {
        assert!(!contains(&bytes, MARKER));
    }
}

#[tokio::test]
#[ignore = "measurement for docs/PERFORMANCE.md, run with --ignored --nocapture"]
async fn measure_the_cost_of_opening_one_hundred_notes() {
    use mood_tracker_application::ports::MoodEntryRepository;
    use mood_tracker_infrastructure::persistence::SeaOrmMoodEntryRepository;

    let fixture = Fixture::open().await;
    let repository = SeaOrmMoodEntryRepository::new(
        fixture.database.connection.clone(),
        fixture.protector.clone(),
    );
    let user = kernel::UserId::new(FIRST_USER);
    for index in 0..100 {
        repository
            .insert(
                user,
                mood_tracker_domain::MoodScore::new(3).unwrap(),
                Some(format!(
                    "a note of about eighty characters, number {index}, to read back later...."
                )),
                chrono::Utc::now(),
            )
            .await
            .unwrap();
    }
    let time_list = || async {
        let mut samples = Vec::new();
        for _ in 0..200 {
            let started = std::time::Instant::now();
            let listed = repository.list_all_for_user(user).await.unwrap();
            assert_eq!(listed.len(), 100);
            samples.push(started.elapsed());
        }
        samples.sort();
        samples[samples.len() * 95 / 100]
    };
    let sealed = time_list().await;
    fixture.run("UPDATE mood_tracker_entries SET note = 'plain note of about eighty characters, number 1, to read back later....'").await;
    let plain = time_list().await;
    eprintln!(
        "100 sealed notes p95 {sealed:?}, plain p95 {plain:?} (plain read before the marker)"
    );
}
