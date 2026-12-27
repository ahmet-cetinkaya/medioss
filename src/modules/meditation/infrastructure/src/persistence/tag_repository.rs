//! `TagRepository` over SeaORM/SQLite.
use std::collections::HashMap;

use async_trait::async_trait;
use meditation_application::ports::{Tag, TagRepository, TagWriteError};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, DatabaseConnection, DbBackend, EntityTrait,
    QueryFilter, QueryOrder, Set, Statement, TransactionTrait,
};

use crate::persistence::entities::meditation_tags as link_table;
use crate::persistence::entities::tags as table;

pub struct SeaOrmTagRepository {
    db: DatabaseConnection,
}

impl SeaOrmTagRepository {
    /// Wraps a shared connection.
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn to_domain(model: table::Model) -> Tag {
    Tag {
        id: model.id,
        name: model.name,
        folded_name: model.folded_name,
    }
}

fn write_error(error: sea_orm::DbErr) -> TagWriteError {
    if error
        .to_string()
        .contains("UNIQUE constraint failed: meditation_tags.folded_name")
    {
        TagWriteError::Duplicate
    } else {
        TagWriteError::Repository(error.to_string())
    }
}

#[async_trait]
impl TagRepository for SeaOrmTagRepository {
    async fn insert(&self, name: String, folded_name: String) -> Result<Tag, TagWriteError> {
        let row = table::ActiveModel {
            name: Set(name),
            folded_name: Set(folded_name),
            ..Default::default()
        };
        row.insert(&self.db)
            .await
            .map(to_domain)
            .map_err(write_error)
    }

    async fn rename(
        &self,
        id: i64,
        name: String,
        folded_name: String,
    ) -> Result<bool, TagWriteError> {
        let row = table::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(write_error)?;
        let Some(model) = row else {
            return Ok(false);
        };
        let mut active: table::ActiveModel = model.into();
        active.name = Set(name);
        active.folded_name = Set(folded_name);
        active.update(&self.db).await.map_err(write_error)?;
        Ok(true)
    }

    async fn find_by_id(&self, id: i64) -> Result<Option<Tag>, String> {
        Ok(table::Entity::find_by_id(id)
            .one(&self.db)
            .await
            .map_err(|e| e.to_string())?
            .map(to_domain))
    }

    async fn list_all(&self) -> Result<Vec<Tag>, String> {
        let mut tags: Vec<Tag> = table::Entity::find()
            .all(&self.db)
            .await
            .map_err(|e| e.to_string())?
            .into_iter()
            .map(to_domain)
            .collect();
        name_order::sort_by_name(&mut tags, |tag| &tag.name, |tag| tag.id);
        Ok(tags)
    }

    async fn list_after(&self, after: Option<(&str, i64)>) -> Result<(Vec<Tag>, usize), String> {
        let tags = self.list_all().await?;
        let start = after.map_or(0, |(name, id)| {
            name_order::first_after_name(&tags, name, &id, |tag| &tag.name, |tag| tag.id)
        });
        Ok((tags, start))
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        link_table::Entity::delete_many()
            .filter(link_table::Column::TagId.eq(id))
            .exec(&tx)
            .await
            .map_err(|e| e.to_string())?;
        let rows = table::Entity::delete_by_id(id)
            .exec(&tx)
            .await
            .map_err(|e| e.to_string())?
            .rows_affected;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(rows > 0)
    }

    async fn set_for_meditation(&self, meditation_id: i64, tag_ids: &[i64]) -> Result<(), String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        // The first statement is a write, so the transaction holds SQLite's
        // write lock from here and a tag delete cannot slip in before the
        // existence check below.
        link_table::Entity::delete_many()
            .filter(link_table::Column::MeditationId.eq(meditation_id))
            .exec(&tx)
            .await
            .map_err(|e| e.to_string())?;
        for tag_id in tag_ids {
            let inserted = tx
                .execute_raw(Statement::from_sql_and_values(
                    DbBackend::Sqlite,
                    "INSERT INTO meditation_meditation_tags (meditation_id, tag_id) \
                     SELECT ?, id FROM meditation_tags WHERE id = ?",
                    [meditation_id.into(), (*tag_id).into()],
                ))
                .await
                .map_err(|e| e.to_string())?
                .rows_affected();
            if inserted == 0 {
                return Err(format!("tag {tag_id} no longer exists"));
            }
        }
        tx.commit().await.map_err(|e| e.to_string())
    }

    async fn links_by_meditation(&self) -> Result<HashMap<i64, Vec<i64>>, String> {
        let rows = link_table::Entity::find()
            .order_by_asc(link_table::Column::MeditationId)
            .order_by_asc(link_table::Column::TagId)
            .all(&self.db)
            .await
            .map_err(|e| e.to_string())?;
        let mut grouped: HashMap<i64, Vec<i64>> = HashMap::new();
        for row in rows {
            grouped
                .entry(row.meditation_id)
                .or_default()
                .push(row.tag_id);
        }
        Ok(grouped)
    }

    async fn delete_links_for_meditation(&self, meditation_id: i64) -> Result<u64, String> {
        link_table::Entity::delete_many()
            .filter(link_table::Column::MeditationId.eq(meditation_id))
            .exec(&self.db)
            .await
            .map(|result| result.rows_affected)
            .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
#[path = "tag_repository.tests.rs"]
mod tests;
