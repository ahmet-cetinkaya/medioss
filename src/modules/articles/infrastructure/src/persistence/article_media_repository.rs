use articles_application::ports::{
    ArticleMediaRecord, ClaimObjection, MediaClaim, MediaRepository,
};
use articles_domain::{ArticleMedia, MediaKind};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait};

pub struct SeaOrmMediaRepository {
    db: DatabaseConnection,
}

impl SeaOrmMediaRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn parse_time(value: String) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(&value)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| e.to_string())
}

fn row(row: &sea_orm::QueryResult) -> Result<ArticleMedia, String> {
    let kind = MediaKind::parse(
        &row.try_get::<String>("", "kind")
            .map_err(|e| e.to_string())?,
    )
    .ok_or_else(|| "unknown media kind".to_string())?;
    ArticleMedia::new(
        row.try_get("", "id").map_err(|e| e.to_string())?,
        row.try_get::<Option<i64>>("", "article_id")
            .map_err(|e| e.to_string())?,
        kind,
        &row.try_get::<String>("", "storage_key")
            .map_err(|e| e.to_string())?,
        &row.try_get::<String>("", "content_type")
            .map_err(|e| e.to_string())?,
        row.try_get("", "byte_size").map_err(|e| e.to_string())?,
        parse_time(row.try_get("", "created_at").map_err(|e| e.to_string())?)?,
    )
    .map_err(|e| e.to_string())
}

const SELECT: &str =
    "SELECT id,article_id,kind,storage_key,content_type,byte_size,created_at FROM articles_media";

fn placeholders_for(ids: &[i64]) -> String {
    ids.iter().map(|_| "?").collect::<Vec<_>>().join(",")
}

/// The claim and cleanup pass on any connection, so a caller can run it
/// inside its own transaction (see `SeaOrmArticleRepository::save`).
pub(super) async fn claim_and_cleanup_in<C: ConnectionTrait>(
    conn: &C,
    article_id: i64,
    claim_ids: &[i64],
    keep_ids: &[i64],
) -> Result<Result<MediaClaim, Vec<(i64, ClaimObjection)>>, String> {
    // Objection pass: every claimed id must exist and be unclaimed or
    // already this article's.
    let mut objections = Vec::new();
    if !claim_ids.is_empty() {
        let placeholders = placeholders_for(claim_ids);
        let mut values: Vec<sea_orm::Value> = claim_ids.iter().map(|id| (*id).into()).collect();
        values.push(article_id.into());
        let rows = conn
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!(
                    "SELECT id,article_id FROM articles_media WHERE id IN ({placeholders}) AND article_id IS NOT NULL AND article_id<>?"
                ),
                values,
            ))
            .await
            .map_err(|e| e.to_string())?;
        for r in rows {
            let id: i64 = r.try_get("", "id").map_err(|e| e.to_string())?;
            objections.push((id, ClaimObjection::ClaimedByOtherArticle));
        }
        // Unknown ids: fetch whichever rows exist and diff in Rust —
        // claim lists are small (one article's embeds).
        let existing_values: Vec<sea_orm::Value> =
            claim_ids.iter().map(|id| (*id).into()).collect();
        let rows = conn
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!("SELECT id FROM articles_media WHERE id IN ({placeholders})"),
                existing_values,
            ))
            .await
            .map_err(|e| e.to_string())?;
        let existing: Vec<i64> = rows
            .iter()
            .map(|r| r.try_get::<i64>("", "id"))
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?;
        for id in claim_ids {
            if !existing.contains(id) {
                objections.push((*id, ClaimObjection::UnknownMedia));
            }
        }
    }
    if !objections.is_empty() {
        objections.sort();
        objections.dedup();
        return Ok(Err(objections));
    }

    // Claim pass: unclaimed referenced media becomes this article's.
    let mut claim = MediaClaim::default();
    if !claim_ids.is_empty() {
        let placeholders = placeholders_for(claim_ids);
        let mut values: Vec<sea_orm::Value> = vec![article_id.into()];
        values.extend(claim_ids.iter().map(|id| (*id).into()));
        claim.claimed_ids = conn
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!(
                    "UPDATE articles_media SET article_id=? WHERE id IN ({placeholders}) AND article_id IS NULL RETURNING id"
                ),
                values,
            ))
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .filter_map(|r| r.try_get::<i64>("", "id").ok())
            .collect();
        claim.claimed_ids.sort();
    }

    // Cleanup pass: this article's media outside the keep set is deleted
    // (removed embeds, replaced covers — spec FR-018).
    let mut values: Vec<sea_orm::Value> = vec![article_id.into()];
    values.extend(keep_ids.iter().map(|id| (*id).into()));
    let keep_clause = if keep_ids.is_empty() {
        String::new()
    } else {
        format!(" AND id NOT IN ({})", placeholders_for(keep_ids))
    };
    let removed = conn
        .query_all_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            format!(
                "DELETE FROM articles_media WHERE article_id=?{keep_clause} RETURNING id,storage_key"
            ),
            values,
        ))
        .await
        .map_err(|e| e.to_string())?;
    for removed_row in &removed {
        claim
            .deleted_ids
            .push(removed_row.try_get("", "id").map_err(|e| e.to_string())?);
        claim.deleted_keys.push(
            removed_row
                .try_get("", "storage_key")
                .map_err(|e| e.to_string())?,
        );
    }
    Ok(Ok(claim))
}

#[async_trait]
impl MediaRepository for SeaOrmMediaRepository {
    async fn find(&self, id: i64) -> Result<Option<ArticleMedia>, String> {
        let result = self
            .db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!("{SELECT} WHERE id=?"),
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        result.as_ref().map(row).transpose()
    }

    async fn list_for_article(&self, article_id: i64) -> Result<Vec<ArticleMedia>, String> {
        self.db
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!("{SELECT} WHERE article_id=? ORDER BY id"),
                [article_id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .map(row)
            .collect()
    }

    async fn create(&self, record: ArticleMediaRecord) -> Result<ArticleMedia, String> {
        self.db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "INSERT INTO articles_media(article_id,kind,storage_key,content_type,byte_size,created_at) \
                 VALUES(NULL,?,?,?,?,?) RETURNING id,article_id,kind,storage_key,content_type,byte_size,created_at",
                [
                    record.kind.as_str().into(),
                    record.storage_key.into(),
                    record.content_type.into(),
                    record.byte_size.into(),
                    record.now.to_rfc3339().into(),
                ],
            ))
            .await
            .map_err(|e| e.to_string())?
            .as_ref()
            .map(row)
            .transpose()?
            .ok_or_else(|| "media insert missing".into())
    }

    async fn claim_and_cleanup(
        &self,
        article_id: i64,
        claim_ids: &[i64],
        keep_ids: &[i64],
    ) -> Result<Result<MediaClaim, Vec<(i64, ClaimObjection)>>, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let outcome = claim_and_cleanup_in(&tx, article_id, claim_ids, keep_ids).await?;
        if outcome.is_ok() {
            tx.commit().await.map_err(|e| e.to_string())?;
        }
        Ok(outcome)
    }

    async fn unclaimed_before(&self, before: DateTime<Utc>) -> Result<Vec<ArticleMedia>, String> {
        self.db
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!("{SELECT} WHERE article_id IS NULL AND created_at<? ORDER BY id"),
                [before.to_rfc3339().into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .map(row)
            .collect()
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let result = self
            .db
            .execute_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "DELETE FROM articles_media WHERE id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.rows_affected() > 0)
    }

    async fn delete_unclaimed(&self, id: i64) -> Result<bool, String> {
        let result = self
            .db
            .execute_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "DELETE FROM articles_media WHERE id=? AND article_id IS NULL",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
#[path = "article_media_repository.tests.rs"]
mod tests;
