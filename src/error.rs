use thiserror::Error;

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Error)]
pub enum Error {
    #[error("unsupported symbology: {0}")]
    UnsupportedSymbology(String),
    #[error("encoding failed: {0}")]
    Encoding(String),
    #[error("image error: {0}")]
    Image(String),
}
