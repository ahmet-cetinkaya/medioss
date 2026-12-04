use sea_orm_migration::prelude::*;

/// Admin-defined tags and their links to meditations. As everywhere in this
/// module there is no foreign key: the application layer removes links when a
/// meditation or a tag is deleted. `folded_name` is unique so two names that
/// differ only by case or diacritics cannot coexist.
#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS meditation_tags (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    name TEXT NOT NULL,
                    folded_name TEXT NOT NULL UNIQUE
                );
                CREATE TABLE IF NOT EXISTS meditation_meditation_tags (
                    meditation_id INTEGER NOT NULL,
                    tag_id INTEGER NOT NULL,
                    PRIMARY KEY (meditation_id, tag_id)
                );
                CREATE INDEX IF NOT EXISTS meditation_meditation_tags_tag
                    ON meditation_meditation_tags (tag_id);",
            )
            .await?;
        Ok(())
    }

    async fn down(&self, _manager: &SchemaManager) -> Result<(), DbErr> {
        Err(DbErr::Custom(
            "meditation migrations are irreversible; restore from a data-dir backup".to_owned(),
        ))
    }
}
