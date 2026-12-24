/// A stored blob's bytes, read as they are consumed.
pub struct BlobReader(pub Box<dyn futures_io::AsyncRead + Send + Unpin>);
