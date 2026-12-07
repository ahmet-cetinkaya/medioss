use super::*;

#[test]
fn test_purpose_strings() {
    assert_eq!(Purpose::MoodNote.as_str(), "mood.note");
    assert_eq!(Purpose::PracticeNote.as_str(), "practice.note");
    assert_eq!(Purpose::MixName.as_str(), "mix.name");
    assert_eq!(Purpose::Avatar.as_str(), "avatar");
    assert_eq!(Purpose::Key.as_str(), "key");
    assert_eq!(Purpose::KeyCheck.as_str(), "keycheck");
}
