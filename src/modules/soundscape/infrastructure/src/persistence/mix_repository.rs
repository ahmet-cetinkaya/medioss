use async_trait::async_trait;
use chrono::{DateTime, Utc};
use data_protection::{Protector, Purpose};
use kernel::UserId;
use sea_orm::{ConnectionTrait, DatabaseBackend, DatabaseConnection, Statement, TransactionTrait};
use soundscape_application::ports::{MixRepository, NewMix};
use soundscape_domain::{Mix, MixItem};

pub struct SeaOrmMixRepository {
    db: DatabaseConnection,
    protector: Protector,
}
impl SeaOrmMixRepository {
    pub fn new(db: DatabaseConnection, protector: Protector) -> Self {
        Self { db, protector }
    }
}
/// Reads one mix; a name that does not open reads as the unreadable marker, so
/// one bad row never fails a whole list.
async fn fetch(
    db: &impl ConnectionTrait,
    protector: &Protector,
    id: i64,
    user_id: UserId,
) -> Result<Option<Mix>, String> {
    let Some(row)=db.query_one_raw(Statement::from_sql_and_values(DatabaseBackend::Sqlite,"SELECT id,user_id,name,created_at,updated_at FROM soundscape_mixes WHERE id=? AND user_id=?",[id.into(),user_id.value().into()])).await.map_err(|e|e.to_string())? else {return Ok(None)};
    let created = row
        .try_get::<String>("", "created_at")
        .map_err(|e| e.to_string())?
        .parse::<DateTime<Utc>>()
        .map_err(|e| e.to_string())?;
    let updated = row
        .try_get::<String>("", "updated_at")
        .map_err(|e| e.to_string())?
        .parse::<DateTime<Utc>>()
        .map_err(|e| e.to_string())?;
    let items=db.query_all_raw(Statement::from_sql_and_values(DatabaseBackend::Sqlite,"SELECT sound_id,volume,position FROM soundscape_mix_items WHERE mix_id=? ORDER BY position",[id.into()])).await.map_err(|e|e.to_string())?.into_iter().map(|x|Ok(MixItem{sound_id:x.try_get("","sound_id").map_err(|e|e.to_string())?,volume:x.try_get("","volume").map_err(|e|e.to_string())?,position:x.try_get("","position").map_err(|e|e.to_string())?})).collect::<Result<Vec<_>,String>>()?;
    let stored_name = row
        .try_get::<String>("", "name")
        .map_err(|e| e.to_string())?;
    let name = protector
        .open_text(
            Purpose::MixName,
            user_id.value() as u64,
            id as u64,
            &stored_name,
        )
        .await;
    Mix::new(
        row.try_get("", "id").map_err(|e| e.to_string())?,
        user_id.value(),
        &name,
        items,
        created,
        updated,
    )
    .map(Some)
    .map_err(|e| e.to_string())
}
#[async_trait]
impl MixRepository for SeaOrmMixRepository {
    async fn list_for(&self, user_id: UserId) -> Result<Vec<Mix>, String> {
        let rows = self
            .db
            .query_all_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "SELECT id FROM soundscape_mixes WHERE user_id=?",
                [user_id.value().into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        let mut result = Vec::new();
        for row in rows {
            if let Some(mix) = fetch(
                &self.db,
                &self.protector,
                row.try_get("", "id").map_err(|e| e.to_string())?,
                user_id,
            )
            .await?
            {
                result.push(mix)
            }
        }
        // The names are sealed in the database, so they can only be ordered
        // here, once opened. A name that does not open has no letters to
        // order by, so those mixes come last, oldest first.
        result.sort_by(|left, right| {
            let unreadable = |mix: &Mix| mix.name == data_protection::Unreadable::NAME;
            unreadable(left)
                .cmp(&unreadable(right))
                .then_with(|| name_order::compare_names(&left.name, &right.name))
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(result)
    }
    async fn find_for(&self, id: i64, user_id: UserId) -> Result<Option<Mix>, String> {
        fetch(&self.db, &self.protector, id, user_id).await
    }
    async fn create(&self, mix: NewMix) -> Result<Mix, String> {
        // The key is fetched before the transaction starts, so sealing inside
        // it needs no key table write.
        let sealer = self
            .protector
            .sealer_for(mix.user_id.value() as u64)
            .await
            .map_err(|e| e.to_string())?;
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        // The row is created with an empty name: the id decides the seal, and
        // the plain name is never bound to a statement.
        tx.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "INSERT INTO soundscape_mixes(user_id,name,created_at,updated_at) VALUES(?,?,?,?)",
            [
                mix.user_id.value().into(),
                String::new().into(),
                mix.now.to_rfc3339().into(),
                mix.now.to_rfc3339().into(),
            ],
        ))
        .await
        .map_err(|e| e.to_string())?;
        let row = tx
            .query_one_raw(Statement::from_string(
                DatabaseBackend::Sqlite,
                "SELECT last_insert_rowid() AS id".to_owned(),
            ))
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "mix insert missing".to_owned())?;
        let id: i64 = row.try_get("", "id").map_err(|e| e.to_string())?;
        let sealed_name = sealer
            .seal_text(Purpose::MixName, id as u64, &mix.name)
            .map_err(|e| e.to_string())?;
        tx.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "UPDATE soundscape_mixes SET name=? WHERE id=?",
            [sealed_name.into(), id.into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
        for item in &mix.items {
            tx.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT INTO soundscape_mix_items(mix_id,sound_id,volume,position) VALUES(?,?,?,?)",
                [
                    id.into(),
                    item.sound_id.into(),
                    item.volume.into(),
                    item.position.into(),
                ],
            ))
            .await
            .map_err(|e| e.to_string())?;
        }
        let result = fetch(&tx, &self.protector, id, mix.user_id)
            .await?
            .ok_or_else(|| "mix insert missing".to_owned())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(result)
    }
    async fn replace(&self, id: i64, mix: NewMix) -> Result<Option<Mix>, String> {
        let sealed_name = self
            .protector
            .sealer_for(mix.user_id.value() as u64)
            .await
            .map_err(|e| e.to_string())?
            .seal_text(Purpose::MixName, id as u64, &mix.name)
            .map_err(|e| e.to_string())?;
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let found = fetch(&tx, &self.protector, id, mix.user_id).await?;
        if found.is_none() {
            tx.rollback().await.map_err(|e| e.to_string())?;
            return Ok(None);
        };
        tx.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "UPDATE soundscape_mixes SET name=?,updated_at=? WHERE id=?",
            [sealed_name.into(), mix.now.to_rfc3339().into(), id.into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
        tx.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM soundscape_mix_items WHERE mix_id=?",
            [id.into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
        for item in &mix.items {
            tx.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "INSERT INTO soundscape_mix_items(mix_id,sound_id,volume,position) VALUES(?,?,?,?)",
                [
                    id.into(),
                    item.sound_id.into(),
                    item.volume.into(),
                    item.position.into(),
                ],
            ))
            .await
            .map_err(|e| e.to_string())?;
        }
        let result = fetch(&tx, &self.protector, id, mix.user_id).await?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(result)
    }
    async fn delete_for(&self, id: i64, user_id: UserId) -> Result<bool, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let r = tx
            .execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "DELETE FROM soundscape_mixes WHERE id=? AND user_id=?",
                [id.into(), user_id.value().into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        if r.rows_affected() > 0 {
            tx.execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "DELETE FROM soundscape_mix_items WHERE mix_id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        }
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(r.rows_affected() > 0)
    }

    async fn delete_all_for_user(&self, user_id: UserId) -> Result<u64, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        tx.execute_raw(Statement::from_sql_and_values(
            DatabaseBackend::Sqlite,
            "DELETE FROM soundscape_mix_items WHERE mix_id IN (SELECT id FROM soundscape_mixes WHERE user_id=?)",
            [user_id.value().into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
        let r = tx
            .execute_raw(Statement::from_sql_and_values(
                DatabaseBackend::Sqlite,
                "DELETE FROM soundscape_mixes WHERE user_id=?",
                [user_id.value().into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(r.rows_affected())
    }
}

#[cfg(test)]
#[path = "mix_repository.tests.rs"]
mod tests;
