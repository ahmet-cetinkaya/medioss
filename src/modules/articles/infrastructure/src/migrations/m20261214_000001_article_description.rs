use sea_orm_migration::prelude::*;

/// Adds an optional plain-text description to articles.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "ALTER TABLE articles ADD COLUMN description TEXT NOT NULL DEFAULT '';",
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
