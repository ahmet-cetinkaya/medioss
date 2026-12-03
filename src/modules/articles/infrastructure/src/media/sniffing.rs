//! Magic-byte sniffing for article media uploads. Pure byte inspection, no
//! process spawning: images (JPEG/PNG/WebP), audio (MP3, Ogg, WAV, FLAC),
//! video (MP4, WebM).

use articles_application::ports::media::{MediaSniffer, SniffedMedia};
use async_trait::async_trait;

pub struct MagicSniffer;

fn is_jpeg(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0xFF, 0xD8, 0xFF])
}

fn is_png(bytes: &[u8]) -> bool {
    bytes.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A])
}

fn is_webp(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP"
}

fn is_mp3(bytes: &[u8]) -> bool {
    // ID3v2 tag or a frame sync ( MPEG audio frame header).
    bytes.starts_with(b"ID3") || (bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0)
}

fn is_ogg(bytes: &[u8]) -> bool {
    bytes.starts_with(b"OggS")
}

fn is_wav(bytes: &[u8]) -> bool {
    bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE"
}

fn is_flac(bytes: &[u8]) -> bool {
    bytes.starts_with(b"fLaC")
}

fn is_mp4(bytes: &[u8]) -> bool {
    // ftyp box at offset 4 with a common major brand.
    if bytes.len() < 12 || &bytes[4..8] != b"ftyp" {
        return false;
    }
    let brand = &bytes[8..12];
    matches!(
        brand,
        b"isom" | b"iso2" | b"mp41" | b"mp42" | b"avc1" | b"M4V " | b"dash"
    )
}

fn is_webm(bytes: &[u8]) -> bool {
    // EBML header magic; matroska brands distinguish WebM from MKV only by
    // doc type, which lives past the sniff window sometimes, so accept the
    // EBML magic and let the declared kind gate video.
    bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3])
}

fn sniff_sync(bytes: &[u8]) -> Option<SniffedMedia> {
    if is_jpeg(bytes) || is_png(bytes) || is_webp(bytes) {
        return Some(SniffedMedia::Image);
    }
    if is_flac(bytes) {
        return Some(SniffedMedia::Flac);
    }
    if is_wav(bytes) {
        return Some(SniffedMedia::Wav);
    }
    if is_ogg(bytes) {
        return Some(SniffedMedia::Ogg);
    }
    if is_mp3(bytes) {
        return Some(SniffedMedia::Mp3);
    }
    if is_mp4(bytes) {
        return Some(SniffedMedia::Mp4);
    }
    if is_webm(bytes) {
        return Some(SniffedMedia::Webm);
    }
    None
}

#[async_trait]
impl MediaSniffer for MagicSniffer {
    async fn sniff(&self, bytes: &[u8]) -> Option<SniffedMedia> {
        sniff_sync(bytes)
    }
}

#[cfg(test)]
#[path = "sniffing.tests.rs"]
mod tests;
