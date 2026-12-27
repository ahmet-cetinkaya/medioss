//! `NoteRepository` over SeaORM/SQLite, author-scoped.
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use data_protection::{Protector, Purpose};
use kernel::UserId;
use meditation_application::ports::{Note, NoteRepository};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, Condition, DatabaseConnection, EntityTrait, QueryFilter,
    QueryOrder, QuerySelect, Set, TransactionTrait,
};

use crate::persistence::entities::notes as table;

pub struct SeaOrmNoteRepository {
    db: DatabaseConnection,
    protector: Protector,
}

impl SeaOrmNoteRepository {
    /// Wraps a shared connection and the handle that seals note text.
    pub fn new(db: DatabaseConnection, protector: Protector) -> Self {
        Self { db, protector }
    }

    /// Opens the stored text; text that does not open reads as the unreadable
    /// marker, so one bad row never fails a whole list.
    async fn to_note(&self, mut model: table::Model) -> Result<Note, String> {
        model.text = self
            .protector
            .open_text(
                Purpose::PracticeNote,
                model.user_id as u64,
                model.id as u64,
                &model.text,
            )
            .await;
        to_domain(model)
    }

    async fn to_notes(&self, models: Vec<table::Model>) -> Result<Vec<Note>, String> {
        let mut notes = Vec::with_capacity(models.len());
        for model in models {
            notes.push(self.to_note(model).await?);
        }
        Ok(notes)
    }
}

fn to_domain(model: table::Model) -> Result<Note, String> {
    let created_at = DateTime::parse_from_rfc3339(&model.created_at)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| format!("corrupt created_at {error}"))?;
    let updated_at = DateTime::parse_from_rfc3339(&model.updated_at)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| format!("corrupt updated_at {error}"))?;
    Ok(Note {
        id: model.id,
        user_id: UserId::new(model.user_id),
        meditation_id: model.meditation_id,
        text: model.text,
        created_at,
        updated_at,
    })
}

#[async_trait]
impl NoteRepository for SeaOrmNoteRepository {
    async fn insert(
        &self,
        user_id: UserId,
        meditation_id: i64,
        text: String,
        created_at: DateTime<Utc>,
    ) -> Result<Note, String> {
        let stamp = created_at.to_rfc3339();
        // The key is fetched before the transaction starts, so sealing inside
        // it needs no key table write.
        let sealer = self
            .protector
            .sealer_for(user_id.value() as u64)
            .await
            .map_err(|e| e.to_string())?;
        let transaction = self.db.begin().await.map_err(|e| e.to_string())?;
        // The row is created with empty text: the id decides the seal, and the
        // plain text is never bound to a statement.
        let created = table::ActiveModel {
            user_id: Set(user_id.value()),
            meditation_id: Set(meditation_id),
            text: Set(String::new()),
            created_at: Set(stamp.clone()),
            updated_at: Set(stamp),
            ..Default::default()
        }
        .insert(&transaction)
        .await
        .map_err(|e| e.to_string())?;
        let sealed = sealer
            .seal_text(Purpose::PracticeNote, created.id as u64, &text)
            .map_err(|e| e.to_string())?;
        let mut row: table::ActiveModel = created.into();
        row.text = Set(sealed);
        let stored = row.update(&transaction).await.map_err(|e| e.to_string())?;
        transaction.commit().await.map_err(|e| e.to_string())?;
        self.to_note(stored).await
    }

    async fn list_for(
        &self,
        user_id: UserId,
        meditation_id: i64,
        older_than: Option<(DateTime<Utc>, i64)>,
        count: usize,
    ) -> Result<Vec<Note>, String> {
        let mut notes = table::Entity::find()
            .filter(table::Column::UserId.eq(user_id.value()))
            .filter(table::Column::MeditationId.eq(meditation_id));
        if let Some((created_at, id)) = older_than {
            // Stored as UTC RFC 3339, so text order is time order.
            let stamp = created_at.to_rfc3339();
            notes = notes.filter(
                Condition::any()
                    .add(table::Column::CreatedAt.lt(stamp.clone()))
                    .add(
                        Condition::all()
                            .add(table::Column::CreatedAt.eq(stamp))
                            .add(table::Column::Id.lt(id)),
                    ),
            );
        }
        let models = notes
            // Imported notes keep their own, older time, so id order is not
            // time order.
            .order_by_desc(table::Column::CreatedAt)
            .order_by_desc(table::Column::Id)
            .limit(count as u64)
            .all(&self.db)
            .await
            .map_err(|e| e.to_string())?;
        self.to_notes(models).await
    }

    async fn list_for_user(&self, user_id: UserId) -> Result<Vec<Note>, String> {
        let models = table::Entity::find()
            .filter(table::Column::UserId.eq(user_id.value()))
            .order_by_desc(table::Column::CreatedAt)
            .order_by_desc(table::Column::Id)
            .all(&self.db)
            .await
            .map_err(|error| error.to_string())?;
        self.to_notes(models).await
    }

    async fn update(
        &self,
        note_id: i64,
        meditation_id: i64,
        user_id: UserId,
        text: String,
        updated_at: DateTime<Utc>,
    ) -> Result<bool, String> {
        // Author and meditation scoping both live in the WHERE clause:
        // another author's note, or the right note on the wrong meditation,
        // is indistinguishable from a nonexistent one.
        let Some(model) = table::Entity::find_by_id(note_id)
            .filter(table::Column::UserId.eq(user_id.value()))
            .filter(table::Column::MeditationId.eq(meditation_id))
            .one(&self.db)
            .await
            .map_err(|e| e.to_string())?
        else {
            return Ok(false);
        };
        let sealed = self
            .protector
            .sealer_for(user_id.value() as u64)
            .await
            .map_err(|e| e.to_string())?
            .seal_text(Purpose::PracticeNote, model.id as u64, &text)
            .map_err(|e| e.to_string())?;
        let mut row: table::ActiveModel = model.into();
        row.text = Set(sealed);
        row.updated_at = Set(updated_at.to_rfc3339());
        row.update(&self.db).await.map_err(|e| e.to_string())?;
        Ok(true)
    }

    async fn delete(
        &self,
        note_id: i64,
        meditation_id: i64,
        user_id: UserId,
    ) -> Result<bool, String> {
        let rows = table::Entity::delete_many()
            .filter(table::Column::Id.eq(note_id))
            .filter(table::Column::UserId.eq(user_id.value()))
            .filter(table::Column::MeditationId.eq(meditation_id))
            .exec(&self.db)
            .await
            .map_err(|e| e.to_string())?
            .rows_affected;
        Ok(rows > 0)
    }

    async fn delete_for_meditation(&self, meditation_id: i64) -> Result<u64, String> {
        let rows = table::Entity::delete_many()
            .filter(table::Column::MeditationId.eq(meditation_id))
            .exec(&self.db)
            .await
            .map_err(|e| e.to_string())?
            .rows_affected;
        Ok(rows)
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
#[path = "note_repository.tests.rs"]
mod tests;
