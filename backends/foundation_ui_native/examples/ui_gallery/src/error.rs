//! Errors at the Gallery application boundaries.

use derive_more::{Display, Error};

/// A failed gallery operation or invalid application input.
#[derive(Clone, Debug, Display, Error, PartialEq, Eq)]
pub enum GalleryError {
    /// The host did not install the gallery environment in the context.
    #[display("The host did not install the Gallery environment")]
    MissingEnvironment,
    /// The host did not supply the monotonic clock.
    #[display("The Gallery context has no clock")]
    MissingClock,
    /// The host did not supply a timer.
    #[display("The Gallery context has no timer")]
    MissingTimer,
    /// A transfer did not finish within the configured interval.
    #[display("The Gallery request did not finish in time")]
    Timeout,
    /// One configured limit cannot be used.
    #[display("Invalid Gallery configuration: {_0}")]
    InvalidConfig(#[error(not(source))] &'static str),
    /// The selected provider does not support atomic SQL batches.
    #[display("The Gallery store requires atomic SQL batches")]
    NonTransactionalStore,
    /// Model, view state, or cache metadata could not be read or written.
    #[display("Gallery storage failed: {_0}")]
    Storage(#[error(not(source))] String),
    /// The server request or private file operation failed.
    #[display("Gallery source failed: {_0}")]
    Source(#[error(not(source))] String),
    /// An image could not be validated, staged, or read.
    #[display("Gallery image failed: {_0}")]
    Image(#[error(not(source))] String),
    /// The snapshot fails its content or identity checks.
    #[display("Invalid Server snapshot: {_0}")]
    InvalidSnapshot(#[error(not(source))] &'static str),
    /// A configured bound stopped the operation.
    #[display("Gallery limit exceeded: {_0}")]
    Limit(#[error(not(source))] &'static str),
    /// The caller asked to update a gallery before opening it.
    #[display("The Gallery is not open")]
    NotOpen,
    /// The cursor cannot be used with this collection.
    #[display("The Gallery cursor has no available anchor")]
    StaleCursor,
    /// Another request already advanced the published Server snapshot.
    #[display("The Gallery snapshot changed before publication")]
    StaleSnapshot,
}

impl From<foundation_db::StorageError> for GalleryError {
    fn from(error: foundation_db::StorageError) -> Self {
        Self::Storage(error.to_string())
    }
}

impl From<serde_json::Error> for GalleryError {
    fn from(error: serde_json::Error) -> Self {
        Self::Storage(error.to_string())
    }
}
