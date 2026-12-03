use super::*;

#[test]
fn image_normalization_errors_map_to_application_errors() {
    assert_eq!(
        ApplicationError::from(ImageNormalizationError::InvalidPayload),
        ApplicationError::UnsupportedMedia
    );
    assert_eq!(
        ApplicationError::from(ImageNormalizationError::OutputTooLarge),
        ApplicationError::PayloadTooLarge
    );
    assert_eq!(
        ApplicationError::from(ImageNormalizationError::Busy),
        ApplicationError::Busy
    );
    assert!(matches!(
        ApplicationError::from(ImageNormalizationError::WorkerFailed),
        ApplicationError::Storage(_)
    ));
}
