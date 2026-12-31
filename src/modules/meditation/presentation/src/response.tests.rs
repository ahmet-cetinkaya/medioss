use axum::http::StatusCode;
use meditation_application::{ports::CoverNormalizationError, ApplicationError};

use super::{status_for, without_paths};

#[test]
fn normalizer_outcomes_map_to_documented_statuses() {
    let cases = [
        (
            CoverNormalizationError::InvalidPayload,
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
        ),
        (
            CoverNormalizationError::OutputTooLarge,
            StatusCode::PAYLOAD_TOO_LARGE,
        ),
        (
            CoverNormalizationError::Busy,
            StatusCode::SERVICE_UNAVAILABLE,
        ),
        (
            CoverNormalizationError::WorkerFailed,
            StatusCode::INTERNAL_SERVER_ERROR,
        ),
    ];
    for (normalizer_error, expected) in cases {
        assert_eq!(
            status_for(&ApplicationError::from(normalizer_error)),
            expected
        );
    }
}

#[test]
fn storage_failures_answer_internal_server_error() {
    let error = ApplicationError::Storage("disk".to_owned());
    assert_eq!(status_for(&error), StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn a_logged_cause_keeps_the_reason_and_drops_the_path() {
    let cases = [
        (
            "io on /srv/My Data/media/sleep/my-name-1a.flac: No space left on device (os error 28)",
            "io on <path>: No space left on device (os error 28)",
        ),
        (
            "invalid storage key: sleep/my name",
            "invalid storage key: <path>",
        ),
        ("database is locked", "database is locked"),
    ];
    for (cause, logged) in cases {
        assert_eq!(without_paths(cause), logged);
    }
}
