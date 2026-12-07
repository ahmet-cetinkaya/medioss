use super::*;
use crate::migrations::migrate;
use crate::persistence::test_database::TestDatabase;
use crate::persistence::SeaOrmCategoryRepository;
use articles_application::ports::{ArticleRepository, CategoryRepository};

fn record(title: &str, category_id: i64) -> ArticleRecord {
    ArticleRecord {
        title: title.into(),
        category_id,
        cover_media_id: None,
        body: String::new(),
        now: chrono::Utc::now(),
    }
}

#[tokio::test]
async fn create_update_delete_and_list() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let c1 = categories.create("Bir").await.unwrap();
    let c2 = categories.create("İki").await.unwrap();

    let older = repo.create(record("Sleep basics", c1.id)).await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    repo.create(record("Breathing primer", c2.id))
        .await
        .unwrap();

    let all = repo.list(None, None).await.unwrap();
    assert_eq!(all.len(), 2);
    assert_eq!(all[0].title, "Breathing primer");

    let in_c1 = repo.list(Some(c1.id), None).await.unwrap();
    assert_eq!(in_c1.len(), 1);
    assert_eq!(in_c1[0].title, "Sleep basics");

    let hits = repo.list(None, Some("SLEEP")).await.unwrap();
    assert_eq!(hits.len(), 1);

    let mut updated_record = record("Güncellenmiş", c2.id);
    updated_record.body = "![](media://1)".into();
    let updated = repo
        .update(older.id, updated_record)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.title, "Güncellenmiş");
    assert_eq!(updated.body, "![](media://1)");

    assert!(repo.delete(older.id).await.unwrap());
    assert!(!repo.delete(older.id).await.unwrap());
    assert_eq!(repo.list(None, None).await.unwrap().len(), 1);
}

#[tokio::test]
async fn search_treats_like_wildcards_literally() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Bir").await.unwrap();
    repo.create(record("Plain title", category.id))
        .await
        .unwrap();
    repo.create(record("100% calm_down", category.id))
        .await
        .unwrap();

    assert_eq!(repo.list(None, Some("_")).await.unwrap().len(), 1);
    assert_eq!(repo.list(None, Some("%")).await.unwrap().len(), 1);
    assert_eq!(repo.list(None, Some("100% calm_")).await.unwrap().len(), 1);
}

#[tokio::test]
async fn an_article_cannot_point_at_a_missing_category() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    assert!(repo.create(record("Orphan", 999)).await.is_err());
}

#[tokio::test]
async fn a_category_with_articles_cannot_be_deleted_by_the_database() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();
    repo.create(record("Kept", category.id)).await.unwrap();
    let removed = db
        .connection
        .execute_raw(Statement::from_sql_and_values(
            sea_orm::DatabaseBackend::Sqlite,
            "DELETE FROM articles_categories WHERE id=?",
            [category.id.into()],
        ))
        .await;
    assert!(removed.is_err());
}

#[tokio::test]
async fn a_rejected_media_claim_writes_no_article() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();

    let outcome = repo
        .save(None, record("Ghost", category.id), &[12345])
        .await
        .unwrap();

    assert!(matches!(outcome, ArticleSave::MediaRejected(_)));
    assert!(repo.list(None, None).await.unwrap().is_empty());
}

#[tokio::test]
async fn saving_over_a_deleted_article_reports_not_found() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();
    let article = repo.create(record("Gone", category.id)).await.unwrap();
    repo.delete(article.id).await.unwrap();

    let outcome = repo
        .save(Some(article.id), record("Gone", category.id), &[7])
        .await
        .unwrap();

    assert_eq!(outcome, ArticleSave::NotFound);
}

#[tokio::test]
async fn list_leaves_bodies_out_and_find_returns_them() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();
    let mut with_body = record("Long read", category.id);
    with_body.body = "x".repeat(10_000);
    let created = repo.create(with_body).await.unwrap();

    let listed = repo.list(None, None).await.unwrap();
    assert_eq!(listed[0].title, "Long read");
    assert!(listed[0].body.is_empty());
    assert_eq!(
        repo.find(created.id).await.unwrap().unwrap().body.len(),
        10_000
    );
}

#[tokio::test]
async fn concurrent_saves_leave_one_complete_version() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();
    let article = repo.create(record("Start", category.id)).await.unwrap();
    let mut first = record("First", category.id);
    first.body = "body one".into();
    let mut second = record("Second", category.id);
    second.body = "body two".into();

    let (a, b) = tokio::join!(
        repo.save(Some(article.id), first, &[]),
        repo.save(Some(article.id), second, &[]),
    );
    a.unwrap();
    b.unwrap();

    // Last save wins as a whole: title and body come from the same save.
    let stored = repo.find(article.id).await.unwrap().unwrap();
    let pair = (stored.title.as_str(), stored.body.as_str());
    assert!(pair == ("First", "body one") || pair == ("Second", "body two"));
}

#[tokio::test]
async fn list_is_ordered_by_title_in_turkish_alphabet_not_by_age() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());
    let repo = SeaOrmArticleRepository::new(db.connection.clone());
    let category = categories.create("Uyku").await.unwrap();
    for title in ["Zeki", "Şifa", "Çay", "Cam", "ılık", "Işık", "İyi", "ağaç"] {
        repo.create(record(title, category.id)).await.unwrap();
    }
    let tie_low = repo.create(record("Cam", category.id)).await.unwrap();
    let tie_high = repo.create(record("Cam", category.id)).await.unwrap();

    let listed = repo.list(None, None).await.unwrap();
    let titles: Vec<&str> = listed
        .iter()
        .map(|article| article.title.as_str())
        .collect();

    assert_eq!(
        titles,
        ["ağaç", "Cam", "Cam", "Cam", "Çay", "ılık", "Işık", "İyi", "Şifa", "Zeki"]
    );
    let tied: Vec<i64> = listed
        .iter()
        .filter(|article| article.title == "Cam")
        .map(|article| article.id)
        .collect();
    assert!(tied[1] == tie_low.id && tied[2] == tie_high.id);
}
