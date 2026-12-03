use articles_application::ports::{ArticleRecord, ArticleRepository};
use articles_domain::Article;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement};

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
    "SELECT id,title,category_id,cover_media_id,body,created_at,updated_at FROM articles";

#[async_trait]
impl ArticleRepository for SeaOrmArticleRepository {
    async fn find(&self, id: i64) -> Result<Option<Article>, String> {
        let result = self
            .db
            .query_one(Statement::from_sql_and_values(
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
            .query_one(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "INSERT INTO articles(title,category_id,cover_media_id,body,created_at,updated_at) \
                 VALUES(?,?,?,?,?,?) RETURNING id,title,category_id,cover_media_id,body,created_at,updated_at",
                [
                    record.title.into(),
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
            .execute(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "UPDATE articles SET title=?,category_id=?,cover_media_id=?,body=?,updated_at=? WHERE id=?",
                [
                    record.title.into(),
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

    async fn delete(&self, id: i64) -> Result<bool, String> {
        let result = self
            .db
            .execute(Statement::from_sql_and_values(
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
        let (sql, values) = match (category_id, search) {
            (Some(category), Some(fragment)) => (
                format!("{SELECT} WHERE category_id=? AND title LIKE ? ESCAPE '\\' ORDER BY created_at DESC,id DESC"),
                vec![category.into(), like_pattern(fragment).into()],
            ),
            (Some(category), None) => (
                format!("{SELECT} WHERE category_id=? ORDER BY created_at DESC,id DESC"),
                vec![category.into()],
            ),
            (None, Some(fragment)) => (
                format!("{SELECT} WHERE title LIKE ? ESCAPE '\\' ORDER BY created_at DESC,id DESC"),
                vec![like_pattern(fragment).into()],
            ),
            (None, None) => (
                format!("{SELECT} ORDER BY created_at DESC,id DESC"),
                vec![],
            ),
        };
        self.db
            .query_all(Statement::from_sql_and_values(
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
