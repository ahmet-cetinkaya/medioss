use crate::ports::MediaRepository;
use crate::ApplicationError;
use articles_domain::MediaKind;

/// Rejects a cover that exists but is not an image. An unknown id is left to
/// the media claim, which reports it as a bad reference.
pub async fn ensure_cover_image(
    media: &dyn MediaRepository,
    cover_media_id: Option<i64>,
) -> Result<(), ApplicationError> {
    let Some(id) = cover_media_id else {
        return Ok(());
    };
    let cover = media.find(id).await.map_err(ApplicationError::Repository)?;
    match cover {
        Some(medium) if medium.kind != MediaKind::Image => {
            Err(ApplicationError::InvalidInput("cover"))
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
#[path = "ensure_cover_image.tests.rs"]
mod tests;
