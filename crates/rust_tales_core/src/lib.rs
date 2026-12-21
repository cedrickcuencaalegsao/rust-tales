//! Shared types for Rust Tales. This crate must stay free of framework dependencies.

/// Result type used across Rust Tales.
pub type Result<T, E = Error> = std::result::Result<T, E>;

/// Error type used across Rust Tales.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("validation error: {0}")]
    Validation(String),

    #[error("{context}: {source}")]
    Io {
        context: String,
        #[source]
        source: std::io::Error,
    },
}

impl Error {
    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::Io {
            context: context.into(),
            source,
        }
    }
}
