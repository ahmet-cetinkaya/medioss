use super::*;

#[test]
fn rejects_bad_title_description_and_body() {
    let validator = CreateArticleCommandValidator;
    assert_eq!(
        validator.validate(&CreateArticleCommand {
            title: " ".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: "x".into(),
        }),
        Err(ApplicationError::InvalidInput("title"))
    );
    let over_desc = "x".repeat(301);
    assert_eq!(
        validator.validate(&CreateArticleCommand {
            title: "T".into(),
            description: over_desc,
            category_id: 1,
            cover_media_id: None,
            body: "x".into(),
        }),
        Err(ApplicationError::InvalidInput("description"))
    );
    let over = "x".repeat(500_001);
    assert!(validator
        .validate(&CreateArticleCommand {
            title: "T".into(),
            description: "".into(),
            category_id: 1,
            cover_media_id: None,
            body: over,
        })
        .is_err());
}

#[test]
fn referenced_ids_merge_body_and_cover() {
    let command = CreateArticleCommand {
        title: "T".into(),
        description: "".into(),
        category_id: 1,
        cover_media_id: Some(3),
        body: "![](media://4) ![](media://3)".into(),
    };
    assert_eq!(referenced_media_ids(&command), vec![4, 3]);
}
