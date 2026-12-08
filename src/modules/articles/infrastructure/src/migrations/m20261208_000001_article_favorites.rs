use sea_orm_migration::prelude::*;

/// Per-user article favorites. Like meditation and program favorites, there is
/// no foreign key: `user_id` belongs to identity, and deleting an article or a
/// user purges these rows through the application layer.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS articles_favorites (
                    user_id INTEGER NOT NULL,
                    article_id INTEGER NOT NULL,
                    created_at TEXT NOT NULL,
                    PRIMARY KEY (user_id, article_id)
                );",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "article migrations are irreversible; restore from a data-dir backup".to_owned(),
        ))
    }
}
