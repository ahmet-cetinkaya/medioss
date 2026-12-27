//! `PlaybackStateRepository` over SeaORM/SQLite.
use std::collections::HashSet;

use async_trait::async_trait;
use kernel::UserId;
use meditation_application::ports::{PlaybackState, PlaybackStateRepository};
use sea_orm::{
    sea_query::OnConflict, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder,
    Set,
};

use crate::persistence::entities::playback_state as table;

pub struct SeaOrmPlaybackRepository {
    db: DatabaseConnection,
}

impl SeaOrmPlaybackRepository {
    /// Wraps a shared connection.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }

    /// Saves one column of the row in a single statement. A read followed by
    /// an insert lets two first saves of the same row race, and the second
    /// one fails on the primary key (a 500 for the reader of the position).
    async fn upsert(
        &self,
        user_id: UserId,
        meditation_id: i64,
        changed: table::Column,
        mutate: impl Fn(&mut table::ActiveModel),
    ) -> Result<(), String> {
        let mut row = table::ActiveModel {
            user_id: Set(user_id.value()),
            meditation_id: Set(meditation_id),
            position_ms: Set(0),
            completed: Set(false),
            updated_at: Set(chrono::Utc::now().to_rfc3339()),
        };
        mutate(&mut row);
        let on_conflict = OnConflict::columns([table::Column::UserId, table::Column::MeditationId])
            .update_columns([changed, table::Column::UpdatedAt])
            .to_owned();
        table::Entity::insert(row)
            .on_conflict(on_conflict)
            .exec_without_returning(&self.db)
            .await
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
}

#[async_trait]
impl PlaybackStateRepository for SeaOrmPlaybackRepository {
    async fn upsert_position(
        &self,
        user_id: UserId,
        meditation_id: i64,
        position_ms: i64,
    ) -> Result<(), String> {
        self.upsert(user_id, meditation_id, table::Column::PositionMs, |row| {
            row.position_ms = Set(position_ms);
        })
        .await
    }

    async fn set_completed(
        &self,
        user_id: UserId,
        meditation_id: i64,
        completed: bool,
    ) -> Result<(), String> {
        self.upsert(user_id, meditation_id, table::Column::Completed, |row| {
            row.completed = Set(completed);
        })
        .await
    }

    async fn reset_position(&self, user_id: UserId, meditation_id: i64) -> Result<(), String> {
        self.upsert(user_id, meditation_id, table::Column::PositionMs, |row| {
            row.position_ms = Set(0);
        })
        .await
    }

    async fn get(
        &self,
        user_id: UserId,
        meditation_id: i64,
    ) -> Result<Option<PlaybackState>, String> {
        let model = table::Entity::find_by_id((user_id.value(), meditation_id))
            .one(&self.db)
            .await
            .map_err(|e| e.to_string())?;
        Ok(model.map(|row| PlaybackState {
            position_ms: row.position_ms,
            completed: row.completed,
        }))
    }

    async fn list_touched(
        &self,
        user_id: UserId,
    ) -> Result<Vec<(i64, chrono::DateTime<chrono::Utc>)>, String> {
        let rows = table::Entity::find()
            .filter(table::Column::UserId.eq(user_id.value()))
            .order_by_desc(table::Column::UpdatedAt)
            .all(&self.db)
            .await
            .map_err(|e| e.to_string())?;
        rows.into_iter()
            .map(|row| {
                let updated_at = chrono::DateTime::parse_from_rfc3339(&row.updated_at)
                    .map(|value| value.with_timezone(&chrono::Utc))
                    .map_err(|error| format!("corrupt updated_at {error}"))?;
                Ok((row.meditation_id, updated_at))
            })
            .collect()
    }

    async fn list_completed(&self, user_id: UserId) -> Result<HashSet<i64>, String> {
        let rows = table::Entity::find()
            .filter(table::Column::UserId.eq(user_id.value()))
            .filter(table::Column::Completed.eq(true))
            .all(&self.db)
            .await
            .map_err(|e| e.to_string())?;
        Ok(rows.into_iter().map(|row| row.meditation_id).collect())
    }

    async fn delete_all_for_user(&self, user_id: UserId) -> Result<u64, String> {
        let rows = table::Entity::delete_many()
            .filter(table::Column::UserId.eq(user_id.value()))
            .exec(&self.db)
            .await
            .map_err(|e| e.to_string())?
            .rows_affected;
        Ok(rows)
    }
}

#[cfg(test)]
#[path = "playback_repository.tests.rs"]
mod tests;
