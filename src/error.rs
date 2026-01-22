use std::path::PathBuf;

use thiserror::Error;

#[derive(Error, Debug)]
pub enum RipgrepError {
    #[error("Failed to read file {path:?}: {source:?}")]
    ReadError {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Processing failed for {path:?}: {reason:?}")]
    ProcessingError { path: PathBuf, reason: String },
}
