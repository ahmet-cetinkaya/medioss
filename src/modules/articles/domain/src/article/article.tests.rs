use super::*;

#[test]
fn new_validates_title_description_and_allows_empty_body() {
    let article = Article::new(
        1,
        "  Uyku üzerine  ",
        "  A summary  ",
        2,
        None,
        "",
        Utc::now(),
        Utc::now(),
    )
    .unwrap();
    assert_eq!(article.title, "Uyku üzerine");
    assert_eq!(article.description, "A summary");
    assert_eq!(article.body, "");
    assert!(Article::new(1, "", "", 2, None, "x", Utc::now(), Utc::now()).is_err());
    let too_long_desc = "x".repeat(301);
    assert!(Article::new(
        1,
        "Title",
        &too_long_desc,
        2,
        None,
        "x",
        Utc::now(),
        Utc::now()
    )
    .is_err());
}

#[test]
fn embedded_media_ids_collects_unique_in_order() {
    let body =
        "![](media://3) text ![](media://7) again ![cover](media://3) not-media:/9 media://x";
    assert_eq!(embedded_media_ids(body), vec![3, 7]);
}

#[test]
fn embedded_media_ids_ignores_zero_and_overflow() {
    assert_eq!(
        embedded_media_ids("media://0 media://99999999999999999999"),
        Vec::<i64>::new()
    );
}
