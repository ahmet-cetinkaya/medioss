use super::*;

#[test]
fn sniffed_media_maps_to_stored_extension_type_and_kind() {
    let cases = [
        (
            SniffedMedia::Image,
            "webp",
            "image/webp",
            articles_domain::MediaKind::Image,
        ),
        (
            SniffedMedia::Mp3,
            "mp3",
            "audio/mpeg",
            articles_domain::MediaKind::Audio,
        ),
        (
            SniffedMedia::Ogg,
            "ogg",
            "audio/ogg",
            articles_domain::MediaKind::Audio,
        ),
        (
            SniffedMedia::Wav,
            "wav",
            "audio/wav",
            articles_domain::MediaKind::Audio,
        ),
        (
            SniffedMedia::Flac,
            "flac",
            "audio/flac",
            articles_domain::MediaKind::Audio,
        ),
        (
            SniffedMedia::Mp4,
            "mp4",
            "video/mp4",
            articles_domain::MediaKind::Video,
        ),
        (
            SniffedMedia::Webm,
            "webm",
            "video/webm",
            articles_domain::MediaKind::Video,
        ),
    ];
    for (sniffed, ext, content_type, kind) in cases {
        assert_eq!(sniffed.extension(), ext);
        assert_eq!(sniffed.content_type(), content_type);
        assert_eq!(sniffed.kind(), kind);
    }
}
