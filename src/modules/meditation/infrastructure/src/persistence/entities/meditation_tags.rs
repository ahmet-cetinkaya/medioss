//! SeaORM entity for `meditation_meditation_tags` (composite primary key).
use sea_orm::entity::prelude::*;

#[derive(Clone, Debug, PartialEq, DeriveEntityModel)]
#[sea_orm(table_name = "meditation_meditation_tags")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub meditation_id: i64,
    #[sea_orm(primary_key, auto_increment = false)]
    pub tag_id: i64,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
