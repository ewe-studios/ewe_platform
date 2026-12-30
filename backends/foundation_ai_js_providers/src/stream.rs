//! Async execution stream and Valtron `ModelStreamBox` bridge.
//!
//! `JsExecutionStream` delivers ordered `StreamEvent` items, triggers automatic
//! cancellation when dropped before completion, and converts cleanly into
//! `JsModelStream` for `foundation_ai::types::ModelStreamBox`.

use std::future::poll_fn;
use std::sync::Arc;
use std::task::Poll;

use foundation_ai::types::{
    CostStatus, ExecutionHint, Messages, ModelId, ModelOutput, ModelProviders, ModelState,
    ModelStreamBox, StopReason, TextContent, ToolArguments, UsageCosting, UsageReport,
};
use foundation_context::env::{CounterSource, IdSource};
use foundation_context::Ctx;
use foundation_core::valtron::{SendWakeCallback, Stream, WakeResult, WakeableStream};

use crate::error::StructuredError;
use crate::state::{
    DiagnosticLog, ExecutionChannel, ExecutionState, ResourceSnapshot, StreamEvent,
    StreamEventPayload, TryPopOutcome,
};

/// Consumer handle for one isolated JavaScript (JS) provider execution.
///
/// Dropping the stream while the execution is active cancels execution and
/// triggers immediate resource teardown.
pub struct JsExecutionStream {
    channel: Arc<ExecutionChannel>,
    ctx: Ctx,
    cancel_on_drop: bool,
}

impl std::fmt::Debug for JsExecutionStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("JsExecutionStream")
            .field("channel", &self.channel)
            .field("cancel_on_drop", &self.cancel_on_drop)
            .finish_non_exhaustive()
    }
}

impl JsExecutionStream {
    /// Creates a new consumer stream over an active `ExecutionChannel`.
    #[must_use]
    pub fn new(channel: Arc<ExecutionChannel>, ctx: Ctx) -> Self {
        Self {
            channel,
            ctx,
            cancel_on_drop: true,
        }
    }

    /// Awaits the next ordered stream event, terminal error, or end of stream.
    #[tracing::instrument(skip(self))]
    pub async fn next_event(&mut self) -> Option<Result<StreamEvent, StructuredError>> {
        poll_fn(|cx| match self.channel.try_pop_for_consumer() {
            TryPopOutcome::Event(event) => Poll::Ready(Some(Ok(event))),
            TryPopOutcome::Error(err) => Poll::Ready(Some(Err(err))),
            TryPopOutcome::Ended => Poll::Ready(None),
            TryPopOutcome::Pending => {
                self.channel.register_consumer_waker(cx.waker().clone());
                match self.channel.try_pop_for_consumer() {
                    TryPopOutcome::Event(event) => Poll::Ready(Some(Ok(event))),
                    TryPopOutcome::Error(err) => Poll::Ready(Some(Err(err))),
                    TryPopOutcome::Ended => Poll::Ready(None),
                    TryPopOutcome::Pending => Poll::Pending,
                }
            }
        })
        .await
    }

    /// Attempts to read the next item without waiting.
    #[must_use]
    pub fn try_next_event(&mut self) -> TryPopOutcome {
        self.channel.try_pop_for_consumer()
    }

    /// Cancels the execution immediately and drops unread buffered events.
    ///
    /// Idempotent when the execution already reached a terminal state.
    pub fn cancel(&self) {
        let _ = self.channel.commit_cancel("execution cancelled by caller");
    }

    /// Returns the current atomic `ExecutionState`.
    #[must_use]
    pub fn state(&self) -> ExecutionState {
        self.channel.state()
    }

    /// Returns the unforgeable per-execution stream handle token.
    #[must_use]
    pub fn execution_token(&self) -> &str {
        self.channel.execution_token()
    }

    /// Returns a cloned snapshot of captured redacted diagnostic logs.
    #[must_use]
    pub fn diagnostic_log(&self) -> DiagnosticLog {
        self.channel.diagnostic_log()
    }

    /// Returns the current `ResourceSnapshot` for leak verification.
    #[must_use]
    pub fn resource_snapshot(&self) -> ResourceSnapshot {
        self.channel.resource_snapshot()
    }

    /// Returns the shared `ExecutionChannel` reference for runtime integration.
    #[must_use]
    pub fn channel(&self) -> &Arc<ExecutionChannel> {
        &self.channel
    }

    /// Converts this stream into a Valtron `WakeableStream` yielding `foundation_ai` messages.
    #[must_use]
    pub fn into_model_stream(
        mut self,
        model_id: ModelId,
        provider: ModelProviders,
    ) -> JsModelStream {
        // Transfer drop-cancellation ownership to JsModelStream without cancelling on conversion.
        self.cancel_on_drop = false;
        let ids: Arc<dyn IdSource> = self.ctx.env().map_or_else(
            || Arc::new(CounterSource::new(0)) as Arc<dyn IdSource>,
            |env| env.ids(),
        );
        JsModelStream {
            channel: Arc::clone(&self.channel),
            ctx: self.ctx.clone(),
            ids,
            model_id,
            provider,
            last_usage: UsageReport {
                input: 0.0,
                output: 0.0,
                cache_read: 0.0,
                cache_write: 0.0,
                total_tokens: 0.0,
                cost: UsageCosting::zero(CostStatus::Unknown),
            },
            ended: false,
        }
    }

    /// Converts this stream directly into a `foundation_ai::types::ModelStreamBox`.
    #[must_use]
    pub fn into_model_stream_box(
        self,
        model_id: ModelId,
        provider: ModelProviders,
    ) -> ModelStreamBox {
        Box::new(self.into_model_stream(model_id, provider))
    }
}

impl Drop for JsExecutionStream {
    fn drop(&mut self) {
        if self.cancel_on_drop && !self.channel.state().is_terminal() {
            tracing::debug!("stream consumer dropped before completion; cancelling execution");
            let _ = self
                .channel
                .commit_cancel("execution cancelled because stream consumer dropped");
        }
    }
}

/// Valtron `WakeableStream` adapter bridging `JsExecutionStream` to `foundation_ai::ModelStreamBox`.
pub struct JsModelStream {
    channel: Arc<ExecutionChannel>,
    ctx: Ctx,
    ids: Arc<dyn IdSource>,
    model_id: ModelId,
    provider: ModelProviders,
    last_usage: UsageReport,
    ended: bool,
}

impl Drop for JsModelStream {
    fn drop(&mut self) {
        if !self.channel.state().is_terminal() {
            let _ = self
                .channel
                .commit_cancel("model stream consumer dropped before completion");
        }
    }
}

impl JsModelStream {
    #[allow(clippy::cast_precision_loss)]
    fn make_assistant_message(&self, content: ModelOutput, stop_reason: StopReason) -> Messages {
        let id = self.ids.next_id();
        let timestamp = self.ctx.clock().wall_now();
        Messages::Assistant {
            id,
            model: self.model_id.clone(),
            timestamp,
            usage: self.last_usage.clone(),
            content,
            stop_reason,
            provider: self.provider.clone(),
            error_detail: None,
            signature: None,
            metadata: None,
        }
    }
}

impl Iterator for JsModelStream {
    type Item = Stream<Messages, ModelState>;

    #[allow(clippy::cast_precision_loss)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.ended {
            return None;
        }
        match self.channel.try_pop_for_consumer() {
            TryPopOutcome::Event(event) => match event.payload {
                StreamEventPayload::TextChunk { text } => {
                    let message = self.make_assistant_message(
                        ModelOutput::Text(TextContent {
                            content: text,
                            signature: None,
                        }),
                        StopReason::Stop,
                    );
                    Some(Stream::Next(message))
                }
                StreamEventPayload::ToolCall {
                    id,
                    name,
                    arguments,
                } => {
                    let parsed_args: Option<ToolArguments> =
                        serde_json::from_str::<serde_json::Value>(&arguments)
                            .ok()
                            .and_then(|v| v.as_object().cloned());
                    let message = self.make_assistant_message(
                        ModelOutput::ToolCall {
                            id,
                            name,
                            arguments: parsed_args,
                            signature: None,
                            depends_on: Vec::new(),
                            execution_hint: ExecutionHint::Unspecified,
                        },
                        StopReason::ToolUse,
                    );
                    Some(Stream::Next(message))
                }
                StreamEventPayload::UsageUpdate {
                    input_tokens,
                    output_tokens,
                    total_tokens,
                } => {
                    self.last_usage = UsageReport {
                        input: input_tokens as f64,
                        output: output_tokens as f64,
                        cache_read: 0.0,
                        cache_write: 0.0,
                        total_tokens: total_tokens as f64,
                        cost: UsageCosting::zero(CostStatus::Unknown),
                    };
                    Some(Stream::Pending(ModelState::GeneratingTokens(Some(
                        self.last_usage.clone(),
                    ))))
                }
                StreamEventPayload::Completion { stop_reason } => {
                    let _ = StopReason::from(stop_reason);
                    Some(Stream::Pending(ModelState::Finished))
                }
            },
            TryPopOutcome::Error(err) => {
                self.ended = true;
                Some(Stream::Pending(ModelState::Error(err.to_string())))
            }
            TryPopOutcome::Pending => Some(Stream::Wait),
            TryPopOutcome::Ended => {
                self.ended = true;
                None
            }
        }
    }
}

impl WakeableStream for JsModelStream {
    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        self.channel.register_valtron_wake(cb);
        WakeResult::Successful
    }
}
