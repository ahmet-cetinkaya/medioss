//! Moves every stored protected value between its plain and its sealed form.
//!
//! `convert_all` seals what is plain and then wipes the plain copies that the
//! database file and its journal still hold. `revert_all` is the way back.
//! Both are safe to stop at any point and to start again: each value is
//! rewritten on its own, read back and compared before it is committed, so a
//! stopped run leaves every value either plain or sealed, never lost.

use std::path::Path;

use data_protection::{KeyRingError, Protector, Purpose};
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement, TransactionTrait};

use super::{
    database::Database,
    encryption_conversion_error::ConversionError,
    encryption_tables::{ProtectedColumn, PROTECTED_COLUMNS},
};

const BATCH_SIZE: i64 = 200;
const AVATAR_FOLDER: [&str; 2] = ["media", "identity"];
const AVATAR_FILE_PREFIX: &str = "avatar-";
const PARTIAL_FILE_EXTENSION: &str = "sealing";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct ConversionReport {
    pub rows_changed: u64,
    pub avatars_changed: u64,
    /// Sealed-looking values that do not open (a deleted member's leftover, a
    /// damaged value). They are left as they are and read as unreadable.
    pub left_unreadable: u64,
    /// Plain values whose member's key does not open. They stay plain, read as
    /// unreadable once the data is converted, and never stop the start.
    /// `encrypt-data` tries them again; a start does not, because it skips a
    /// conversion that is done.
    pub left_plain: u64,
    /// Plain values of a deleted member, blanked: the member asked for erasure
    /// and the value was never sealed, so it is cleared and not kept.
    pub blanked: u64,
    pub already_done: bool,
}

#[derive(Default)]
struct ColumnTally {
    changed: u64,
    left_unreadable: u64,
    left_plain: u64,
    blanked: u64,
}

impl ColumnTally {
    fn add(&mut self, other: ColumnTally) {
        self.changed += other.changed;
        self.left_unreadable += other.left_unreadable;
        self.left_plain += other.left_plain;
        self.blanked += other.blanked;
    }
}

enum RowAction {
    Keep,
    LeftUnreadable,
    LeftPlain,
    Blank,
    Rewrite { plain: String, stored: String },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Direction {
    Seal,
    Open,
}

struct StoredRow {
    id: i64,
    user_id: i64,
    value: String,
}

/// Seals every plain value, writes the marker, then wipes the freed pages and
/// the journal and records that too. Starts where an earlier run stopped.
pub async fn convert_all(
    database: &Database,
    protector: &Protector,
    data_dir: &Path,
) -> Result<ConversionReport, ConversionError> {
    if protector.is_wiped().await? {
        return Ok(ConversionReport {
            already_done: true,
            ..ConversionReport::default()
        });
    }
    let mut report = ConversionReport::default();
    if !protector.is_converted() {
        let tally = rewrite_all_columns(&database.connection, protector, Direction::Seal).await?;
        report.rows_changed = tally.changed;
        report.left_unreadable = tally.left_unreadable;
        report.left_plain = tally.left_plain;
        report.blanked = tally.blanked;
        report.avatars_changed = rewrite_avatars(protector, data_dir, Direction::Seal).await?;
        protector.record_converted().await?;
    }
    wipe_plain_copies(database, protector).await?;
    protector.record_wiped().await?;
    Ok(report)
}

/// Opens every sealed value and writes it back as plain. Refuses before the
/// first write when a value does not open. The markers go first, so a run that
/// stops part way leaves values the server still reads and converts again.
pub async fn revert_all(
    database: &Database,
    protector: &Protector,
    data_dir: &Path,
) -> Result<ConversionReport, ConversionError> {
    refuse_unopenable_values(&database.connection, protector, data_dir).await?;
    protector.clear_conversion_markers().await?;
    Ok(ConversionReport {
        rows_changed: rewrite_all_columns(&database.connection, protector, Direction::Open)
            .await?
            .changed,
        avatars_changed: rewrite_avatars(protector, data_dir, Direction::Open).await?,
        ..ConversionReport::default()
    })
}

async fn rewrite_all_columns(
    connection: &DatabaseConnection,
    protector: &Protector,
    direction: Direction,
) -> Result<ColumnTally, ConversionError> {
    let mut tally = ColumnTally::default();
    for column in &PROTECTED_COLUMNS {
        tally.add(rewrite_column(connection, protector, column, direction).await?);
    }
    Ok(tally)
}

async fn rewrite_column(
    connection: &DatabaseConnection,
    protector: &Protector,
    column: &ProtectedColumn,
    direction: Direction,
) -> Result<ColumnTally, ConversionError> {
    let mut tally = ColumnTally::default();
    let mut after_id = 0;
    loop {
        let batch = fetch_batch(connection, column, after_id).await?;
        let Some(last) = batch.last() else {
            return Ok(tally);
        };
        after_id = last.id;
        for row in &batch {
            match next_action(protector, column, direction, row).await? {
                RowAction::Keep => {}
                RowAction::LeftUnreadable => {
                    tracing::warn!(
                        table = column.table,
                        id = row.id,
                        user_id = row.user_id,
                        "a sealed value does not open; left as it is"
                    );
                    tally.left_unreadable += 1;
                }
                RowAction::LeftPlain => {
                    tracing::warn!(
                        table = column.table,
                        id = row.id,
                        user_id = row.user_id,
                        "a plain value has no usable key; left as it is"
                    );
                    tally.left_plain += 1;
                }
                RowAction::Blank => {
                    tracing::warn!(
                        table = column.table,
                        id = row.id,
                        user_id = row.user_id,
                        "a plain value of a deleted member was blanked"
                    );
                    blank_row(connection, column, row).await?;
                    tally.blanked += 1;
                }
                RowAction::Rewrite { plain, stored } => {
                    rewrite_row(
                        connection, protector, column, direction, row, &plain, &stored,
                    )
                    .await?;
                    tally.changed += 1;
                }
            }
        }
    }
}

async fn fetch_batch(
    connection: &DatabaseConnection,
    column: &ProtectedColumn,
    after_id: i64,
) -> Result<Vec<StoredRow>, ConversionError> {
    let statement = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        format!(
            "SELECT id, user_id, {col} FROM {table}
             WHERE id > ? AND {col} IS NOT NULL ORDER BY id LIMIT ?",
            col = column.column,
            table = column.table
        ),
        vec![after_id.into(), BATCH_SIZE.into()],
    );
    let mut rows = Vec::new();
    for row in connection.query_all_raw(statement).await? {
        rows.push(StoredRow {
            id: row.try_get_by_index(0)?,
            user_id: row.try_get_by_index(1)?,
            value: row.try_get_by_index(2)?,
        });
    }
    Ok(rows)
}

/// Rewrites one row in its own transaction, then reads it back and compares.
async fn rewrite_row(
    connection: &DatabaseConnection,
    protector: &Protector,
    column: &ProtectedColumn,
    direction: Direction,
    row: &StoredRow,
    plain: &str,
    new_value: &str,
) -> Result<(), ConversionError> {
    let transaction = connection.begin().await?;
    let update = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        format!(
            "UPDATE {table} SET {col} = ? WHERE id = ? AND {col} = ?",
            col = column.column,
            table = column.table
        ),
        vec![new_value.into(), row.id.into(), row.value.clone().into()],
    );
    if transaction.execute_raw(update).await?.rows_affected() != 1 {
        transaction.rollback().await?;
        return Err(ConversionError::RowChanged {
            table: column.table,
            id: row.id,
        });
    }
    let stored = read_back(&transaction, column, row.id).await?;
    if !is_expected(protector, column, direction, row, plain, &stored).await {
        transaction.rollback().await?;
        return Err(ConversionError::RowNotVerified {
            table: column.table,
            id: row.id,
        });
    }
    transaction.commit().await?;
    Ok(())
}

/// Clears a deleted member's value in its own transaction and reads it back.
async fn blank_row(
    connection: &DatabaseConnection,
    column: &ProtectedColumn,
    row: &StoredRow,
) -> Result<(), ConversionError> {
    let transaction = connection.begin().await?;
    let update = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        format!(
            "UPDATE {table} SET {col} = '' WHERE id = ? AND {col} = ?",
            col = column.column,
            table = column.table
        ),
        vec![row.id.into(), row.value.clone().into()],
    );
    if transaction.execute_raw(update).await?.rows_affected() != 1 {
        transaction.rollback().await?;
        return Err(ConversionError::RowChanged {
            table: column.table,
            id: row.id,
        });
    }
    if !read_back(&transaction, column, row.id).await?.is_empty() {
        transaction.rollback().await?;
        return Err(ConversionError::RowNotVerified {
            table: column.table,
            id: row.id,
        });
    }
    transaction.commit().await?;
    Ok(())
}

/// What to do with one row. The user's key is fetched here, before the
/// transaction, so sealing inside it needs no write to the key table.
async fn next_action(
    protector: &Protector,
    column: &ProtectedColumn,
    direction: Direction,
    row: &StoredRow,
) -> Result<RowAction, ConversionError> {
    let (user, record) = (row.user_id as u64, row.id as u64);
    match direction {
        Direction::Seal => {
            if row.value.is_empty() {
                return Ok(RowAction::Keep);
            }
            let opens = protector
                .open_sealed_text(column.purpose, user, record, &row.value)
                .await
                .is_some();
            if opens {
                return Ok(RowAction::Keep);
            }
            // A whole envelope that does not open is not plain text: sealing
            // it again would hide it from the revert and from the marker.
            if Protector::has_sealed_shape(&row.value) {
                return Ok(RowAction::LeftUnreadable);
            }
            let sealer = match protector.sealer_for(user).await {
                Ok(sealer) => sealer,
                Err(KeyRingError::UserDeleted) => return Ok(RowAction::Blank),
                Err(KeyRingError::KeyUnreadable) => return Ok(RowAction::LeftPlain),
                Err(error) => return Err(error.into()),
            };
            let stored = sealer.seal_text(column.purpose, record, &row.value)?;
            Ok(RowAction::Rewrite {
                plain: row.value.clone(),
                stored,
            })
        }
        Direction::Open => {
            if !Protector::is_sealed_text(&row.value) {
                return Ok(RowAction::Keep);
            }
            let opened = protector
                .open_sealed_text(column.purpose, user, record, &row.value)
                .await;
            match opened {
                Some(plain) => Ok(RowAction::Rewrite {
                    stored: plain.clone(),
                    plain,
                }),
                // Without the marker a value that merely looks sealed is plain
                // text a member wrote (an earlier reverse run already gave it back).
                None if !protector.is_converted() => Ok(RowAction::Keep),
                None => Err(ConversionError::UnopenableRow {
                    table: column.table,
                    id: row.id,
                }),
            }
        }
    }
}

async fn read_back(
    transaction: &impl ConnectionTrait,
    column: &ProtectedColumn,
    id: i64,
) -> Result<String, ConversionError> {
    let statement = Statement::from_sql_and_values(
        DatabaseBackend::Sqlite,
        format!(
            "SELECT {col} FROM {table} WHERE id = ?",
            col = column.column,
            table = column.table
        ),
        vec![id.into()],
    );
    let Some(row) = transaction.query_one_raw(statement).await? else {
        return Err(ConversionError::RowChanged {
            table: column.table,
            id,
        });
    };
    Ok(row.try_get_by_index(0)?)
}

async fn is_expected(
    protector: &Protector,
    column: &ProtectedColumn,
    direction: Direction,
    row: &StoredRow,
    plain: &str,
    stored: &str,
) -> bool {
    match direction {
        Direction::Seal => {
            protector
                .open_sealed_text(column.purpose, row.user_id as u64, row.id as u64, stored)
                .await
                .as_deref()
                == Some(plain)
        }
        Direction::Open => stored == plain,
    }
}

async fn refuse_unopenable_values(
    connection: &DatabaseConnection,
    protector: &Protector,
    data_dir: &Path,
) -> Result<(), ConversionError> {
    for column in &PROTECTED_COLUMNS {
        let mut after_id = 0;
        loop {
            let batch = fetch_batch(connection, column, after_id).await?;
            let Some(last) = batch.last() else { break };
            after_id = last.id;
            for row in &batch {
                next_action(protector, column, Direction::Open, row).await?;
            }
        }
    }
    for avatar in avatar_files(data_dir)? {
        if let Some(stored) = read_sealed_avatar(&avatar.path).await? {
            let user = avatar.user_id;
            if protector
                .open_sealed_file(Purpose::Avatar, user, user, &stored)
                .await
                .is_none()
            {
                return Err(ConversionError::UnopenableFile { path: avatar.path });
            }
        }
    }
    Ok(())
}

struct AvatarFile {
    user_id: u64,
    path: std::path::PathBuf,
}

/// Every avatar file, and a clean-up of the partial files that a stopped run
/// left next to them (the whole file is still in place, so nothing is lost).
fn avatar_files(data_dir: &Path) -> Result<Vec<AvatarFile>, ConversionError> {
    let root = AVATAR_FOLDER
        .iter()
        .fold(data_dir.to_path_buf(), |p, s| p.join(s));
    let io_error = |path: &Path| {
        let path = path.to_path_buf();
        move |source| ConversionError::Io { path, source }
    };
    let Ok(users) = std::fs::read_dir(&root) else {
        return Ok(Vec::new());
    };
    let mut files = Vec::new();
    for user_dir in users.flatten() {
        let Some(user_id) = user_dir
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u64>().ok())
        else {
            continue;
        };
        for entry in std::fs::read_dir(user_dir.path())
            .map_err(io_error(&user_dir.path()))?
            .flatten()
        {
            let path = entry.path();
            if path
                .extension()
                .is_some_and(|e| e == PARTIAL_FILE_EXTENSION)
            {
                std::fs::remove_file(&path).map_err(io_error(&path))?;
            } else if entry
                .file_name()
                .to_string_lossy()
                .starts_with(AVATAR_FILE_PREFIX)
            {
                files.push(AvatarFile { user_id, path });
            }
        }
    }
    Ok(files)
}

async fn read_sealed_avatar(path: &Path) -> Result<Option<Vec<u8>>, ConversionError> {
    let stored = tokio::fs::read(path)
        .await
        .map_err(|source| ConversionError::Io {
            path: path.to_path_buf(),
            source,
        })?;
    Ok(Protector::is_sealed_file(&stored).then_some(stored))
}

async fn rewrite_avatars(
    protector: &Protector,
    data_dir: &Path,
    direction: Direction,
) -> Result<u64, ConversionError> {
    let mut changed = 0;
    for avatar in avatar_files(data_dir)? {
        if rewrite_avatar(protector, &avatar, direction).await? {
            changed += 1;
        }
    }
    Ok(changed)
}

/// The file is written next to the old one, flushed, renamed over it and the
/// folder flushed (`write_durably`), and read back before the run goes on.
async fn rewrite_avatar(
    protector: &Protector,
    avatar: &AvatarFile,
    direction: Direction,
) -> Result<bool, ConversionError> {
    let io_error = |source| ConversionError::Io {
        path: avatar.path.clone(),
        source,
    };
    let stored = tokio::fs::read(&avatar.path).await.map_err(io_error)?;
    let user = avatar.user_id;
    let sealed_form = Protector::is_sealed_file(&stored);
    let replacement = match (direction, sealed_form) {
        (Direction::Seal, false) => {
            protector
                .sealer_for(user)
                .await?
                .seal_file(Purpose::Avatar, user, &stored)?
        }
        (Direction::Open, true) => protector
            .open_sealed_file(Purpose::Avatar, user, user, &stored)
            .await
            .ok_or_else(|| ConversionError::UnopenableFile {
                path: avatar.path.clone(),
            })?,
        _ => return Ok(false),
    };
    if direction == Direction::Seal {
        let opens_equal = protector
            .open_sealed_file(Purpose::Avatar, user, user, &replacement)
            .await
            .is_some_and(|opened| opened == stored);
        if !opens_equal {
            return Err(ConversionError::FileNotVerified {
                path: avatar.path.clone(),
            });
        }
    }
    crate::avatar_store::write_durably(&avatar.path, &replacement)
        .await
        .map_err(io_error)?;
    if tokio::fs::read(&avatar.path).await.map_err(io_error)? != replacement {
        return Err(ConversionError::FileNotVerified {
            path: avatar.path.clone(),
        });
    }
    Ok(true)
}

/// Compacts the database file so the pages that held plain values are
/// rewritten, then truncates the journal. `secure_delete` is on for every
/// connection, so freed content is zeroed. Temporary tables stay in memory,
/// so no plain page lands in a temp file.
async fn wipe_plain_copies(
    database: &Database,
    protector: &Protector,
) -> Result<(), ConversionError> {
    let mut connection = database.pool.acquire().await?;
    sqlx::query("PRAGMA temp_store = MEMORY")
        .execute(&mut *connection)
        .await?;
    sqlx::query("VACUUM").execute(&mut *connection).await?;
    drop(connection);
    if !protector.truncate_journal().await? {
        return Err(ConversionError::JournalBusy);
    }
    Ok(())
}

#[cfg(test)]
#[path = "encryption_conversion.tests.rs"]
mod tests;
