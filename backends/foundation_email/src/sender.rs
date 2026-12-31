//! The asynchronous trait implemented by every email provider.

use foundation_context::Ctx;

use crate::error::EmailError;
use crate::types::{EmailMessage, EmailReceipt};

/// Sends a transactional email message through a configured provider.
///
/// Implementations read wall-clock timestamps and generated identifiers from
/// `ctx` rather than global system calls.
#[async_trait::async_trait]
pub trait EmailSender: Send + Sync {
    /// Validates and sends `message` using effects from `ctx`.
    ///
    /// # Errors
    ///
    /// Returns [`EmailError`] when validation fails, context entries are
    /// missing, signing fails, transport fails, or the provider rejects the
    /// message.
    async fn send(&self, message: &EmailMessage, ctx: &Ctx) -> Result<EmailReceipt, EmailError>;
}
