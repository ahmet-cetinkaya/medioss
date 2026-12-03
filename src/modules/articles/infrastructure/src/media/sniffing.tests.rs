use super::*;

fn with_magic(prefix: &[u8]) -> Vec<u8> {
    let mut bytes = prefix.to_vec();
    bytes.extend(std::iter::repeat_n(
        0u8,
        64.max(prefix.len()) - prefix.len(),
    ));
    bytes
}

#[test]
fn recognizes_each_accepted_kind() {
    assert_eq!(
        sniff_sync(&with_magic(&[0xFF, 0xD8, 0xFF, 0xE0])),
        Some(SniffedMedia::Image)
    );
    assert_eq!(
        sniff_sync(&with_magic(&[
            0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A
        ])),
        Some(SniffedMedia::Image)
    );
    let mut webp = b"RIFF\x00\x00\x00\x00WEBP".to_vec();
    webp.extend(std::iter::repeat_n(0u8, 16));
    assert_eq!(sniff_sync(&webp), Some(SniffedMedia::Image));
    assert_eq!(sniff_sync(&with_magic(b"ID3")), Some(SniffedMedia::Mp3));
    assert_eq!(sniff_sync(&with_magic(b"OggS")), Some(SniffedMedia::Ogg));
    let mut wav = b"RIFF\x00\x00\x00\x00WAVE".to_vec();
    wav.extend(std::iter::repeat_n(0u8, 16));
    assert_eq!(sniff_sync(&wav), Some(SniffedMedia::Wav));
    assert_eq!(sniff_sync(&with_magic(b"fLaC")), Some(SniffedMedia::Flac));
    let mut mp4 = b"\x00\x00\x00\x20ftypisom".to_vec();
    mp4.extend(std::iter::repeat_n(0u8, 16));
    assert_eq!(sniff_sync(&mp4), Some(SniffedMedia::Mp4));
    assert_eq!(
        sniff_sync(&with_magic(&[0x1A, 0x45, 0xDF, 0xA3])),
        Some(SniffedMedia::Webm)
    );
}

#[test]
fn rejects_unknown_bytes_and_text() {
    assert_eq!(
        sniff_sync(&with_magic(b"hello world this is not media at all!!")),
        None
    );
    assert_eq!(sniff_sync(&[]), None);
    // RIFF container that is neither WebP nor WAV.
    let mut riff = b"RIFF\x00\x00\x00\x00AVI ".to_vec();
    riff.extend(std::iter::repeat_n(0u8, 16));
    assert_eq!(sniff_sync(&riff), None);
}

#[tokio::test]
async fn sniffer_trait_delegates() {
    use articles_application::ports::media::MediaSniffer;
    assert_eq!(
        MagicSniffer.sniff(&with_magic(b"OggS")).await,
        Some(SniffedMedia::Ogg)
    );
}
