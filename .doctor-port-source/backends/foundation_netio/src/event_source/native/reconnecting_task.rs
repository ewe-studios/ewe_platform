//! Reconnecting SSE client [`TaskIterator`](foundation_core::valtron::TaskIterator) implementation.
//!
//! WHY: SSE connections can drop at any time. Clients need automatic reconnection
//! with exponential backoff and Last-Event-ID resume to avoid missing events.
//!
//! WHAT: Wraps [`EventSourceTask`] with reconnection logic. When the inner task
//! closes (EOF or error), transitions to a backoff state and creates a new
//! inner task with the tracked Last-Event-ID.
//!
//! HOW: State machine: Connected → Waiting → Reconnecting → Connected (loop).
//! Uses [`ExponentialBackoffDecider`] for backoff timing. Tracks `last_event_id`
//! from received events. Respects server `retry:` field.
//!
//! PHASE 3 SCOPE: Max reconnect duration support.

use crate::event_source::{
    Event, EventSourceFailure, EventSourceProgress, EventSourceTask, ParseResult,
};
use crate::shared::client::DnsResolver;
use crate::shared::http::framing::FrameLimits;
use crate::shared::http::timeout::TimeoutCalculator;
use crate::shared::http::{SendSafeBody, SimpleHeader, SimpleMethod, TryClone};
use foundation_context::Ctx;
use foundation_core::retries::{ExponentialBackoffDecider, RetryDecider, RetryState};
use foundation_core::valtron::{TaskIterator, TaskSpread, TaskStatus};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tracing::{debug, error, info, instrument, trace, warn};

/// Configuration for reconnecting SSE client.
pub struct ReconnectingConfig {
    url: String,
    method: SimpleMethod,
    headers: Vec<(SimpleHeader, String)>,
    body: Option<SendSafeBody>,
    max_retries: u32,
    server_retry: Option<Duration>,
    max_reconnect_duration: Option<Duration>,
    timeout_calculator: TimeoutCalculator,
    frame_limits: FrameLimits,
    max_body_size: Option<u64>,
}

impl ReconnectingConfig {
    fn new(url: String) -> Self {
        Self {
            url,
            method: SimpleMethod::GET,
            headers: Vec::new(),
            body: None,
            max_retries: 5,
            server_retry: None,
            max_reconnect_duration: None,
            timeout_calculator: TimeoutCalculator::default(),
            frame_limits: FrameLimits::default(),
            max_body_size: None,
        }
    }
}

/// Progress state for reconnecting SSE task.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReconnectingProgress {
    /// Initial connection or reconnection in progress.
    Connecting,
    /// Reading events from active stream.
    Reading,
    /// Waiting for backoff before reconnection.
    Reconnecting,
    /// A deterministic failure ended the stream. The task returns `None` on the
    /// next poll.
    Failed(EventSourceFailure),
}

enum ReconnectingState<R: DnsResolver + Send + 'static> {
    /// Initial state — inner task not yet created, config being built.
    Init,
    /// Active connection with inner task.
    Connected(Box<EventSourceTask<R>>),
    /// Backoff wait before reconnection.
    Waiting(Duration),
    /// Creating new connection after backoff.
    Reconnecting,
    /// Max retries exhausted or unrecoverable error.
    Exhausted,
}

/// [`ReconnectingEventSourceTask`] wraps [`EventSourceTask`] with automatic
/// reconnection using exponential backoff.
///
/// WHY: SSE connections are long-lived and can drop. Automatic reconnection
/// with Last-Event-ID resume is required by the W3C SSE specification.
///
/// WHAT: [`TaskIterator`] that transparently reconnects on connection loss,
/// preserving Last-Event-ID across reconnections.
pub struct ReconnectingEventSourceTask<R: DnsResolver + Clone + Send + 'static> {
    state: Option<ReconnectingState<R>>,
    config: ReconnectingConfig,
    resolver: R,
    last_event_id: Option<String>,
    retry_state: RetryState,
    backoff: ExponentialBackoffDecider,
    start_time: Option<Instant>, // Track when first connection started
    /// Set when the consumer drops its handle (issue #1345).
    cancel: Option<Arc<AtomicBool>>,
    /// Shared with the inner task so the guard can shut the socket down.
    connection_slot: Option<Arc<Mutex<Option<crate::http::HttpClientConnection>>>>,
}

impl<R> ReconnectingEventSourceTask<R>
where
    R: DnsResolver + Clone + Send + 'static,
{
    /// Create a reconnecting SSE task.
    ///
    /// # Errors
    ///
    /// Returns [`super::EventSourceError`] if the URL is invalid.
    #[instrument(skip(resolver, url), err)]
    pub fn connect(
        resolver: R,
        url: impl Into<String>,
    ) -> Result<Self, crate::event_source::EventSourceError> {
        let url_str = url.into();
        info!(url = %url_str, "Creating reconnecting SSE client");

        // Validate URL upfront (same as EventSourceTask)
        let uri = foundation_core::url::Uri::parse(&url_str).map_err(|e| {
            error!(url = %url_str, error = ?e, "Failed to parse URL");
            crate::event_source::EventSourceError::InvalidUrl(format!(
                "Failed to parse URL: {url_str} - {e:?}"
            ))
        })?;

        if !uri.scheme().is_http() && !uri.scheme().is_https() {
            return Err(crate::event_source::EventSourceError::InvalidUrl(format!(
                "Unsupported scheme: {}. Only http:// and https:// are supported.",
                uri.scheme()
            )));
        }

        debug!(scheme = ?uri.scheme(), host = ?uri.host_str(), "URL validated");

        let config = ReconnectingConfig::new(url_str);

        info!("Reconnecting SSE client created");

        Ok(Self {
            state: Some(ReconnectingState::Init),
            config,
            resolver,
            last_event_id: None,
            retry_state: RetryState::new(0, 5, None),
            backoff: ExponentialBackoffDecider::from_duration(
                Duration::from_secs(1),
                Some(Duration::from_secs(30)),
            ),
            start_time: None,
            cancel: None,
            connection_slot: None,
        })
    }

    /// Register the consumer's cancellation token and connection slot.
    #[must_use]
    pub fn with_cancel(
        mut self,
        cancel: Arc<AtomicBool>,
        connection_slot: Arc<Mutex<Option<crate::http::HttpClientConnection>>>,
    ) -> Self {
        self.cancel = Some(cancel);
        self.connection_slot = Some(connection_slot);
        self
    }

    /// Set the maximum number of reconnection attempts.
    #[must_use]
    pub fn with_max_retries(mut self, max_retries: u32) -> Self {
        debug!(max_retries, "Setting max retries");
        self.config.max_retries = max_retries;
        self.retry_state = RetryState::new(0, max_retries, None);
        self
    }

    /// Set the maximum duration for reconnection attempts.
    ///
    /// WHY: Long-running SSE clients should give up after a certain total duration
    /// to avoid infinite reconnection loops in production systems.
    /// WHAT: Returns Self with `max_reconnect_duration` configured.
    ///
    /// # Parameters
    ///
    /// * `duration` - Total duration allowed for reconnection attempts
    #[must_use]
    pub fn with_max_reconnect_duration(mut self, duration: Duration) -> Self {
        debug!(duration_secs = ?duration.as_secs(), "Setting max reconnect duration");
        self.config.max_reconnect_duration = Some(duration);
        self
    }

    /// Set a custom backoff decider.
    #[must_use]
    pub fn with_backoff(mut self, backoff: ExponentialBackoffDecider) -> Self {
        debug!("Setting custom backoff decider");
        self.backoff = backoff;
        self
    }

    /// Set the timeout calculator for dynamic timeout configuration.
    ///
    /// WHY: SSE connections need configurable timeouts for idle detection and reconnection.
    /// The `TimeoutCalculator` provides dynamic timeout calculation based on context.
    /// WHAT: Returns Self with `timeout_calculator` configured.
    #[must_use]
    pub fn with_timeout_calculator(mut self, calculator: TimeoutCalculator) -> Self {
        debug!("Setting timeout calculator");
        self.config.timeout_calculator = calculator;
        self
    }

    /// Cap the frames and the response body on every (re)connection.
    ///
    /// See [`crate::shared::client::ClientConfig::frame_limits`] and
    /// [`crate::shared::client::ClientConfig::max_body_size`].
    #[must_use]
    pub fn with_frame_limits(mut self, limits: FrameLimits) -> Self {
        self.config.frame_limits = limits;
        self
    }

    /// Cap the whole response body at `max_body_size` bytes; `None` removes the
    /// cap.
    #[must_use]
    pub fn with_max_body_size(mut self, max_body_size: Option<u64>) -> Self {
        self.config.max_body_size = max_body_size;
        self
    }

    /// Add a custom header (applied to all connections including reconnections).
    #[must_use]
    pub fn with_header(mut self, name: SimpleHeader, value: impl Into<String>) -> Self {
        debug!("Adding custom header");
        self.config.headers.push((name, value.into()));
        self
    }

    /// Set initial Last-Event-ID for resuming from a known position.
    #[must_use]
    pub fn with_last_event_id(mut self, last_event_id: impl Into<String>) -> Self {
        let id_string = last_event_id.into();
        debug!(last_event_id = %id_string, "Setting initial Last-Event-ID");
        self.last_event_id = Some(id_string);
        self
    }

    /// Set the request body, replayed on every connection attempt.
    ///
    /// WHY: Some SSE endpoints (e.g. `OpenAI` chat completions) require POST with a JSON body.
    /// WHAT: Returns Self with the body applied to each inner task, including
    /// reconnections — the method stays POST, so a reconnect without the body
    /// would be a malformed request the vendor rejects with 400.
    /// Non-replayable (iterator) bodies still apply only to the first connection.
    #[must_use]
    pub fn with_body(mut self, body: SendSafeBody) -> Self {
        debug!("Setting request body");
        self.config.body = Some(body);
        self.config.method = SimpleMethod::POST;
        self
    }

    /// Create a new inner [`EventSourceTask`] for (re)connection.
    ///
    /// NOTE: A replayable body (`Text`/`Bytes`) is cloned onto every connection,
    /// matching the preserved POST method. Single-shot iterator bodies cannot be
    /// replayed and so apply only to the first connection.
    fn create_inner_task(&mut self) -> Option<EventSourceTask<R>> {
        let mut task = EventSourceTask::connect(self.resolver.clone(), &self.config.url).ok()?;
        if let (Some(cancel), Some(slot)) = (&self.cancel, &self.connection_slot) {
            task = task.with_cancel(Arc::clone(cancel), Arc::clone(slot));
        }

        // Apply method (preserved across reconnections)
        task = task.with_method(self.config.method.clone());

        // Apply headers (reapplied on reconnect)
        for (name, value) in &self.config.headers {
            task = task.with_header(name.clone(), value);
        }

        // Replay the body on EVERY connection attempt, not just the first.
        //
        // The WHATWG `EventSource` reconnect is a bodyless GET, which is where
        // "first connection only" came from. But this task also drives POST SSE
        // endpoints (OpenAI/OpenRouter chat completions — see `with_body`), and
        // those need their JSON body on every attempt. Dropping it while
        // `with_method` faithfully preserves POST produces a bodyless POST, which
        // the vendor answers with 400 "JSON parsing failed"; that is then counted
        // as a connection error and retried, so every attempt burns the same way
        // and the stream dies with "max retries exhausted".
        //
        // `SendSafeBody::try_clone` decides what is replayable: owned payloads
        // copy, single-shot streams refuse. A refused body keeps the original
        // take-semantics — it applies to the first connection and no other,
        // because handing out a second handle to a spent stream would send an
        // empty body rather than the intended one.
        let body = match self.config.body.as_ref() {
            Some(body) => match body.try_clone() {
                Ok(replayable) => Some(replayable),
                Err(err) => {
                    debug!(%err, "body cannot be replayed; applying to this connection only");
                    self.config.body.take()
                }
            },
            None => None,
        };
        if let Some(body) = body {
            task = task.with_body(body);
        }

        // Apply Last-Event-ID if tracked (reapplied on reconnect)
        if let Some(ref last_id) = self.last_event_id {
            task = task.with_last_event_id(last_id);
        }

        // Apply timeout calculator for dynamic timeouts
        task = task.with_timeout_calculator(self.config.timeout_calculator.clone());
        task = task.with_frame_limits(self.config.frame_limits);
        task = task.with_max_body_size(self.config.max_body_size);

        Some(task)
    }

    /// Track the last event ID from a received `ParseResult`.
    fn track_event_id(&mut self, parse_result: &ParseResult) {
        if let Some(ref id) = parse_result.last_known_id {
            debug!(last_event_id = %id, "Tracking event ID");
            self.last_event_id = Some(id.clone());
        }

        // Also check the event itself for retry field
        if let Event::Message {
            retry: Some(ms), ..
        } = &parse_result.event
        {
            trace!(retry_ms = ms, "Server sent retry field");
            self.config.server_retry = Some(Duration::from_millis(*ms));
        }
    }
}

impl<R> TaskIterator for ReconnectingEventSourceTask<R>
where
    R: DnsResolver + Clone + Send + 'static,
{
    type Ready = ParseResult;
    type Pending = ReconnectingProgress;

    // Long by design: one match over every reconnect/parse state.
    #[allow(clippy::too_many_lines)]
    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        if self
            .cancel
            .as_ref()
            .is_some_and(|token| token.load(Ordering::SeqCst))
        {
            self.state = Some(ReconnectingState::Exhausted);
            return None;
        }

        // The reconnect budget starts at the first poll and runs on the engine
        // clock, so a simulated clock controls it.
        let now = ctx.clock().now();
        let state = self.state.take()?;

        match state {
            ReconnectingState::Init => {
                debug!(url = %self.config.url, "Creating initial SSE connection");
                if let Some(inner) = self.create_inner_task() {
                    self.state = Some(ReconnectingState::Connected(Box::new(inner)));
                    Some(TaskStatus::Pending(ReconnectingProgress::Connecting))
                } else {
                    error!("Failed to create initial inner task");
                    self.state = Some(ReconnectingState::Exhausted);
                    None
                }
            }

            ReconnectingState::Connected(mut inner) => {
                trace!(state = "Connected", "Forwarding from inner task");

                match inner.next_status(ctx) {
                    Some(TaskStatus::Ready(parse_result)) => {
                        trace!("Event received from inner task");
                        self.track_event_id(&parse_result);
                        // Reset retry state on successful event
                        self.retry_state = RetryState::new(0, self.config.max_retries, None);
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Ready(parse_result))
                    }
                    Some(TaskStatus::Pending(progress)) => {
                        let mapped = match progress {
                            EventSourceProgress::Connecting => ReconnectingProgress::Connecting,
                            EventSourceProgress::Reading => ReconnectingProgress::Reading,
                            EventSourceProgress::Failed(failure) => {
                                // A non-success status or an exceeded cap gives
                                // the same answer on every attempt. Forward the
                                // typed failure once and stop: a retry would
                                // hide it behind the reconnect loop.
                                self.state = Some(ReconnectingState::Exhausted);
                                return Some(TaskStatus::Pending(ReconnectingProgress::Failed(
                                    failure,
                                )));
                            }
                        };
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Pending(mapped))
                    }
                    Some(TaskStatus::Delayed(d)) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Delayed(d))
                    }
                    Some(TaskStatus::Spawn(s)) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Spawn(s))
                    }
                    Some(TaskStatus::Init) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Init)
                    }
                    Some(TaskStatus::Ignore) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Ignore)
                    }
                    Some(TaskStatus::Wait) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Wait)
                    }
                    Some(TaskStatus::Depends(signal)) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        Some(TaskStatus::Depends(signal))
                    }
                    Some(TaskStatus::Spread(items)) => {
                        self.state = Some(ReconnectingState::Connected(inner));
                        let mapped: Vec<TaskSpread<ParseResult, ReconnectingProgress>> = items
                            .into_iter()
                            .map(|item| match item {
                                TaskSpread::Ready(v) => TaskSpread::Ready(v),
                                TaskSpread::Pending(p) => TaskSpread::Pending(match p {
                                    EventSourceProgress::Connecting => {
                                        ReconnectingProgress::Connecting
                                    }
                                    EventSourceProgress::Reading => ReconnectingProgress::Reading,
                                    EventSourceProgress::Failed(failure) => {
                                        ReconnectingProgress::Failed(failure)
                                    }
                                }),
                            })
                            .collect();
                        Some(TaskStatus::Spread(mapped))
                    }
                    None => {
                        // Check why the inner task closed
                        let close_reason = inner.close_reason();
                        debug!(reason = ?close_reason, "Inner task closed");

                        if let Some(crate::event_source::EventSourceCloseReason::Eof) = close_reason
                        {
                            // Legitimate EOF - server closed connection normally
                            // Don't retry, just exhaust
                            info!("Server closed connection (EOF), not reconnecting");
                            self.state = Some(ReconnectingState::Exhausted);
                            None
                        } else if matches!(
                            close_reason,
                            Some(
                                crate::event_source::EventSourceCloseReason::HttpStatus(_)
                                    | crate::event_source::EventSourceCloseReason::FrameTooLarge
                            )
                        ) {
                            // A deterministic protocol failure: the same request
                            // gets the same answer. Do not burn the retry budget.
                            info!("SSE stream ended with a protocol failure, not reconnecting");
                            self.state = Some(ReconnectingState::Exhausted);
                            None
                        } else {
                            // Error (ParseError, IdleTimeout, ConnectionError) or unknown - attempt reconnection
                            warn!(reason = ?close_reason, "Inner task closed with error, attempting reconnection");

                            // Check max reconnect duration first
                            if let Some(max_duration) = self.config.max_reconnect_duration {
                                let start = *self.start_time.get_or_insert(now);
                                if now.saturating_duration_since(start) > max_duration {
                                    error!(
                                        elapsed_secs = ?now.saturating_duration_since(start).as_secs(),
                                        max_secs = ?max_duration.as_secs(),
                                        "Max reconnect duration exceeded"
                                    );
                                    // Max duration exceeded - exhaust
                                    self.state = Some(ReconnectingState::Exhausted);
                                    return None;
                                }
                            }

                            // Use server retry duration if set, otherwise use backoff
                            let next_state = self.backoff.decide(self.retry_state.clone());

                            if let Some(next_retry) = next_state {
                                let wait = self.config.server_retry.unwrap_or_else(|| {
                                    next_retry.wait.unwrap_or(Duration::from_secs(1))
                                });
                                self.retry_state = next_retry;
                                self.state = Some(ReconnectingState::Waiting(wait));
                                Some(TaskStatus::Pending(ReconnectingProgress::Reconnecting))
                            } else {
                                error!(
                                    attempt = self.retry_state.attempt,
                                    max_retries = self.config.max_retries,
                                    "Max retries exhausted"
                                );
                                // Max retries exhausted
                                self.state = Some(ReconnectingState::Exhausted);
                                None
                            }
                        }
                    }
                }
            }

            ReconnectingState::Waiting(duration) => {
                debug!(state = "Waiting", backoff_ms = ?duration.as_millis(), "Backoff delay");
                // Signal backoff delay to executor, then transition to Reconnecting
                self.state = Some(ReconnectingState::Reconnecting);
                Some(TaskStatus::Delayed(duration))
            }

            ReconnectingState::Reconnecting => {
                info!(
                    last_event_id = ?self.last_event_id,
                    attempt = self.retry_state.attempt,
                    "Reconnecting with Last-Event-ID"
                );
                // Create new inner task
                if let Some(inner) = self.create_inner_task() {
                    self.state = Some(ReconnectingState::Connected(Box::new(inner)));
                    // Tell the consumer the stream starts again. A server that
                    // ignores `Last-Event-ID` replays the response from the
                    // start, so a consumer that accumulates (text, tool-call
                    // arguments) must discard what it holds, or the replay is
                    // appended to it.
                    Some(TaskStatus::Ready(ParseResult::new(
                        Event::Reconnect,
                        self.last_event_id.clone(),
                    )))
                } else {
                    error!("Failed to create inner task");
                    // Failed to create task — exhaust
                    self.state = Some(ReconnectingState::Exhausted);
                    None
                }
            }

            ReconnectingState::Exhausted => {
                trace!(state = "Exhausted", "Task exhausted");
                None
            }
        }
    }
}
