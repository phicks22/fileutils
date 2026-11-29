// Error types for fileutils

use std::path::PathBuf;
use thiserror::Error;

type BoxError = Box<dyn std::error::Error + Send + Sync>;

/// Shared error types
#[derive(Debug, Error)]
pub enum FuError {
    #[error("{path}")]
    FileNotFound { path: PathBuf },

    #[error("{e}")]
    BsonError { e: String },

    #[error("invalid BSON: {0}")]
    InvalidBson(InvalidBsonReason),

    #[error("Unable to read path: {path}")]
    PlRefPathError { path: PathBuf },

    #[error("Unable to scan LazyFrame from {path}")]
    ScanError {
        path: PathBuf,
        #[source]
        source: BoxError,
    },

    #[error("{source}")]
    QueryError {
        #[source]
        source: BoxError,
    },
}

#[derive(Debug, Error)]
pub enum InvalidBsonReason {
    #[error("bad document length")]
    BadLength(String),

    #[error("bad document content")]
    BadContent(String),

    #[error("bad document conversion to string")]
    BadConversion(String),
}
