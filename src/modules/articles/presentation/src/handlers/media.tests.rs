use super::*;

const ABOVE_EVERY_CAP: usize = usize::MAX / 2;

#[test]
fn each_kind_has_its_own_cap() {
    assert_eq!(kind_cap(MediaKind::Image, ABOVE_EVERY_CAP), MAX_IMAGE_BYTES);
    assert_eq!(kind_cap(MediaKind::Audio, ABOVE_EVERY_CAP), MAX_AUDIO_BYTES);
    assert_eq!(kind_cap(MediaKind::Video, ABOVE_EVERY_CAP), MAX_VIDEO_BYTES);
}

#[test]
fn the_operator_ceiling_only_lowers_a_cap() {
    assert_eq!(kind_cap(MediaKind::Video, 1024), 1024);
    assert_eq!(kind_cap(MediaKind::Image, 1024), 1024);
}
