use super::*;

#[test]
fn rejects_empty_title() {
    assert_eq!(
        UpdateArticleCommandValidator.validate(&UpdateArticleCommand {
            id: 1,
            title: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: "x".into(),
        }),
        Err(ApplicationError::InvalidInput("title"))
    );
}
