use super::*;
use crate::migrations::migrate;
use crate::persistence::test_database::TestDatabase;
use crate::persistence::{SeaOrmArticleRepository, SeaOrmCategoryRepository};
use articles_application::ports::{
    ArticleRecord, ArticleRepository, CategoryRepository, MediaRepository,
};

async fn media_row(
    media: &SeaOrmMediaRepository,
    kind: MediaKind,
    age: chrono::Duration,
) -> ArticleMedia {
    media
        .create(ArticleMediaRecord {
            kind,
            storage_key: format!(
                "articles/blob-{}.webp",
                chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
            ),
            content_type: "image/webp".into(),
            byte_size: 10,
            now: chrono::Utc::now() - age,
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn claim_and_cleanup_claims_deletes_and_objects() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let media = SeaOrmMediaRepository::new(db.connection.clone());
    let articles = SeaOrmArticleRepository::new(db.connection.clone());
    let categories = SeaOrmCategoryRepository::new(db.connection.clone());

    let category = categories.create("Uyku").await.unwrap();
    let article = articles
        .create(ArticleRecord {
            title: "T".into(),
            description: "".into(),
            category_id: category.id,
            cover_media_id: None,
            body: String::new(),
            now: chrono::Utc::now(),
        })
        .await
        .unwrap();
    let other = articles
        .create(ArticleRecord {
            title: "Diğer".into(),
            description: "".into(),
            category_id: category.id,
            cover_media_id: None,
            body: String::new(),
            now: chrono::Utc::now(),
        })
        .await
        .unwrap();

    let m1 = media_row(&media, MediaKind::Image, chrono::Duration::hours(1)).await;
    let m2 = media_row(&media, MediaKind::Image, chrono::Duration::hours(1)).await;
    let m3 = media_row(&media, MediaKind::Image, chrono::Duration::hours(1)).await;

    // m3 claimed by the other article, keeping only itself.
    let claim = media
        .claim_and_cleanup(other.id, &[m3.id], &[m3.id])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.claimed_ids, vec![m3.id]);

    // Foreign media (claimed by another article) is objected together with
    // unknown ids in one pass.
    let outcome = media
        .claim_and_cleanup(article.id, &[m3.id, 999], &[m3.id, 999])
        .await
        .unwrap();
    assert!(outcome
        .unwrap_err()
        .contains(&(m3.id, ClaimObjection::ClaimedByOtherArticle)));

    let outcome = media
        .claim_and_cleanup(article.id, &[m1.id, 999], &[m1.id, 999])
        .await
        .unwrap();
    assert!(outcome
        .unwrap_err()
        .contains(&(999, ClaimObjection::UnknownMedia)));

    // Clean claim: m1 and m2 claimed; m3 untouched elsewhere.
    let claim = media
        .claim_and_cleanup(article.id, &[m1.id, m2.id], &[m1.id, m2.id])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.claimed_ids, vec![m1.id, m2.id]);
    assert_eq!(media.list_for_article(article.id).await.unwrap().len(), 2);

    // A later save dropping m2 deletes only m2 (spec FR-018).
    let claim = media
        .claim_and_cleanup(article.id, &[], &[m1.id])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.deleted_ids, vec![m2.id]);
    assert_eq!(claim.deleted_keys, vec![m2.storage_key.clone()]);
    assert!(media.find(m2.id).await.unwrap().is_none());
    assert_eq!(media.list_for_article(other.id).await.unwrap().len(), 1);

    // Dropping the last reference still cleans up: an empty keep set keeps nothing.
    let claim = media
        .claim_and_cleanup(article.id, &[], &[])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(claim.deleted_ids, vec![m1.id]);
    assert!(media.list_for_article(article.id).await.unwrap().is_empty());
}

#[tokio::test]
async fn unclaimed_before_returns_only_old_unclaimed() {
    let db = TestDatabase::open().await;
    migrate(&db.connection).await.unwrap();
    let media = SeaOrmMediaRepository::new(db.connection.clone());

    let old = media_row(&media, MediaKind::Video, chrono::Duration::hours(30)).await;
    let fresh = media_row(&media, MediaKind::Video, chrono::Duration::hours(1)).await;

    let before = chrono::Utc::now() - chrono::Duration::hours(24);
    let found = media.unclaimed_before(before).await.unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, old.id);

    assert!(media.delete(fresh.id).await.unwrap());
    assert!(media.find(fresh.id).await.unwrap().is_none());
}
