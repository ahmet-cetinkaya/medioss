use super::*;

#[test]
fn rejects_empty_title_and_invalid_description() {
    assert_eq!(
        UpdateArticleCommandValidator.validate(&UpdateArticleCommand {
            id: 1,
            title: "".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: "x".into(),
        }),
        Err(ApplicationError::InvalidInput("title"))
    );
    let over_desc = "x".repeat(301);
    assert_eq!(
        UpdateArticleCommandValidator.validate(&UpdateArticleCommand {
            id: 1,
            title: "T".into(),
            description: over_desc,
            category_id: 1,
            cover_media_id: None,
            body: "x".into(),
        }),
        Err(ApplicationError::InvalidInput("description"))
    );
}
