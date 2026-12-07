use thiserror::Error;

#[derive(Debug, Error)]
pub enum SealerError {
    #[error("Encryption or decryption failed")]
    Crypto(#[from] chacha20poly1305::Error),

    #[error("Base64 decoding failed")]
    Base64(#[from] base64::DecodeError),

    #[error("Invalid sealed format or prefix")]
    InvalidFormat,

    #[error("The operating-system random source failed")]
    Random,

    #[error("Invalid file magic bytes")]
    InvalidMagic,

    #[error("Unsupported cipher version")]
    UnsupportedVersion(u8),

    #[error("UTF-8 decoding failed")]
    Utf8(#[from] std::string::FromUtf8Error),
}
