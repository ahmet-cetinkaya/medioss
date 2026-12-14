use sea_orm_migration::prelude::*;

use super::Migration;

pub async fn migrate(db: &sea_orm::DatabaseConnection) -> Result<(), DbErr> {
    Migrator::up(db, None).await
}

pub struct Migrator;

impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(Migration),
            Box::new(super::m20261208_000001_article_favorites::Migration),
            Box::new(super::m20261214_000001_article_description::Migration),
        ]
    }

    fn migration_table_name() -> DynIden {
        Alias::new("articles_migrations").into_iden()
    }
}
