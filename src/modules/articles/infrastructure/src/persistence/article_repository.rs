use super::article_media_repository::claim_and_cleanup_in;
use articles_application::ports::{ArticleRecord, ArticleRepository, ArticleSave};
use articles_domain::Article;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait};

pub struct SeaOrmArticleRepository {
    db: DatabaseConnection,
}

impl SeaOrmArticleRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn parse_time(value: String) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(&value)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| e.to_string())
}

fn row(row: &sea_orm::QueryResult) -> Result<Article, String> {
    Article::new(
        row.try_get("", "id").map_err(|e| e.to_string())?,
        &row.try_get::<String>("", "title")
            .map_err(|e| e.to_string())?,
        &row.try_get::<String>("", "description")
            .map_err(|e| e.to_string())?,
        row.try_get("", "category_id").map_err(|e| e.to_string())?,
        row.try_get::<Option<i64>>("", "cover_media_id")
            .map_err(|e| e.to_string())?,
        &row.try_get::<String>("", "body")
            .map_err(|e| e.to_string())?,
        parse_time(row.try_get("", "created_at").map_err(|e| e.to_string())?)?,
        parse_time(row.try_get("", "updated_at").map_err(|e| e.to_string())?)?,
    )
    .map_err(|e| e.to_string())
}

const SELECT: &str =
    "SELECT id,title,description,category_id,cover_media_id,body,created_at,updated_at FROM articles";
/// The list view shows a short excerpt, so only the start of each body (up to
/// 500k characters) is read: enough for the excerpt, not the whole article.
fn select_summary() -> String {
    format!(
        "SELECT id,title,description,category_id,cover_media_id,substr(body,1,{}) AS body,created_at,updated_at FROM articles",
        articles_domain::EXCERPT_SOURCE_LENGTH
    )
}

async fn find_article<C: ConnectionTrait>(conn: &C, id: i64) -> Result<Option<Article>, String> {
    let result = conn
        .query_one_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            format!("{SELECT} WHERE id=?"),
            [id.into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
    result.as_ref().map(row).transpose()
}

async fn insert_article<C: ConnectionTrait>(
    conn: &C,
    record: &ArticleRecord,
) -> Result<i64, String> {
    let created = conn
        .query_one_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            "INSERT INTO articles(title,description,category_id,cover_media_id,body,created_at,updated_at) \
             VALUES(?,?,?,?,?,?,?) RETURNING id",
            [
                record.title.clone().into(),
                record.description.clone().into(),
                record.category_id.into(),
                record.cover_media_id.into(),
                record.body.clone().into(),
                record.now.to_rfc3339().into(),
                record.now.to_rfc3339().into(),
            ],
        ))
        .await
        .map_err(|e| e.to_string())?
        .ok_or_else(|| "article insert missing".to_string())?;
    created.try_get("", "id").map_err(|e| e.to_string())
}

/// False when no article has this id.
async fn update_article<C: ConnectionTrait>(
    conn: &C,
    id: i64,
    record: &ArticleRecord,
) -> Result<bool, String> {
    let result = conn
        .execute_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            "UPDATE articles SET title=?,description=?,category_id=?,cover_media_id=?,body=?,updated_at=? WHERE id=?",
            [
                record.title.clone().into(),
                record.description.clone().into(),
                record.category_id.into(),
                record.cover_media_id.into(),
                record.body.clone().into(),
                record.now.to_rfc3339().into(),
                id.into(),
            ],
        ))
        .await
        .map_err(|e| e.to_string())?;
    Ok(result.rows_affected() > 0)
}

#[async_trait]
impl ArticleRepository for SeaOrmArticleRepository {
    async fn find(&self, id: i64) -> Result<Option<Article>, String> {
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

    async fn create(&self, record: ArticleRecord) -> Result<Article, String> {
        // RETURNING binds the returned row to this INSERT.
        self.db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "INSERT INTO articles(title,description,category_id,cover_media_id,body,created_at,updated_at) \
                 VALUES(?,?,?,?,?,?,?) RETURNING id,title,description,category_id,cover_media_id,body,created_at,updated_at",
                [
                    record.title.into(),
                    record.description.into(),
                    record.category_id.into(),
                    record.cover_media_id.into(),
                    record.body.into(),
                    record.now.to_rfc3339().into(),
                    record.now.to_rfc3339().into(),
                ],
            ))
            .await
            .map_err(|e| e.to_string())?
            .as_ref()
            .map(row)
            .transpose()?
            .ok_or_else(|| "article insert missing".into())
    }

    async fn update(&self, id: i64, record: ArticleRecord) -> Result<Option<Article>, String> {
        let result = self
            .db
            .execute_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "UPDATE articles SET title=?,description=?,category_id=?,cover_media_id=?,body=?,updated_at=? WHERE id=?",
                [
                    record.title.into(),
                    record.description.into(),
                    record.category_id.into(),
                    record.cover_media_id.into(),
                    record.body.into(),
                    record.now.to_rfc3339().into(),
                    id.into(),
                ],
            ))
            .await
            .map_err(|e| e.to_string())?;
        if result.rows_affected() == 0 {
            return Ok(None);
        }
        self.find(id).await
    }

    async fn save(
        &self,
        id: Option<i64>,
        record: ArticleRecord,
        referenced_media: &[i64],
    ) -> Result<ArticleSave, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        // The write comes first so an article deleted mid-save is reported as
        // missing rather than failing its media claim on the foreign key.
        let article_id = match id {
            Some(id) if !update_article(&tx, id, &record).await? => {
                return Ok(ArticleSave::NotFound)
            }
            Some(id) => id,
            None => insert_article(&tx, &record).await?,
        };
        let claim = match claim_and_cleanup_in(&tx, article_id, referenced_media, referenced_media)
            .await?
        {
            Ok(claim) => claim,
            Err(objections) => return Ok(ArticleSave::MediaRejected(objections)),
        };
        let article = find_article(&tx, article_id)
            .await?
            .ok_or_else(|| "saved article missing".to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(ArticleSave::Saved {
            article,
            removed_keys: claim.deleted_keys,
        })
    }

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let result = self
            .db
            .execute_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "DELETE FROM articles WHERE id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        Ok(result.rows_affected() > 0)
    }

    async fn list(
        &self,
        category_id: Option<i64>,
        search: Option<&str>,
    ) -> Result<Vec<Article>, String> {
        // Newest first (spec FR-010); LIKE folds ASCII case only, which the
        // spec's search story accepts.
        let select = select_summary();
        let (sql, values) = match (category_id, search) {
            (Some(category), Some(fragment)) => (
                format!("{select} WHERE category_id=? AND title LIKE ? ESCAPE '\\' ORDER BY created_at DESC,id DESC"),
                vec![category.into(), like_pattern(fragment).into()],
            ),
            (Some(category), None) => (
                format!("{select} WHERE category_id=? ORDER BY created_at DESC,id DESC"),
                vec![category.into()],
            ),
            (None, Some(fragment)) => (
                format!("{select} WHERE title LIKE ? ESCAPE '\\' ORDER BY created_at DESC,id DESC"),
                vec![like_pattern(fragment).into()],
            ),
            (None, None) => (
                format!("{select} ORDER BY created_at DESC,id DESC"),
                vec![],
            ),
        };
        self.db
            .query_all_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                &sql,
                values,
            ))
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .map(row)
            .collect()
    }

    async fn count(&self) -> Result<u64, String> {
        let counted = self
            .db
            .query_one_raw(Statement::from_string(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS total FROM articles",
            ))
            .await
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "article count missing".to_string())?;
        let total: i64 = counted.try_get("", "total").map_err(|e| e.to_string())?;
        u64::try_from(total).map_err(|e| e.to_string())
    }

    async fn nth_by_id(&self, index: u64) -> Result<Option<Article>, String> {
        let offset = i64::try_from(index).map_err(|e| e.to_string())?;
        self.db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                format!("{} ORDER BY id LIMIT 1 OFFSET ?", select_summary()),
                [offset.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .as_ref()
            .map(row)
            .transpose()
    }
}

/// Contains-match pattern with the user's `%`, `_` and `\` taken literally.
fn like_pattern(fragment: &str) -> String {
    let escaped = fragment
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    format!("%{escaped}%")
}

#[cfg(test)]
#[path = "article_repository.tests.rs"]
mod tests;
