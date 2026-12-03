use sea_orm_migration::prelude::*;

/// Creates the whole articles schema: flat categories, articles with a raw
/// markdown body, and uploads claimed by at most one article. One migration
/// because the module has not shipped yet. Names are unique
/// case-insensitively (`COLLATE NOCASE`); duplicate detection is a
/// transactional pre-check in the repositories, and the UNIQUE index below
/// is the race window's backstop, not the primary mechanism.
#[derive(DeriveMigrationName)]
pub struct Migration;
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        for sql in [
            "CREATE TABLE IF NOT EXISTS articles_categories (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL COLLATE NOCASE UNIQUE, created_at TEXT NOT NULL);",
            "CREATE TABLE IF NOT EXISTS articles (id INTEGER PRIMARY KEY AUTOINCREMENT, title TEXT NOT NULL, category_id INTEGER NOT NULL REFERENCES articles_categories(id) ON DELETE RESTRICT, cover_media_id INTEGER, body TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);",
            "CREATE TABLE IF NOT EXISTS articles_media (id INTEGER PRIMARY KEY AUTOINCREMENT, article_id INTEGER REFERENCES articles(id) ON DELETE CASCADE, kind TEXT NOT NULL CHECK(kind IN ('image','audio','video')), storage_key TEXT NOT NULL UNIQUE, content_type TEXT NOT NULL, byte_size INTEGER NOT NULL CHECK(byte_size > 0), created_at TEXT NOT NULL);",
            "CREATE INDEX IF NOT EXISTS articles_category_idx ON articles(category_id, created_at DESC, id DESC);",
            "CREATE INDEX IF NOT EXISTS articles_media_article_idx ON articles_media(article_id);",
        ] { manager.get_connection().execute_unprepared(sql).await?; }
        Ok(())
    }
    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Ok(())
    }
}
