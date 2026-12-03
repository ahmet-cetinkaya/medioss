use super::*;
use articles_application::ports::media::ImageNormalizer;
use std::io::Cursor;

fn png(width: u32, height: u32) -> Vec<u8> {
    let mut bytes = Vec::new();
    image::DynamicImage::new_rgb8(width, height)
        .write_to(&mut Cursor::new(&mut bytes), image::ImageFormat::Png)
        .unwrap();
    bytes
}

#[tokio::test]
async fn normalizer_keeps_the_aspect_ratio_and_returns_webp() {
    // Normalization admits a bounded number of jobs; serialize with the other tests.
    let _lock = crate::image_normalization::NORMALIZATION_TEST_LOCK
        .lock()
        .await;
    let normalizer = ArticleImageNormalizer {
        maximum_dimension: MAX_BODY_IMAGE_DIMENSION,
        maximum_output_bytes: MAX_BODY_IMAGE_OUTPUT_BYTES,
    };
    let webp = normalizer.normalize(png(40, 20)).await.unwrap();
    let decoded = image::load_from_memory(&webp).unwrap();
    assert_eq!(decoded.width(), 2 * decoded.height());
    assert!(decoded.width() <= MAX_BODY_IMAGE_DIMENSION);
    assert_eq!(&webp[8..12], b"WEBP");
}
