use articles_application::ports::{CategoryDelete, CategoryRepository};
use articles_domain::ArticleCategory;
use async_trait::async_trait;
use chrono::Utc;
use sea_orm::{ConnectionTrait, DatabaseConnection, Statement, TransactionTrait};

/// Reports a case-insensitive duplicate name from a transactional
/// create/rename; the application layer maps this to `DuplicateCategory`.
pub const DUPLICATE_NAME: &str = "duplicate category name";

pub struct SeaOrmCategoryRepository {
    db: DatabaseConnection,
}

impl SeaOrmCategoryRepository {
    pub fn new(db: DatabaseConnection) -> Self {
        Self { db }
    }
}

fn row(row: &sea_orm::QueryResult) -> Result<ArticleCategory, String> {
    ArticleCategory::new(
        row.try_get("", "id").map_err(|e| e.to_string())?,
        &row.try_get::<String>("", "name")
            .map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())
}

#[async_trait]
impl CategoryRepository for SeaOrmCategoryRepository {
    async fn name_taken(&self, name: &str) -> Result<bool, String> {
        let taken: i64 = self
            .db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS n FROM articles_categories WHERE name=? COLLATE NOCASE",
                [name.trim().into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<i64>("", "n").ok())
            .unwrap_or(0);
        Ok(taken > 0)
    }

    async fn list(&self) -> Result<Vec<ArticleCategory>, String> {
        let mut categories = self
            .db
            .query_all_raw(Statement::from_string(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT id,name FROM articles_categories".to_owned(),
            ))
            .await
            .map_err(|e| e.to_string())?
            .iter()
            .map(row)
            .collect::<Result<Vec<ArticleCategory>, String>>()?;
        name_order::sort_by_name(
            &mut categories,
            |category| &category.name,
            |category| category.id,
        );
        Ok(categories)
    }

    async fn find(&self, id: i64) -> Result<Option<ArticleCategory>, String> {
        let result = self
            .db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT id,name FROM articles_categories WHERE id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        result.as_ref().map(row).transpose()
    }

    async fn create(&self, name: &str) -> Result<ArticleCategory, String> {
        // The duplicate pre-check and the INSERT share one transaction, so a
        // concurrent create cannot slip between them; the UNIQUE index
        // remains as the backstop. RETURNING binds the row to this INSERT.
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let taken: i64 = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS n FROM articles_categories WHERE name=? COLLATE NOCASE",
                [name.trim().into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<i64>("", "n").ok())
            .unwrap_or(0);
        if taken > 0 {
            return Err(DUPLICATE_NAME.to_string());
        }
        let created = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "INSERT INTO articles_categories(name,created_at) VALUES(?,?) RETURNING id,name",
                [name.trim().into(), Utc::now().to_rfc3339().into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .as_ref()
            .map(row)
            .transpose()?
            .ok_or_else(|| "category insert missing".to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(created)
    }

    async fn rename(&self, id: i64, name: &str) -> Result<Option<ArticleCategory>, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let taken: i64 = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS n FROM articles_categories WHERE name=? COLLATE NOCASE AND id<>?",
                [name.trim().into(), id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<i64>("", "n").ok())
            .unwrap_or(0);
        if taken > 0 {
            return Err(DUPLICATE_NAME.to_string());
        }
        let result = tx
            .execute_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "UPDATE articles_categories SET name=? WHERE id=?",
                [name.trim().into(), id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        if result.rows_affected() == 0 {
            return Ok(None);
        }
        let renamed = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT id,name FROM articles_categories WHERE id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .as_ref()
            .map(row)
            .transpose()?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(renamed)
    }

    async fn article_count(&self, id: i64) -> Result<i64, String> {
        let count: i64 = self
            .db
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS n FROM articles WHERE category_id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<i64>("", "n").ok())
            .unwrap_or(0);
        Ok(count)
    }

    async fn delete(&self, id: i64) -> Result<CategoryDelete, String> {
        let tx = self.db.begin().await.map_err(|e| e.to_string())?;
        let exists = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT id FROM articles_categories WHERE id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?;
        if exists.is_none() {
            return Ok(CategoryDelete::NotFound);
        }
        let articles: i64 = tx
            .query_one_raw(Statement::from_sql_and_values(
                sea_orm::DatabaseBackend::Sqlite,
                "SELECT COUNT(*) AS n FROM articles WHERE category_id=?",
                [id.into()],
            ))
            .await
            .map_err(|e| e.to_string())?
            .and_then(|r| r.try_get::<i64>("", "n").ok())
            .unwrap_or(0);
        if articles > 0 {
            return Ok(CategoryDelete::InUse);
        }
        tx.execute_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            "DELETE FROM articles_categories WHERE id=?",
            [id.into()],
        ))
        .await
        .map_err(|e| e.to_string())?;
        tx.commit().await.map_err(|e| e.to_string())?;
        Ok(CategoryDelete::Deleted)
    }
}

#[cfg(test)]
#[path = "category_repository.tests.rs"]
mod tests;
