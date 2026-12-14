//! Reject results from attachment attempts that are no longer current.

/// Identifies one retry for an attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttachmentAttempt(u64);

impl AttachmentAttempt {
    /// The attempt value carried by the attachment's completion event.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

/// The current state of one attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AttachmentStatus {
    /// The upload failed and can be retried.
    Failed,
    /// One retry is in progress.
    Retrying(AttachmentAttempt),
    /// The current upload succeeded.
    Attached,
    /// The user removed the attachment.
    Removed,
}

/// The attempt and status of one application attachment.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AttachmentRetry {
    status: AttachmentStatus,
    generation: u64,
}

impl Default for AttachmentRetry {
    fn default() -> Self {
        Self {
            status: AttachmentStatus::Failed,
            generation: 0,
        }
    }
}

impl AttachmentRetry {
    /// Return the current status.
    #[must_use]
    pub const fn status(self) -> AttachmentStatus {
        self.status
    }

    /// Start a new retry only from the failed state.
    pub fn retry(&mut self) -> Option<AttachmentAttempt> {
        if self.status != AttachmentStatus::Failed {
            return None;
        }
        self.generation = self.generation.checked_add(1)?;
        let attempt = AttachmentAttempt(self.generation);
        self.status = AttachmentStatus::Retrying(attempt);
        Some(attempt)
    }

    /// Apply a result only while its original attempt is still active.
    pub fn complete(&mut self, attempt: AttachmentAttempt, succeeded: bool) -> bool {
        if self.status != AttachmentStatus::Retrying(attempt) {
            return false;
        }
        self.status = if succeeded {
            AttachmentStatus::Attached
        } else {
            AttachmentStatus::Failed
        };
        true
    }

    /// Remove the attachment. Any result from a held attempt becomes stale.
    pub fn remove(&mut self) {
        self.status = AttachmentStatus::Removed;
    }
}
