use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServerKeyError {
    #[error("Server key is empty or invalid length (must decode to exactly 32 bytes)")]
    InvalidLength,

    #[error("Server key base64 or hex decoding failed")]
    DecodingFailed(#[from] base64::DecodeError),

    #[error("Server key hex decoding failed")]
    HexDecodingFailed(#[from] hex::FromHexError),
}
