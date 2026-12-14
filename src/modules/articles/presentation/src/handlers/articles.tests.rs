use super::*;
use chrono::{TimeZone, Utc};

#[test]
fn article_dto_exposes_summary_fields_without_the_body() {
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    let article = Article::new(7, "Title", "Summary", 2, Some(9), "body", at, at).unwrap();
    let json = serde_json::to_value(ArticleDto::from(article)).unwrap();
    assert_eq!(json["id"], 7);
    assert_eq!(json["title"], "Title");
    assert_eq!(json["description"], "Summary");
    assert_eq!(json["category_id"], 2);
    assert_eq!(json["cover_media_id"], 9);
    assert_eq!(json["created_at"], "2026-01-02T03:04:05+00:00");
    assert!(json.get("body").is_none());
}
