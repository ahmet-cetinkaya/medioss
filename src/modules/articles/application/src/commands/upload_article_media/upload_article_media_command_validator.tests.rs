use super::*;
use crate::ports::staged_upload::StagedMedia;

fn command(size: u64, sniff: &[u8]) -> UploadArticleMediaCommand {
    UploadArticleMediaCommand {
        staged: StagedMedia {
            address: "a".into(),
            size_bytes: size,
        },
        declared_kind: articles_domain::MediaKind::Image,
        sniff_bytes: sniff.to_vec(),
        image_bytes: None,
    }
}

#[test]
fn rejects_empty_uploads() {
    assert_eq!(
        UploadArticleMediaCommandValidator.validate(&command(0, b"x")),
        Err(ApplicationError::InvalidInput("empty upload"))
    );
    assert_eq!(
        UploadArticleMediaCommandValidator.validate(&command(4, b"")),
        Err(ApplicationError::InvalidInput("sniff window"))
    );
    assert!(UploadArticleMediaCommandValidator
        .validate(&command(4, b"x"))
        .is_ok());
}
