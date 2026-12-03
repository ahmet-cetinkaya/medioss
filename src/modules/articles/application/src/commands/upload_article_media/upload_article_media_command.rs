/// Stages, sniffs, and stores one article medium. Images are normalized
/// before storage; audio and video are stored byte-for-byte (spec FR-007).
#[derive(Debug, Clone)]
pub struct UploadArticleMediaCommand {
    /// The staged upload to inspect and store.
    pub staged: crate::ports::staged_upload::StagedMedia,
    /// The kind the client declared, checked against the sniffed bytes.
    pub declared_kind: articles_domain::MediaKind,
    /// Sniff window: bytes read from the staged file's start.
    pub sniff_bytes: Vec<u8>,
    /// Normalized image bytes, when the upload is an image.
    pub image_bytes: Option<Vec<u8>>,
}
