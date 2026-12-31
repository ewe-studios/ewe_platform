//! Error types for email validation, transport, signing, and bindings.

use derive_more::{Display, Error};

/// Errors returned by [`EmailSender`](crate::EmailSender) implementations and
/// message validation.
#[derive(Debug, Clone, PartialEq, Eq, Display, Error)]
pub enum EmailError {
    /// A message failed address, content, header, or limit validation.
    #[display("invalid email message: {_0}")]
    InvalidMessage(#[error(not(source))] String),
    /// A provider configuration value is invalid.
    #[display("invalid email configuration: {_0}")]
    InvalidConfig(#[error(not(source))] String),
    /// A required entry is absent from [`foundation_context::Ctx`].
    #[display("missing context: {_0}")]
    MissingContext(#[error(not(source))] String),
    /// The network client failed or returned an unreadable response.
    #[display("email transport error: {_0}")]
    Transport(#[error(not(source))] String),
    /// The remote provider rejected the request.
    #[display("email provider rejected request with HTTP {status}: {body}")]
    ProviderRejected {
        /// Hypertext Transfer Protocol (HTTP) status code from the provider.
        status: u16,
        /// Bounded error response body text from the provider.
        body: String,
    },
    /// Request signing failed before transmission.
    #[display("email request signing error: {_0}")]
    Signing(#[error(not(source))] String),
    /// The WebAssembly (Wasm) host binding failed.
    #[display("email binding error: {_0}")]
    WasmBinding(#[error(not(source))] String),
}
