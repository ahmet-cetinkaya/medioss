use super::*;
use chrono::Utc;

#[test]
fn accepts_a_cutoff() {
    assert!(SweepAbandonedMediaCommandValidator
        .validate(&SweepAbandonedMediaCommand { before: Utc::now() })
        .is_ok());
}
