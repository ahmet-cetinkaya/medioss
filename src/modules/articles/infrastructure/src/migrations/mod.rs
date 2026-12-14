mod m20261116_000001_articles_create_schema;
mod m20261208_000001_article_favorites;
mod m20261214_000001_article_description;
mod migrator;

pub use m20261116_000001_articles_create_schema::Migration;
pub use migrator::migrate;
