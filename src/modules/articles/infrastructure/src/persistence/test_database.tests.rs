use super::*;

#[tokio::test]
async fn opens_a_fresh_sqlite_database() {
    let db = TestDatabase::open().await;
    let version: String = sqlx::query_scalar("SELECT sqlite_version()")
        .fetch_one(&db.pool)
        .await
        .unwrap();
    assert!(version.starts_with('3'));
}
