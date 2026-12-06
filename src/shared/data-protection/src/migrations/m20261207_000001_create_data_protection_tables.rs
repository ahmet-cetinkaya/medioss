use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "CREATE TABLE IF NOT EXISTS data_protection_user_keys (
                    user_id INTEGER PRIMARY KEY,
                    sealed BLOB NOT NULL,
                    created_at TEXT NOT NULL
                );
                CREATE TABLE IF NOT EXISTS data_protection_state (
                    key TEXT PRIMARY KEY,
                    value TEXT NOT NULL
                );",
            )
            .await
            .map(|_| ())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                "DROP TABLE IF EXISTS data_protection_user_keys;
                 DROP TABLE IF EXISTS data_protection_state;",
            )
            .await
            .map(|_| ())
    }
}
