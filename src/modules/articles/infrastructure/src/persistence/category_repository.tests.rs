use super::*;
use crate::migrations::migrate;
use crate::persistence::test_database::TestDatabase;
use crate::persistence::SeaOrmArticleRepository;
use articles_application::ports::{ArticleRecord, ArticleRepository, CategoryRepository};

#[tokio::test]
async fn create_and_rename_with_case_insensitive_uniqueness() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let repo = SeaOrmCategoryRepository::new(db.connection.clone());

    let created = repo.create("Uyku").await.unwrap();
    assert_eq!(created.name, "Uyku");
    assert!(repo.name_taken("UYKU").await.unwrap());

    assert_eq!(
        repo.create("uyku").await.unwrap_err(),
        "duplicate category name"
    );
    // Renaming your own row to a case variant of itself stays allowed.
    let same = repo.rename(created.id, "UYKU").await.unwrap().unwrap();
    assert_eq!(same.name, "UYKU");

    let renamed = repo
        .rename(created.id, "Uyku Rehberi")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(renamed.name, "Uyku Rehberi");
    assert_eq!(repo.list().await.unwrap().len(), 1);
}

#[tokio::test]
async fn rename_missing_category_returns_none() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let repo = SeaOrmCategoryRepository::new(db.connection.clone());
    assert!(repo.rename(99, "Yeni").await.unwrap().is_none());
}

#[tokio::test]
async fn delete_guards_against_articles() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let articles = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();

    assert_eq!(
        categories.delete(category.id).await.unwrap(),
        CategoryDelete::Deleted
    );

    let again = categories.create("Uyku").await.unwrap();
    let record = ArticleRecord {
        title: "T".into(),
        description: "".into(),
        category_id: again.id,
        cover_media_id: None,
        body: String::new(),
        now: chrono::Utc::now(),
    };
    articles.create(record).await.unwrap();
    assert_eq!(
        categories.delete(again.id).await.unwrap(),
        CategoryDelete::InUse
    );
    assert_eq!(
        categories.delete(42).await.unwrap(),
        CategoryDelete::NotFound
    );
}

#[tokio::test]
async fn list_is_ordered_by_name_in_turkish_alphabet() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let repo = SeaOrmCategoryRepository::new(db.connection.clone());
    for name in [
        "Zeki", "Şifa", "Sakin", "Çay", "Cam", "ılık", "Işık", "İyi", "ağaç",
    ] {
        repo.create(name).await.unwrap();
    }

    let names: Vec<String> = repo
        .list()
        .await
        .unwrap()
        .into_iter()
        .map(|category| category.name)
        .collect();

    assert_eq!(
        names,
        ["ağaç", "Cam", "Çay", "ılık", "Işık", "İyi", "Sakin", "Şifa", "Zeki"]
    );
}
