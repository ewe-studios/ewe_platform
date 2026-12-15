//! Permission and result state for an injected speech recognizer.

use alloc::string::String;
use core::future::Future;

/// The identity of one recognition attempt within a speech input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SpeechAttempt(u64);

/// A reason that recognition cannot start or stop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SpeechError {
    /// The user or host denied permission.
    PermissionDenied,
    /// The host could not perform the request.
    Unavailable,
    /// A result is still pending for an active attempt.
    Busy,
    /// No attempt identifiers remain in this input.
    Exhausted,
}

/// The host supplies this capability. A test can supply a controlled recognizer.
pub trait SpeechRecognizer {
    /// Request permission and start the named attempt.
    fn start(&self, attempt: SpeechAttempt)
        -> impl Future<Output = Result<(), SpeechError>> + Send;

    /// Stop the named attempt and wait for the host to release it.
    fn cancel(
        &self,
        attempt: SpeechAttempt,
    ) -> impl Future<Output = Result<(), SpeechError>> + Send;
}

/// The accepted transcript and current attempt for one speech input.
#[derive(Clone, Debug, Default)]
pub struct SpeechState {
    sequence: u64,
    active: Option<SpeechAttempt>,
    transcript: Option<String>,
}

impl SpeechState {
    /// Start one new attempt. A denied request leaves the input inactive.
    ///
    /// # Errors
    /// Returns a permission, host or state error when recognition cannot start.
    pub async fn start(
        &mut self,
        recognizer: &impl SpeechRecognizer,
    ) -> Result<SpeechAttempt, SpeechError> {
        if self.active.is_some() {
            return Err(SpeechError::Busy);
        }
        self.sequence = self.sequence.checked_add(1).ok_or(SpeechError::Exhausted)?;
        let attempt = SpeechAttempt(self.sequence);
        recognizer.start(attempt).await?;
        self.active = Some(attempt);
        Ok(attempt)
    }

    /// Cancel the active attempt before waiting for the host to stop.
    ///
    /// # Errors
    /// Returns a host error if the recognizer does not acknowledge cancellation.
    pub async fn cancel(
        &mut self,
        recognizer: &impl SpeechRecognizer,
    ) -> Result<bool, SpeechError> {
        let Some(attempt) = self.active.take() else {
            return Ok(false);
        };
        recognizer.cancel(attempt).await?;
        Ok(true)
    }

    /// Commit the final text once, only for the current attempt.
    pub fn accept_final(&mut self, attempt: SpeechAttempt, text: String) -> bool {
        if self.active != Some(attempt) {
            return false;
        }
        self.active = None;
        self.transcript = Some(text);
        true
    }

    /// Whether the recognizer has an active attempt.
    #[must_use]
    pub fn listening(&self) -> bool {
        self.active.is_some()
    }

    /// The last accepted transcript.
    #[must_use]
    pub fn transcript(&self) -> Option<&str> {
        self.transcript.as_deref()
    }
}
