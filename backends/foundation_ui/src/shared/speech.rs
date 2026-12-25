//! Permission, audio level, and transcript state for an injected speech recognizer.

use alloc::{format, string::String, vec::Vec};
use core::future::Future;

/// Sample rate in hertz for speech audio frames.
pub const SPEECH_SAMPLE_RATE_HZ: usize = 16_000;

/// Audio samples per level meter bucket (80 milliseconds at 16,000 hertz).
pub const SPEECH_LEVEL_WINDOW_SAMPLES: usize = 1_280;

/// Audio samples per scripted word (300 milliseconds at 16,000 hertz).
pub const SPEECH_SCRIPT_WORD_SAMPLES: usize = 4_800;

const SCRIPTED_WORDS: [&str; 15] = [
    "Speech",
    "input",
    "turns",
    "what",
    "you",
    "say",
    "into",
    "text.",
    "Any",
    "recognizer",
    "plugs",
    "in",
    "through",
    "one",
    "trait.",
];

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

/// The current capture phase of a speech dictation input.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum SpeechPhase {
    /// No recognition session is active.
    #[default]
    Idle,
    /// The recognizer is actively receiving audio.
    Listening,
    /// Capture stopped and the input awaits the final recognizer result.
    Stopping,
}

/// Bucketed audio levels across fixed 80-millisecond windows.
#[derive(Clone, Debug, Default)]
pub struct SpeechLevelMeter {
    carry_samples: usize,
    carry_energy: u64,
    history: Vec<f32>,
    capacity: usize,
}

impl SpeechLevelMeter {
    /// Create a level meter that retains at most `capacity` recent buckets.
    #[must_use]
    pub const fn new(capacity: usize) -> Self {
        Self {
            carry_samples: 0,
            carry_energy: 0,
            history: Vec::new(),
            capacity,
        }
    }

    /// Push mono 16-bit audio samples and emit one level per 80-millisecond bucket.
    /// Partial intervals carry over to the next delivery.
    pub fn push_samples(&mut self, samples: &[i16]) {
        for &sample in samples {
            let abs = i64::from(sample).unsigned_abs();
            self.carry_energy = self.carry_energy.saturating_add(abs);
            self.carry_samples = self.carry_samples.saturating_add(1);
            if self.carry_samples >= SPEECH_LEVEL_WINDOW_SAMPLES {
                let level = normalize_energy(self.carry_energy, self.carry_samples);
                self.push_level(level);
                self.carry_samples = 0;
                self.carry_energy = 0;
            }
        }
    }

    /// Push synthetic uniform audio samples with a normalized amplitude in `0.0..=1.0`.
    pub fn push_synthetic(&mut self, sample_count: usize, amplitude: f32) {
        let clamped = amplitude.clamp(0.0, 1.0);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "Normalized amplitude maps onto positive 16-bit PCM magnitude"
        )]
        let magnitude = (clamped * 24_000.0) as u64;
        let mut remaining = sample_count;
        while remaining > 0 {
            let needed = SPEECH_LEVEL_WINDOW_SAMPLES.saturating_sub(self.carry_samples);
            let take = remaining.min(needed);
            self.carry_energy = self
                .carry_energy
                .saturating_add(magnitude.saturating_mul(take as u64));
            self.carry_samples = self.carry_samples.saturating_add(take);
            remaining -= take;
            if self.carry_samples >= SPEECH_LEVEL_WINDOW_SAMPLES {
                let level = normalize_energy(self.carry_energy, self.carry_samples);
                self.push_level(level);
                self.carry_samples = 0;
                self.carry_energy = 0;
            }
        }
    }

    fn push_level(&mut self, level: f32) {
        if self.capacity == 0 {
            return;
        }
        if self.history.len() == self.capacity {
            self.history.remove(0);
        }
        self.history.push(level);
    }

    /// Return the retained normalized levels in chronological order.
    #[must_use]
    pub fn levels(&self) -> &[f32] {
        &self.history
    }

    /// Clear all retained levels and any partial carry interval.
    pub fn clear(&mut self) {
        self.carry_samples = 0;
        self.carry_energy = 0;
        self.history.clear();
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "Audio energy normalization uses bounded display precision"
)]
fn normalize_energy(energy: u64, samples: usize) -> f32 {
    if samples == 0 {
        return 0.0;
    }
    let avg = (energy as f32) / (samples as f32);
    (avg / 24_000.0).clamp(0.12, 1.0)
}

/// Scripted recognizer advancing one word per 4,800 samples at 16,000 hertz.
#[derive(Clone, Debug, Default)]
pub struct ScriptedSpeechRecognizer {
    total_samples: usize,
    words_emitted: usize,
}

impl ScriptedSpeechRecognizer {
    /// Feed `sample_count` mono samples and return the updated partial phrase.
    pub fn advance(&mut self, sample_count: usize) -> String {
        self.total_samples = self.total_samples.saturating_add(sample_count);
        let words = (self.total_samples / SPEECH_SCRIPT_WORD_SAMPLES).min(SCRIPTED_WORDS.len());
        self.words_emitted = words;
        SCRIPTED_WORDS[..words].join(" ")
    }

    /// Return the current sample count delivered to this recognizer.
    #[must_use]
    pub const fn total_samples(&self) -> usize {
        self.total_samples
    }

    /// Return the number of words emitted so far.
    #[must_use]
    pub const fn words_emitted(&self) -> usize {
        self.words_emitted
    }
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

/// Full dictation field state tracking draft, phase, levels, partial text, and errors.
#[derive(Clone, Debug)]
pub struct SpeechDictationState {
    draft: String,
    phase: SpeechPhase,
    partial: String,
    levels: SpeechLevelMeter,
    error: Option<String>,
    sequence: u64,
    active_attempt: Option<SpeechAttempt>,
    scripted: ScriptedSpeechRecognizer,
    final_commits: u32,
}

impl Default for SpeechDictationState {
    fn default() -> Self {
        Self::new()
    }
}

impl SpeechDictationState {
    /// Create an idle dictation state with an empty draft.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            draft: String::new(),
            phase: SpeechPhase::Idle,
            partial: String::new(),
            levels: SpeechLevelMeter::new(24),
            error: None,
            sequence: 0,
            active_attempt: None,
            scripted: ScriptedSpeechRecognizer {
                total_samples: 0,
                words_emitted: 0,
            },
            final_commits: 0,
        }
    }

    /// Read the current editable draft text.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }

    /// Update the editable draft text from direct user input.
    pub fn set_draft(&mut self, draft: impl Into<String>) {
        self.draft = draft.into();
    }

    /// Read the current dictation phase.
    #[must_use]
    pub const fn phase(&self) -> SpeechPhase {
        self.phase
    }

    /// Read the current temporary partial transcript.
    #[must_use]
    pub fn partial_transcript(&self) -> &str {
        &self.partial
    }

    /// Read the retained audio level buckets.
    #[must_use]
    pub fn levels(&self) -> &[f32] {
        self.levels.levels()
    }

    /// Read the most recent error notification text, if any.
    #[must_use]
    pub fn error_message(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Return the total number of committed final transcripts.
    #[must_use]
    pub const fn final_commits(&self) -> u32 {
        self.final_commits
    }

    /// Return the total audio samples delivered during the current or last attempt.
    #[must_use]
    pub const fn delivered_samples(&self) -> usize {
        self.scripted.total_samples()
    }

    /// Start a new recognition session when idle.
    pub fn start(&mut self) -> Option<SpeechAttempt> {
        if self.phase != SpeechPhase::Idle {
            return None;
        }
        self.sequence = self.sequence.checked_add(1)?;
        let attempt = SpeechAttempt(self.sequence);
        self.active_attempt = Some(attempt);
        self.phase = SpeechPhase::Listening;
        self.partial.clear();
        self.levels.clear();
        self.error = None;
        self.scripted = ScriptedSpeechRecognizer::default();
        Some(attempt)
    }

    /// Feed mono PCM samples and optionally advance the scripted transcript.
    pub fn feed_samples(&mut self, samples: &[i16], scripted: bool) {
        if self.phase != SpeechPhase::Listening {
            return;
        }
        self.levels.push_samples(samples);
        if scripted {
            self.partial = self.scripted.advance(samples.len());
        }
    }

    /// Feed synthetic audio samples for `sample_count` frames and advance the scripted text.
    pub fn feed_scripted(&mut self, sample_count: usize) {
        if self.phase != SpeechPhase::Listening {
            return;
        }
        let step = self.scripted.words_emitted() + 1;
        #[expect(
            clippy::cast_precision_loss,
            reason = "Bounded step modulates synthetic display waveform amplitude"
        )]
        let amplitude = 0.35 + ((step % 5) as f32) * 0.14;
        self.levels.push_synthetic(sample_count, amplitude);
        self.partial = self.scripted.advance(sample_count);
    }

    /// Set a partial transcript directly from a host recognizer event.
    pub fn set_partial(&mut self, text: impl Into<String>) {
        if self.phase == SpeechPhase::Listening {
            self.partial = text.into();
        }
    }

    /// Enter the stopping state without yet committing the final transcript.
    pub fn request_stop(&mut self) -> bool {
        if self.phase != SpeechPhase::Listening {
            return false;
        }
        self.phase = SpeechPhase::Stopping;
        self.levels.clear();
        true
    }

    /// Stop capture and commit the current partial transcript once when non-empty.
    pub fn stop_and_commit_partial(&mut self) -> bool {
        if self.phase == SpeechPhase::Idle {
            return false;
        }
        let committed = core::mem::take(&mut self.partial);
        self.finish_attempt(&committed);
        true
    }

    /// Complete an active or stopping attempt with the recognizer's final text.
    pub fn complete_final(&mut self, attempt: SpeechAttempt, text: &str) -> bool {
        if self.phase == SpeechPhase::Idle || self.active_attempt != Some(attempt) {
            return false;
        }
        self.partial.clear();
        self.finish_attempt(text);
        true
    }

    fn finish_attempt(&mut self, text: &str) {
        self.active_attempt = None;
        self.phase = SpeechPhase::Idle;
        self.levels.clear();
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            if !self.draft.is_empty() && !self.draft.ends_with(' ') {
                self.draft.push(' ');
            }
            self.draft.push_str(trimmed);
            self.final_commits = self.final_commits.saturating_add(1);
        }
    }

    /// Cancel capture, discard any partial transcript, and preserve the draft.
    pub fn cancel(&mut self) -> bool {
        if self.phase == SpeechPhase::Idle {
            return false;
        }
        self.active_attempt = None;
        self.phase = SpeechPhase::Idle;
        self.partial.clear();
        self.levels.clear();
        true
    }

    /// Record a recognition failure, discard partial text, and preserve the draft.
    pub fn fail(&mut self, reason: &str) {
        self.active_attempt = None;
        self.phase = SpeechPhase::Idle;
        self.partial.clear();
        self.levels.clear();
        self.error = Some(format!("speech recognition failed: {reason}"));
    }

    /// Clear any displayed recognition error notification.
    pub fn clear_error(&mut self) {
        self.error = None;
    }
}
