//! In-memory email recorder for unit, deterministic simulation, and acceptance tests.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use tracing::{info, warn};

use crate::error::EmailError;
use crate::sender::EmailSender;
use crate::types::{accepted_at_ms, next_message_id, EmailLimits, EmailMessage, EmailReceipt};

/// One accepted email recorded by [`MemoryEmailSender`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentEmail {
    /// Receipt returned to the caller.
    pub receipt: EmailReceipt,
    /// Validated message that the caller sent.
    pub message: EmailMessage,
}

#[derive(Debug)]
struct MemoryState {
    sent: Vec<SentEmail>,
    failures: VecDeque<EmailError>,
}

/// Thread-safe in-memory [`EmailSender`] that captures sent messages.
///
/// Use [`Self::fail_next`] to queue deterministic provider errors.
#[derive(Debug, Clone)]
pub struct MemoryEmailSender {
    state: Arc<Mutex<MemoryState>>,
    limits: EmailLimits,
    provider: String,
}

impl Default for MemoryEmailSender {
    fn default() -> Self {
        Self::new()
    }
}

impl MemoryEmailSender {
    /// Creates an empty recorder with default limits.
    #[must_use]
    pub fn new() -> Self {
        Self::with_limits(EmailLimits::default())
    }

    /// Creates an empty recorder with explicit validation limits.
    #[must_use]
    pub fn with_limits(limits: EmailLimits) -> Self {
        Self {
            state: Arc::new(Mutex::new(MemoryState {
                sent: Vec::new(),
                failures: VecDeque::new(),
            })),
            limits,
            provider: "memory".to_string(),
        }
    }

    /// Queues an error to return from the next [`EmailSender::send`] call.
    ///
    /// Multiple calls queue errors in first-in, first-out order.
    pub fn fail_next(&self, error: EmailError) {
        let mut state = self.lock_state();
        state.failures.push_back(error);
    }

    /// Returns a snapshot of every recorded email in send order.
    #[must_use]
    pub fn sent(&self) -> Vec<SentEmail> {
        self.lock_state().sent.clone()
    }

    /// Returns the most recently recorded email, if any.
    #[must_use]
    pub fn last(&self) -> Option<SentEmail> {
        self.lock_state().sent.last().cloned()
    }

    /// Returns the number of recorded emails.
    #[must_use]
    pub fn len(&self) -> usize {
        self.lock_state().sent.len()
    }

    /// Returns `true` when no emails are recorded.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.lock_state().sent.is_empty()
    }

    /// Removes all recorded emails and queued failures.
    pub fn clear(&self) {
        let mut state = self.lock_state();
        state.sent.clear();
        state.failures.clear();
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, MemoryState> {
        match self.state.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
}

#[async_trait::async_trait]
impl EmailSender for MemoryEmailSender {
    #[tracing::instrument(skip_all, fields(provider = "memory", recipient_count = message.to.len()))]
    async fn send(&self, message: &EmailMessage, ctx: &Ctx) -> Result<EmailReceipt, EmailError> {
        message.validate(&self.limits)?;

        if let Some(error) = self.lock_state().failures.pop_front() {
            warn!(provider = "memory", "returning injected email send failure");
            return Err(error);
        }

        let receipt = EmailReceipt {
            message_id: next_message_id(ctx)?,
            provider: self.provider.clone(),
            accepted_at_ms: accepted_at_ms(ctx)?,
        };

        self.lock_state().sent.push(SentEmail {
            receipt: receipt.clone(),
            message: message.clone(),
        });

        info!(
            provider = "memory",
            message_id = %receipt.message_id,
            "recorded email in memory"
        );
        Ok(receipt)
    }
}
