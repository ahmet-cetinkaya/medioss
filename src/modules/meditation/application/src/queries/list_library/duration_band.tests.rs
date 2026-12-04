use super::*;

const MINUTE: i64 = 60_000;

#[test]
fn the_edges_belong_to_the_documented_band() {
    assert!(DurationBand::Under10.contains(10 * MINUTE - 1000));
    assert!(!DurationBand::Under10.contains(10 * MINUTE));
    assert!(DurationBand::TenToTwenty.contains(10 * MINUTE));
    assert!(DurationBand::TenToTwenty.contains(20 * MINUTE));
    assert!(!DurationBand::TenToTwenty.contains(20 * MINUTE + 1));
    assert!(DurationBand::Over20.contains(20 * MINUTE + 1));
}

#[test]
fn an_unknown_duration_is_in_no_band() {
    for band in [
        DurationBand::Under10,
        DurationBand::TenToTwenty,
        DurationBand::Over20,
    ] {
        assert!(!band.contains(0));
    }
}
