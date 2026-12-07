use async_trait::async_trait;
use chrono::{DateTime, Utc};
use data_protection::{Protector, Purpose, UserSealer};
use kernel::UserId;
use mood_tracker_application::ports::MoodEntryRepository;
use mood_tracker_domain::{MoodEntry, MoodScore};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter, QueryOrder, Set,
    TransactionTrait,
};

use crate::persistence::entities as table;

pub struct SeaOrmMoodEntryRepository {
    db: DatabaseConnection,
    protector: Protector,
}

impl SeaOrmMoodEntryRepository {
    pub fn new(db: DatabaseConnection, protector: Protector) -> Self {
        Self { db, protector }
    }

    /// The user's key for sealing a note, fetched before any transaction
    /// starts. A user with no note to seal needs none.
    async fn sealer_for(
        &self,
        user_id: UserId,
        note: &Option<String>,
    ) -> Result<Option<UserSealer>, String> {
        if note.is_none() {
            return Ok(None);
        }
        self.protector
            .sealer_for(user_id.value() as u64)
            .await
            .map(Some)
            .map_err(|error| error.to_string())
    }

    fn seal_note(
        sealer: &Option<UserSealer>,
        entry_id: i64,
        note: &Option<String>,
    ) -> Result<Option<String>, String> {
        match (sealer, note) {
            (Some(sealer), Some(text)) => sealer
                .seal_text(Purpose::MoodNote, entry_id as u64, text)
                .map(Some)
                .map_err(|error| error.to_string()),
            _ => Ok(None),
        }
    }

    /// Opens the stored note; a note that does not open reads as the
    /// unreadable marker, so one bad row never fails a whole list.
    async fn to_entry(&self, mut model: table::Model) -> Result<MoodEntry, String> {
        if let Some(stored) = model.note.take() {
            model.note = Some(
                self.protector
                    .open_text(
                        Purpose::MoodNote,
                        model.user_id as u64,
                        model.id as u64,
                        &stored,
                    )
                    .await,
            );
        }
        to_domain(model)
    }
}

fn to_domain(model: table::Model) -> Result<MoodEntry, String> {
    let score = MoodScore::new(model.score as u8).map_err(|error| error.to_string())?;
    let recorded_at = DateTime::parse_from_rfc3339(&model.recorded_at)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| format!("corrupt recorded_at {error}"))?;
    let updated_at = DateTime::parse_from_rfc3339(&model.updated_at)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| format!("corrupt updated_at {error}"))?;
    Ok(MoodEntry::new(
        model.id,
        UserId::new(model.user_id),
        score,
        model.note,
        recorded_at,
        updated_at,
    ))
}

#[async_trait]
impl MoodEntryRepository for SeaOrmMoodEntryRepository {
    async fn insert(
        &self,
        user_id: UserId,
        score: MoodScore,
        note: Option<String>,
        recorded_at: DateTime<Utc>,
    ) -> Result<MoodEntry, String> {
        let stamp = recorded_at.to_rfc3339();
        let sealer = self.sealer_for(user_id, &note).await?;
        let transaction = self.db.begin().await.map_err(|error| error.to_string())?;
        // The row is created without its note: the id decides the seal, and the
        // plain text is never bound to a statement.
        let created = table::ActiveModel {
            user_id: Set(user_id.value()),
            score: Set(i32::from(score.value())),
            note: Set(None),
            recorded_at: Set(stamp.clone()),
            updated_at: Set(stamp),
            ..Default::default()
        }
        .insert(&transaction)
        .await
        .map_err(|error| error.to_string())?;
        let sealed = Self::seal_note(&sealer, created.id, &note)?;
        let mut active: table::ActiveModel = created.into();
        active.note = Set(sealed);
        let stored = active
            .update(&transaction)
            .await
            .map_err(|error| error.to_string())?;
        transaction
            .commit()
            .await
            .map_err(|error| error.to_string())?;
        self.to_entry(stored).await
    }

    async fn update(
        &self,
        user_id: UserId,
        entry_id: i64,
        score: MoodScore,
        note: Option<String>,
        updated_at: DateTime<Utc>,
    ) -> Result<Option<MoodEntry>, String> {
        let Some(model) = table::Entity::find_by_id(entry_id)
            .filter(table::Column::UserId.eq(user_id.value()))
            .one(&self.db)
            .await
            .map_err(|error| error.to_string())?
        else {
            return Ok(None);
        };
        let sealer = self.sealer_for(user_id, &note).await?;
        let sealed = Self::seal_note(&sealer, model.id, &note)?;
        let mut active: table::ActiveModel = model.into();
        active.score = Set(i32::from(score.value()));
        active.note = Set(sealed);
        active.updated_at = Set(updated_at.to_rfc3339());
        let stored = active
            .update(&self.db)
            .await
            .map_err(|error| error.to_string())?;
        self.to_entry(stored).await.map(Some)
    }

    async fn delete(&self, user_id: UserId, entry_id: i64) -> Result<bool, String> {
        Ok(table::Entity::delete_by_id(entry_id)
            .filter(table::Column::UserId.eq(user_id.value()))
            .exec(&self.db)
            .await
            .map_err(|error| error.to_string())?
            .rows_affected
            == 1)
    }

    async fn list_all_for_user(&self, user_id: UserId) -> Result<Vec<MoodEntry>, String> {
        let models = table::Entity::find()
            .filter(table::Column::UserId.eq(user_id.value()))
            .order_by_desc(table::Column::RecordedAt)
            .order_by_desc(table::Column::Id)
            .all(&self.db)
            .await
            .map_err(|error| error.to_string())?;
        let mut entries = Vec::with_capacity(models.len());
        for model in models {
            entries.push(self.to_entry(model).await?);
        }
        Ok(entries)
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
#[path = "mood_entry_repository.tests.rs"]
mod tests;
