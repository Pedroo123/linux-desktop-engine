#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Message(String),
}

pub type Result<T> = std::result::Result<T, Error>;

/// Turns any displayable error into [`Error::Message`].
pub fn msg(error: impl std::fmt::Display) -> Error {
    Error::Message(error.to_string())
}
