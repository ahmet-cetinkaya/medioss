use super::*;
use chrono::Utc;

fn sample() -> ArticleMedia {
    ArticleMedia::new(
        11,
        None,
        MediaKind::Audio,
        "articles/clip-1a2b3c.opus",
        "audio/ogg",
        4096,
        Utc::now(),
    )
    .unwrap()
}

#[test]
fn new_keeps_fields() {
    let media = sample();
    assert_eq!(media.id, 11);
    assert_eq!(media.article_id, None);
    assert_eq!(media.kind.as_str(), "audio");
    assert_eq!(media.byte_size, 4096);
}

#[test]
fn media_kind_round_trips() {
    for kind in [MediaKind::Image, MediaKind::Audio, MediaKind::Video] {
        assert_eq!(MediaKind::parse(kind.as_str()), Some(kind));
    }
    assert_eq!(MediaKind::parse("document"), None);
}

#[test]
fn new_rejects_empty_key_content_type_and_nonpositive_size() {
    let media = sample();
    assert!(ArticleMedia::new(
        media.id,
        None,
        media.kind,
        "",
        "audio/ogg",
        1,
        media.created_at
    )
    .is_err());
    assert!(ArticleMedia::new(media.id, None, media.kind, "k", " ", 1, media.created_at).is_err());
    assert!(ArticleMedia::new(
        media.id,
        None,
        media.kind,
        "k",
        "audio/ogg",
        0,
        media.created_at
    )
    .is_err());
}
