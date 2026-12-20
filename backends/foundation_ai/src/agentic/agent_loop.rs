//! `AgentLoop` — the orchestrator state machine (F19).
//!
//! WHY: Everything else in the agentic layer is a component; nothing runs a
//! *turn*. The loop sequences: context assembly → model generate/stream →
//! tool execution → output processing → follow-up continuation, all as a
//! non-blocking valtron `TaskIterator`.
//!
//! WHAT: `AgentLoop` implements `TaskIterator` with
//! `Ready = SessionRecord`, `Pending = AgentProgress`. The inner loop handles
//! tool calls + steering; the outer loop handles follow-up messages.
//!
//! HOW: State machine transitions drive components (F12 router, F11 tools,
//! F16 context, F15 memory, F17 loop detection, F02 circuit breaker). The
//! loop orchestrates — it owns no logic beyond sequencing.

use core::future::Future;
use core::pin::Pin;
use std::mem;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

use foundation_compact::Instant;
use foundation_context::env::EnvError;
use foundation_context::Ctx;
use foundation_core::valtron::{
    drive_iterator, park_on, share_readiness, AnyReadiness, CancelOutcome, CancellableFutureTask,
    DrivenTaskIterator, EventReadiness, EventReadinessPtr, FutureTask, ReadinessWaker, Stream,
    StreamSpread, TaskIterator, TaskSpread, TaskStatus,
};
use foundation_db::traits::DocumentStore;
use foundation_db::{StorageError, StorageResult};

use crate::agentic::access::{AllowAllAccess, SessionAccessProvider};
use crate::agentic::context::{AgentContext, ContextProvider};
use crate::agentic::errors::{AgentAction, AgenticError, CircuitBreaker, ErrorPolicy, UserId};
use crate::agentic::loop_detection::{
    is_vacuous_answer, Escalation, LoopDetection, LoopDetector, LoopDetectorConfig,
};
use crate::agentic::memory::{MemoryAction, MemoryHierarchy};
use crate::agentic::memory_store::MemoryStore;
use crate::agentic::message_api::MessageApi;
use crate::agentic::progress::{lift_model_item, AgentProgress, MemoryKind};
use crate::agentic::steering::SteeringQueues;
use crate::agentic::token_ledger::TokenLedger;
use crate::agentic::tool_impl::{ToolCallManager, ToolCallRequest, ToolCallResult, ToolError};
use crate::types::{
    MessageRole, Messages, ModelId, ModelInteraction, ModelOutput, ModelParams, SessionId,
    SessionRecord, StopReason, TextBasedFormatter, TextContent, ToolFormatter, UserModelContent,
};

// ---------------------------------------------------------------------------
// ModelSelection

/// The models a session runs on — the single place they are set.
///
/// WHY: models used to live both on the builder and in `AgentConfig`, and
/// an `AgentConfig::default()` silently carried an empty model name. Keeping
/// them in one value, filled by the builder, means a session either has a
/// primary model or fails to build.
///
/// WHAT: the primary model, the circuit-breaker fallbacks (tried in order),
/// and an optional model for memory generation.
///
/// HOW: `AgentSessionBuilder::build` assembles it from `with_model`,
/// `with_fallback_models` and `with_memory_model`; `AgentLoop::new` takes it
/// next to `AgentConfig`. Custom loops and tests build one with
/// [`ModelSelection::new`].
#[derive(Debug, Clone, PartialEq)]
pub struct ModelSelection {
    pub primary: ModelId,
    pub fallbacks: Vec<ModelId>,
    pub memory: Option<ModelId>,
}

impl ModelSelection {
    /// A selection with only a primary model.
    #[must_use]
    pub fn new(primary: impl Into<ModelId>) -> Self {
        Self {
            primary: primary.into(),
            fallbacks: Vec::new(),
            memory: None,
        }
    }

    /// Set the circuit-breaker fallbacks, in order.
    #[must_use]
    pub fn with_fallbacks<I>(mut self, models: I) -> Self
    where
        I: IntoIterator,
        I::Item: Into<ModelId>,
    {
        self.fallbacks = models.into_iter().map(Into::into).collect();
        self
    }

    /// Set the model used for memory generation.
    #[must_use]
    pub fn with_memory(mut self, model: impl Into<ModelId>) -> Self {
        self.memory = Some(model.into());
        self
    }
}

// ---------------------------------------------------------------------------
// AgentConfig

/// Tunable knobs for `AgentLoop` behaviour.
///
/// WHY: Hard-coding iteration caps, budget thresholds, and model fallback
/// lists inside the loop would force recompilation on every tuning change.
/// Externalising them lets callers (CLI, server, tests) vary policy without
/// touching orchestration logic.
///
/// WHAT: Flat bag of limits and thresholds — inner/outer iteration caps,
/// circuit-breaker threshold, context-pressure ratio, and base
/// `ModelParams`. All fields have sensible defaults via `Default`. The
/// models are not here: they live in [`ModelSelection`], which the session
/// builder fills from `with_model` / `with_fallback_models` /
/// `with_memory_model`.
///
/// HOW: Passed to `AgentLoop::new`; the loop reads fields at each state
/// transition. Thresholds gate the context-pressure and
/// preflight-compression layers.
#[derive(Debug, Clone)]
pub struct AgentConfig {
    pub max_inner_iterations: usize,
    pub max_outer_iterations: usize,
    pub circuit_breaker_threshold: u32,
    pub preflight_compression_threshold: f32,
    pub context_pressure_threshold: f32,
    pub model_params: ModelParams,
}

impl Default for AgentConfig {
    fn default() -> Self {
        Self {
            max_inner_iterations: 25,
            max_outer_iterations: 10,
            circuit_breaker_threshold: 3,
            preflight_compression_threshold: 0.85,
            context_pressure_threshold: 0.70,
            model_params: ModelParams::default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Type aliases for complex types

/// Type alias for the driven tool-execution future used in `InnerExecuting`.
type ToolDrivenIterator = DrivenTaskIterator<
    CancellableFutureTask<
        core::pin::Pin<
            Box<dyn core::future::Future<Output = Result<ToolCallResult, ToolError>> + Send>,
        >,
    >,
>;

/// A store operation the loop awaits: context assembly or a message-log
/// flush. Polled in place by the loop's `next_status`, so a store that is
/// waiting on I/O parks the loop's task instead of blocking its thread.
type StoreFuture<T> = Pin<Box<dyn Future<Output = StorageResult<T>> + Send>>;

/// The valtron task form of a [`StoreFuture`].
pub type StoreTask<T> = FutureTask<StoreFuture<T>>;

/// What polling a [`StoreTask`] once produced.
enum StorePoll<T> {
    /// The store operation finished.
    Done(StorageResult<T>),
    /// Not yet: the loop returns [`StoreWait::status`] so the executor parks
    /// or re-polls it.
    Waiting(StoreWait),
}

/// Why a store operation is not done yet — the subset of `TaskStatus` a
/// `FutureTask` reports while pending.
enum StoreWait {
    /// Park until this readiness fires.
    Depends(EventReadinessPtr),
    /// Re-poll after this delay.
    Delayed(Duration),
    /// No progress possible right now; yield.
    Wait,
    /// Re-poll without parking.
    Ignore,
}

impl StoreWait {
    /// The loop's status for this wait.
    fn status(self) -> TaskStatus<SessionRecord, AgentProgress> {
        match self {
            Self::Depends(readiness) => TaskStatus::Depends(readiness),
            Self::Delayed(delay) => TaskStatus::Delayed(delay),
            Self::Wait => TaskStatus::Wait,
            Self::Ignore => TaskStatus::Ignore,
        }
    }
}

/// Poll a store operation once, translating the future task's status into
/// the loop's.
fn poll_store<T: Send + 'static>(task: &mut StoreTask<T>, ctx: Ctx) -> StorePoll<T> {
    match task.next_status(ctx) {
        Some(TaskStatus::Ready(result)) => StorePoll::Done(result),
        Some(TaskStatus::Depends(readiness)) => StorePoll::Waiting(StoreWait::Depends(readiness)),
        Some(TaskStatus::Delayed(delay)) => StorePoll::Waiting(StoreWait::Delayed(delay)),
        Some(TaskStatus::Wait) => StorePoll::Waiting(StoreWait::Wait),
        Some(
            TaskStatus::Init
            | TaskStatus::Ignore
            | TaskStatus::Pending(())
            | TaskStatus::Spawn(_)
            | TaskStatus::Spread(_),
        ) => StorePoll::Waiting(StoreWait::Ignore),
        // A `FutureTask` ends only after yielding its output, and the loop
        // drops each task once it is `Done`, so this is never polled again.
        None => StorePoll::Done(Err(StorageError::Generic(
            "store task polled after it finished".into(),
        ))),
    }
}

// ---------------------------------------------------------------------------
// AgentLoopState

/// The state machine driving the orchestrator.
///
/// WHY: The agent loop is a non-blocking `TaskIterator`. A flat enum encodes
/// every suspension point so `next_status` can resume exactly where it left
/// off without a call stack. Async work (model streams, tool futures, store
/// calls) is held in the state and polled from `next_status`; while it waits,
/// the loop's task parks on it rather than blocking a thread.
///
/// WHAT: Two nested loops. The *outer* loop (`OuterBoundary`) drains
/// follow-up messages; the *inner* loop (`InnerAssemble → InnerAssembling →
/// InnerGenerate → InnerToolCalls → InnerExecuting → InnerEmitResults`) runs
/// one model turn + tool execution cycle. `OutputProcessing` fires memory
/// triggers. `Flushing` writes the message log out (at the buffer's flush
/// threshold, and when the turn ends); `Ending` starts the final flush and
/// `Summarizing` emits the summary; `Done` is terminal.
///
/// HOW: Each variant carries the state needed to resume — stream handles,
/// partial results, indices. `next_status` pattern-matches the current
/// variant, does one quantum of work, and replaces `self` with the next
/// variant.
pub enum AgentLoopState {
    /// Initial setup — emit Init, transition to `OuterBoundary`.
    Initializing,
    /// Check `FollowUpQueue` for continuation; if empty, go to Ending.
    OuterBoundary,
    /// Run input processors, then start assembling the context.
    InnerAssemble,
    /// Context assembly in progress — awaits the stores (flush the message
    /// log, hydrate memory, read recent messages), then starts generation.
    InnerAssembling { task: StoreTask<AgentContext> },
    /// Model generation in progress — pump the stream step-wise.
    InnerGenerate {
        stream: crate::types::ModelStreamBox,
        collected: Vec<Messages>,
    },
    /// Tool calls extracted from the model's output.
    InnerToolCalls { calls: Vec<ToolCallRequest> },
    /// Tool execution in progress — drives `CancellableFutureTask` per call.
    InnerExecuting {
        calls: Vec<ToolCallRequest>,
        results: Vec<(ToolCallRequest, Result<ToolCallResult, ToolError>)>,
        idx: usize,
        active: Option<ToolDrivenIterator>,
        cancel_signals: Vec<Arc<AtomicBool>>,
    },
    /// Emit tool results back as records and loop back to `InnerAssemble`.
    InnerEmitResults { results: Vec<Messages>, idx: usize },
    /// Output processing — fire memory triggers, persist.
    OutputProcessing,
    /// The message buffer reached its flush threshold (or the turn is
    /// ending): await the flush, then resume `then`.
    Flushing {
        task: StoreTask<usize>,
        then: Box<AgentLoopState>,
    },
    /// Start the end of the turn: flush the message log, then summarize.
    Ending,
    /// Emit the final Summary record and end.
    Summarizing,
    /// Terminal state.
    Done,
}

impl AgentLoopState {
    /// The variant's name, for diagnostics.
    ///
    /// WHY: the state carries live stream handles, so it cannot derive `Debug`.
    /// Each `transition_*` method takes the state by value and requires one
    /// specific variant; when that expectation is violated the panic needs to
    /// say which state was actually found, or the report is just "entered
    /// unreachable code" and the caller has to reconstruct the sequence by hand.
    pub(crate) const fn variant_name(&self) -> &'static str {
        match self {
            Self::Initializing => "Initializing",
            Self::OuterBoundary => "OuterBoundary",
            Self::InnerAssemble => "InnerAssemble",
            Self::InnerAssembling { .. } => "InnerAssembling",
            Self::InnerGenerate { .. } => "InnerGenerate",
            Self::InnerToolCalls { .. } => "InnerToolCalls",
            Self::InnerExecuting { .. } => "InnerExecuting",
            Self::InnerEmitResults { .. } => "InnerEmitResults",
            Self::OutputProcessing => "OutputProcessing",
            Self::Flushing { .. } => "Flushing",
            Self::Ending => "Ending",
            Self::Summarizing => "Summarizing",
            Self::Done => "Done",
        }
    }
}

// ---------------------------------------------------------------------------
// AgentLoop

/// The agentic orchestrator — a valtron `TaskIterator` state machine.
///
/// WHY: Every other agentic component is a leaf: context assembly, memory
/// generation, tool execution, steering. Nothing sequences them into a
/// *turn*. `AgentLoop` is the single piece that drives the full cycle
/// (context → generate → tools → emit → follow-up) as a non-blocking
/// iterator the valtron executor can schedule alongside other work.
///
/// WHAT: Implements `TaskIterator<Ready = SessionRecord, Pending =
/// AgentProgress>`. The outer loop
/// drains `SteeringQueues` for follow-up messages; the inner loop runs
/// model generation, tool execution, and output processing until the model
/// stops requesting tool calls or a guard (budget, iteration cap, loop
/// detection) fires.
///
/// HOW: Owns the component instances (`ContextProvider`, `ToolCallManager`,
/// `MemoryHierarchy`, `SteeringQueues`, `TokenLedger`, `ErrorPolicy`,
/// `CircuitBreaker`, `LoopDetector`, `ProviderRouter`) and an
/// `AgentLoopState` enum. Each `next_status` call pattern-matches the
/// current state, delegates to the appropriate component, and transitions
/// to the next state. Tool futures are wrapped in `CancellableFutureTask`
/// and driven via `drive_iterator`.
pub struct AgentLoop<D, M> {
    session_id: SessionId,
    context_provider: ContextProvider<D, M>,
    tool_manager: ToolCallManager,
    tool_context: Option<Ctx>,
    queues: SteeringQueues,
    memory: MemoryHierarchy<M, D>,
    message_api: MessageApi<D>,
    ledger: TokenLedger,
    detector: LoopDetector,
    policy: ErrorPolicy,
    breaker: CircuitBreaker,
    router: crate::types::ProviderRouter,

    state: AgentLoopState,
    current_model: ModelId,
    config: AgentConfig,
    inner_iteration: usize,
    outer_iteration: usize,
    /// Text of the user message this turn is answering.
    ///
    /// Kept so a bare-number reply can be judged against what was asked — `0`
    /// answering "how many" is correct, `0` answering "hello" is not.
    last_user_prompt: String,
    message_count: u64,
    /// Who the turn runs for, and the provider that decides what they may do
    /// (tool use, spend). Defaults to `AllowAllAccess`; `AgentSession` passes
    /// its own via [`AgentLoop::with_access`].
    access: Arc<dyn SessionAccessProvider>,
    user: UserId,
}

/// The text of a whole turn, as the caller will eventually read it.
///
/// Streaming models emit one `Messages::Assistant` per token, so the turn's
/// answer only exists once the fragments are put back together. Thinking
/// content is excluded: it is the model reasoning to itself, not its answer,
/// and a turn whose only visible output is punctuation is vacuous however much
/// it thought first.
fn assembled_answer(collected: &[Messages]) -> String {
    let chunks: Vec<&str> = collected
        .iter()
        .filter_map(|message| match message {
            Messages::Assistant {
                content: ModelOutput::Text(text),
                ..
            } => Some(text.content.as_str()),
            _ => None,
        })
        .collect();
    join_text_chunks(&chunks)
}

/// Rebuild a turn's full text from its streamed text chunks.
///
/// Backends disagree on what a chunk carries: the local backends stream each
/// new piece (a delta), the HTTP backends re-send the whole text so far (a
/// snapshot). Snapshots are recognisable — every chunk extends the previous
/// one — so in that case the last chunk is the answer; otherwise the chunks
/// are concatenated.
pub(crate) fn join_text_chunks(chunks: &[&str]) -> String {
    let is_snapshots =
        chunks.len() > 1 && chunks.windows(2).all(|pair| pair[1].starts_with(pair[0]));
    if is_snapshots {
        chunks.last().map_or_default(|c| (*c).to_string())
    } else {
        chunks.concat()
    }
}

/// Collapse a turn's streamed chunks into the messages worth keeping.
///
/// Consecutive text chunks become one text message, consecutive thinking
/// chunks one thinking message (see [`join_text_chunks`]); every other output
/// (tool calls, images, embeddings) is kept as is. Each merged message takes
/// the metadata, usage and stop reason of its last chunk.
fn coalesce_turn(collected: &[Messages]) -> Vec<Messages> {
    #[derive(PartialEq)]
    enum Run {
        Text,
        Thinking,
    }

    fn flush(run: &mut Vec<&Messages>, kind: &Run, out: &mut Vec<Messages>) {
        let Some(last) = run.last().copied() else {
            return;
        };
        let Messages::Assistant {
            content: last_content,
            ..
        } = last
        else {
            return;
        };
        let pieces: Vec<&str> = run
            .iter()
            .filter_map(|message| match message {
                Messages::Assistant {
                    content: ModelOutput::Text(text),
                    ..
                } => Some(text.content.as_str()),
                Messages::Assistant {
                    content: ModelOutput::ThinkingContent { thinking, .. },
                    ..
                } => Some(thinking.as_str()),
                _ => None,
            })
            .collect();
        let joined = join_text_chunks(&pieces);
        let content = match (kind, last_content) {
            (Run::Text, ModelOutput::Text(text)) => ModelOutput::Text(TextContent {
                content: joined,
                signature: text.signature.clone(),
            }),
            (Run::Thinking, ModelOutput::ThinkingContent { signature, .. }) => {
                ModelOutput::ThinkingContent {
                    thinking: joined,
                    signature: signature.clone(),
                }
            }
            _ => last_content.clone(),
        };
        let mut merged = last.clone();
        if let Messages::Assistant { content: slot, .. } = &mut merged {
            *slot = content;
        }
        out.push(merged);
        run.clear();
    }

    let mut out = Vec::new();
    let mut run: Vec<&Messages> = Vec::new();
    let mut run_kind = Run::Text;
    for message in collected {
        let kind = match message {
            Messages::Assistant {
                content: ModelOutput::Text(_),
                ..
            } => Some(Run::Text),
            Messages::Assistant {
                content: ModelOutput::ThinkingContent { .. },
                ..
            } => Some(Run::Thinking),
            Messages::Assistant { .. } => None,
            // Only assistant output is persisted from a turn.
            _ => continue,
        };
        if let Some(kind) = kind {
            if !run.is_empty() && kind != run_kind {
                flush(&mut run, &run_kind, &mut out);
            }
            run_kind = kind;
            run.push(message);
        } else {
            flush(&mut run, &run_kind, &mut out);
            out.push(message.clone());
        }
    }
    flush(&mut run, &run_kind, &mut out);
    out
}

/// Turn text-protocol tool calls (`<ToolCall>{..}</ToolCall>`) into real
/// `ModelOutput::ToolCall`s.
///
/// WHY: local backends (llama.cpp, Candle) have no native tool calling. Their
/// prompt tells the model to emit calls in this text format, but nothing ever
/// parsed the output — the call stayed text and the tool never ran.
///
/// Leaves `collected` untouched when the turn already has native tool calls
/// or its text contains no `<ToolCall>` block. Otherwise returns the turn as
/// one assistant text message (the prose around the calls, if any) followed
/// by one assistant message per call, carrying the last chunk's metadata and
/// usage so the ledger still records the turn correctly.
fn with_text_protocol_tool_calls(
    collected: Vec<Messages>,
    ctx: &Ctx,
) -> Result<Vec<Messages>, EnvError> {
    let has_native_call = collected.iter().any(|message| {
        matches!(
            message,
            Messages::Assistant {
                content: ModelOutput::ToolCall { .. },
                ..
            }
        )
    });
    if has_native_call {
        return Ok(collected);
    }

    let text = assembled_answer(&collected);
    if !text.contains("<ToolCall>") {
        return Ok(collected);
    }

    let extracted = match TextBasedFormatter.extract_tool_calls(&text) {
        Ok(extracted) if extracted.has_tool_calls => extracted,
        Ok(_) => return Ok(collected),
        Err(err) => {
            tracing::debug!(error = ?err, "agent: could not parse text-protocol tool calls");
            return Ok(collected);
        }
    };

    let Some(Messages::Assistant {
        model,
        usage,
        provider,
        metadata,
        ..
    }) = collected
        .iter()
        .rev()
        .find(|message| matches!(message, Messages::Assistant { .. }))
        .cloned()
    else {
        return Ok(collected);
    };

    let env = ctx.require_env()?;

    let make = |content: ModelOutput, stop_reason: StopReason| Messages::Assistant {
        id: env.ids().next_id(),
        model: model.clone(),
        timestamp: ctx.clock().wall_now(),
        usage: usage.clone(),
        content,
        stop_reason,
        provider: provider.clone(),
        error_detail: None,
        signature: None,
        metadata: metadata.clone(),
    };

    let mut turn = Vec::new();
    if let Some(prose) = extracted.remaining_text {
        turn.push(make(
            ModelOutput::Text(TextContent {
                content: prose,
                signature: None,
            }),
            StopReason::Stop,
        ));
    }
    for call in extracted.calls {
        // The parser numbers calls `tool_0`, `tool_1`, … per response; give
        // each a unique id so results from different rounds can't be confused.
        let call = match call {
            ModelOutput::ToolCall {
                name,
                arguments,
                signature,
                depends_on,
                execution_hint,
                ..
            } => ModelOutput::ToolCall {
                id: env.ids().next_id().to_string(),
                name,
                arguments,
                signature,
                depends_on,
                execution_hint,
            },
            other => other,
        };
        turn.push(make(call, StopReason::ToolUse));
    }
    Ok(turn)
}

/// The nudge sent when a turn produced no usable answer.
///
/// Names the actual problem rather than reusing the loop wording — a model told
/// "you are repeating yourself" when it in fact said nothing has been given the
/// wrong correction.
fn vacuous_answer_redirect(ctx: &Ctx) -> Result<Messages, EnvError> {
    Ok(Messages::User {
        id: ctx.require_env()?.ids().next_id(),
        role: MessageRole::System,
        content: UserModelContent::Text(TextContent {
            content: "Your last reply contained no answer - only punctuation or \
                      whitespace. Answer the user's question directly, in plain \
                      words."
                .into(),
            signature: None,
        }),
        signature: None,
    })
}

/// The agent-stream failure record for a missing effect environment.
fn env_failure(error: &EnvError) -> SessionRecord {
    AgenticError::Unexpected(format!("effect environment: {error}")).into_failed_action()
}

impl<D: DocumentStore + 'static, M: MemoryStore + 'static> AgentLoop<D, M> {
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub fn new(
        session_id: SessionId,
        context_provider: ContextProvider<D, M>,
        tool_manager: ToolCallManager,
        queues: SteeringQueues,
        memory: MemoryHierarchy<M, D>,
        message_api: MessageApi<D>,
        ledger: TokenLedger,
        policy: ErrorPolicy,
        router: crate::types::ProviderRouter,
        config: AgentConfig,
        models: ModelSelection,
    ) -> Self {
        // The memory model is used by the memory hierarchy, not the loop.
        let ModelSelection {
            primary, fallbacks, ..
        } = models;
        let breaker = CircuitBreaker::new(config.circuit_breaker_threshold, fallbacks);
        let current_model = primary;
        Self {
            session_id,
            context_provider,
            tool_manager,
            tool_context: None,
            queues,
            memory,
            message_api,
            ledger,
            detector: LoopDetector::new(LoopDetectorConfig::default()),
            policy,
            breaker,
            router,
            state: AgentLoopState::Initializing,
            current_model,
            config,
            inner_iteration: 0,
            outer_iteration: 0,
            last_user_prompt: String::new(),
            message_count: 0,
            access: Arc::new(AllowAllAccess),
            user: UserId("local".into()),
        }
    }

    /// Run the loop on behalf of `user`, checking `access` before each tool
    /// call (`can_use_tool`) and generation (`can_spend`), and reporting usage
    /// after each generation (`record_usage`).
    #[must_use]
    pub fn with_access(mut self, access: Arc<dyn SessionAccessProvider>, user: UserId) -> Self {
        self.access = access;
        self.user = user;
        self
    }

    /// Keep the services installed by the session when the executor drives the loop.
    #[must_use]
    pub(crate) fn with_tool_context(mut self, context: Ctx) -> Self {
        self.tool_context = Some(context);
        self
    }

    /// Persist a user message to session history.
    ///
    /// The message reaches the model through context assembly
    /// (`message_api` -> `ContextProvider` -> `interaction.messages`), so
    /// persisting here is the whole job — an earlier `pending_user_messages`
    /// buffer duplicated it, was never drained (unbounded growth), and was read
    /// only by a debug counter, so it was removed.
    pub fn push_user_message(&mut self, msg: Messages) {
        let _ = self
            .message_api
            .append(SessionRecord::Conversation { message: msg });
    }

    /// Current state label (for diagnostics).
    #[must_use]
    pub fn state_label(&self) -> &'static str {
        match &self.state {
            AgentLoopState::Initializing => "initializing",
            AgentLoopState::OuterBoundary => "outer_boundary",
            AgentLoopState::InnerAssemble => "inner_assemble",
            AgentLoopState::InnerAssembling { .. } => "inner_assembling",
            AgentLoopState::InnerGenerate { .. } => "inner_generate",
            AgentLoopState::InnerToolCalls { .. } => "inner_tool_calls",
            AgentLoopState::InnerExecuting { .. } => "inner_executing",
            AgentLoopState::InnerEmitResults { .. } => "inner_emit_results",
            AgentLoopState::OutputProcessing => "output_processing",
            AgentLoopState::Flushing { .. } => "flushing",
            AgentLoopState::Ending => "ending",
            AgentLoopState::Summarizing => "summarizing",
            AgentLoopState::Done => "done",
        }
    }

    /// The model currently being used (may have changed via circuit breaker).
    #[must_use]
    pub fn current_model(&self) -> &ModelId {
        &self.current_model
    }

    // -----------------------------------------------------------------------
    // State transition helpers

    fn transition_outer_boundary(&mut self) -> TaskStatus<SessionRecord, AgentProgress> {
        // A hard abort requested via `AgentSession::abort` (or `steer`'s Abort
        // code) terminates the turn at this boundary. Previously the Abort code
        // existed but nothing set it and the loop never read it — a stubbed
        // cancel path (spec-60 matrix 3.5).
        if self.queues.take_abort() {
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }

        self.outer_iteration += 1;
        if self.outer_iteration > self.config.max_outer_iterations {
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }

        // Drain priority queue first.
        let priority_msgs = self.queues.drain_priority();
        if !priority_msgs.is_empty() {
            self.queues.reset_priority();
            for msg in priority_msgs {
                self.push_user_message(msg);
            }
            self.inner_iteration = 0;
            self.state = AgentLoopState::InnerAssemble;
            return TaskStatus::Pending(AgentProgress::Steering {
                source: std::borrow::Cow::Borrowed("priority_queue"),
            });
        }

        // Drain follow-up queue.
        let follow_up_msgs = self.queues.drain_follow_up();
        tracing::trace!(
            drained = follow_up_msgs.len(),
            outer_iteration = self.outer_iteration,
            "outer_boundary: drained follow_up queue"
        );
        if !follow_up_msgs.is_empty() {
            for msg in follow_up_msgs {
                if let Messages::User {
                    role: MessageRole::User,
                    content: UserModelContent::Text(ref text),
                    ..
                } = msg
                {
                    self.last_user_prompt.clone_from(&text.content);
                }
                self.push_user_message(msg);
            }
            self.inner_iteration = 0;
            self.state = AgentLoopState::InnerAssemble;
            return TaskStatus::Pending(AgentProgress::Steering {
                source: std::borrow::Cow::Borrowed("follow_up_queue"),
            });
        }

        // No more work — end the session.
        self.state = AgentLoopState::Ending;
        TaskStatus::Pending(AgentProgress::SessionEnding)
    }

    fn transition_inner_assemble(&mut self, ctx: Ctx) -> TaskStatus<SessionRecord, AgentProgress> {
        // Honor a hard abort mid-turn (before starting another generation).
        if self.queues.take_abort() {
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }

        // Check priority queue — front-inject interruption.
        if self.queues.has_priority() {
            let msgs = self.queues.drain_priority();
            self.queues.reset_priority();
            for msg in msgs {
                self.push_user_message(msg);
            }
            return TaskStatus::Pending(AgentProgress::Steering {
                source: std::borrow::Cow::Borrowed("priority_interrupt"),
            });
        }

        // Check budget exhaustion.
        if self.ledger.is_exhausted() {
            let snapshot = self.ledger.snapshot();
            self.state = AgentLoopState::Ending;
            return TaskStatus::Ready(
                AgenticError::BudgetExhausted { snapshot }.into_failed_action(),
            );
        }

        // Assemble the context from the stores (this flushes the message log
        // first, so everything appended so far is included).
        let context_provider = self.context_provider.clone();
        let assembly: StoreFuture<AgentContext> =
            Box::pin(async move { context_provider.assemble().await });
        self.state = AgentLoopState::InnerAssembling {
            task: FutureTask::new(assembly),
        };
        // Poll at once: a store that is ready (in-memory) adds no extra step.
        self.transition_inner_assembling(ctx)
    }

    fn transition_inner_assembling(
        &mut self,
        ctx: Ctx,
    ) -> TaskStatus<SessionRecord, AgentProgress> {
        let actual = self.state.variant_name();
        let AgentLoopState::InnerAssembling { task } = &mut self.state else {
            panic!("transition_inner_assembling requires AgentLoopState::InnerAssembling, found {actual}")
        };
        match poll_store(task, ctx) {
            StorePoll::Waiting(wait) => wait.status(),
            StorePoll::Done(Ok(context)) => self.generate(context),
            StorePoll::Done(Err(error)) => {
                // The model must not run on a context missing the session's
                // history; the turn fails with the store's error.
                self.state = AgentLoopState::Ending;
                TaskStatus::Ready(
                    AgenticError::MessageStore(format!(
                        "assembling the context for session {}: {error}",
                        self.session_id
                    ))
                    .into_failed_action(),
                )
            }
        }
    }

    /// Start the model generation over an assembled context.
    fn generate(&mut self, mut ctx: AgentContext) -> TaskStatus<SessionRecord, AgentProgress> {
        self.state = AgentLoopState::InnerAssemble;

        // Attempt to get the model from the router.
        let model = match self.router.get_model(&self.current_model) {
            Ok(m) => m,
            Err(e) => {
                tracing::error!("router failed to get model: {e:?}");
                let err = AgenticError::from(e);
                return self.handle_error(err);
            }
        };

        // Preflight compression: when the assembled context exceeds the
        // compression threshold of the budget, shrink it BEFORE sending — drop
        // the oldest recent messages (keeping the newest) until it fits. This is
        // the heavier counterpart to the context-pressure note (below): pressure
        // warns, compression actually reduces. The threshold field existed but
        // was never applied.
        self.apply_preflight_compression(&mut ctx);

        // Ephemeral context-pressure layer (OD-19-7).
        let system_prompt = self.apply_context_pressure(&ctx);

        // Build the model interaction. The model is offered `shed` plus the
        // tools `shed` has handed out so far — not every registered tool.
        let interaction = ModelInteraction {
            system_prompt: system_prompt.or(ctx.system_prompt),
            soul: None,
            tools_shed: self.tool_manager.offered_tools(),
            messages: ctx.messages,
            chat_template: None,
            tool_choice: None,
        };

        let params = self.config.model_params.clone();
        let effective_max = self.ledger.effective_max_tokens(&params);
        let params = ModelParams {
            max_tokens: effective_max,
            ..params
        };

        // Let the access provider veto the spend before any tokens are used.
        let requested = u64::try_from(effective_max).unwrap_or(u64::MAX);
        match self.access.can_spend(&self.user, requested) {
            Ok(true) => {}
            Ok(false) => {
                self.state = AgentLoopState::Ending;
                return TaskStatus::Ready(
                    AgenticError::Budget { limit: requested }.into_failed_action(),
                );
            }
            Err(err) => {
                self.state = AgentLoopState::Ending;
                return TaskStatus::Ready(AgenticError::Auth(err).into_failed_action());
            }
        }

        // Start streaming generation.
        tracing::trace!(
            messages = interaction.messages.len(),
            has_system = interaction.system_prompt.is_some(),
            "Sending interactions to model for generation"
        );
        match model.stream(interaction, Some(params)) {
            Ok(stream) => {
                self.state = AgentLoopState::InnerGenerate {
                    stream,
                    collected: Vec::new(),
                };
                TaskStatus::Pending(AgentProgress::Generating {
                    model: self.current_model.clone(),
                    tokens_so_far: None,
                })
            }
            Err(gen_err) => {
                let err = AgenticError::from_generation(&gen_err, None, 0);
                self.handle_error(err)
            }
        }
    }

    fn transition_inner_generate(&mut self, ctx: &Ctx) -> TaskStatus<SessionRecord, AgentProgress> {
        if self.queues.take_abort() {
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }

        // We need to take ownership of the state to pump the stream.
        let previous = mem::replace(&mut self.state, AgentLoopState::Done);
        let actual = previous.variant_name();
        let AgentLoopState::InnerGenerate {
            mut stream,
            mut collected,
        } = previous
        else {
            panic!(
                "transition_inner_generate requires AgentLoopState::InnerGenerate, found {actual}"
            )
        };

        // Pump one item from the stream.
        let item = stream.next();
        if self.queues.take_abort() {
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }
        let Some(item) = item else {
            // Stream finished — run loop detection, extract tool calls.
            self.breaker.on_success();
            let collected = match with_text_protocol_tool_calls(collected, ctx) {
                Ok(collected) => collected,
                Err(error) => return TaskStatus::Ready(env_failure(&error)),
            };
            return self.on_generation_complete(&collected, ctx);
        };

        // Check for mid-generation steering interruption (OD-19-3).
        if self.queues.has_priority() {
            self.queues.reset_priority();
            let msgs = self.queues.drain_priority();
            for msg in msgs {
                self.push_user_message(msg);
            }
            // Discard current generation, re-assemble with new priority.
            self.state = AgentLoopState::InnerAssemble;
            return TaskStatus::Pending(AgentProgress::Steering {
                source: std::borrow::Cow::Borrowed("mid_gen_priority"),
            });
        }

        let lifted = lift_model_item(item, &self.current_model);
        match lifted {
            Stream::Next(record) => {
                // Collect the message for tool-call extraction + loop detection.
                if let SessionRecord::Conversation { ref message } = record {
                    collected.push(message.clone());
                    self.message_count += 1;
                }
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                TaskStatus::Ready(record)
            }
            Stream::Pending(progress) => {
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                TaskStatus::Pending(progress)
            }
            Stream::Init | Stream::Ignore => {
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                TaskStatus::Ignore
            }
            Stream::Wait => {
                // Wait for model output or a hard abort.
                let status = match park_on(&mut *stream) {
                    TaskStatus::Depends(model) => TaskStatus::Depends(share_readiness(
                        AnyReadiness::either(model, self.queues.abort_readiness()),
                    )),
                    status => status,
                };
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                status
            }
            Stream::Delayed(delay) => {
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                if delay.is_zero() {
                    return TaskStatus::Ignore;
                }
                let abort = self.queues.abort_readiness();
                let Some(deadline) = ctx.clock().now().checked_add(delay) else {
                    return TaskStatus::Depends(abort);
                };
                let retry = share_readiness(ModelDelay {
                    ctx: Ctx::clone(ctx),
                    deadline,
                });
                TaskStatus::Depends(share_readiness(AnyReadiness::either(retry, abort)))
            }
            Stream::Spread(items) => {
                for s in &items {
                    if let StreamSpread::Done(SessionRecord::Conversation { ref message }) = s {
                        collected.push(message.clone());
                        self.message_count += 1;
                    }
                }
                self.state = AgentLoopState::InnerGenerate { stream, collected };
                // Emit every spread element; the executor fans out each one as
                // `Ready`/`Pending`. Emitting only the first would drop a failure
                // that follows partial text (spread [partial, error]).
                let spread: Vec<TaskSpread<SessionRecord, AgentProgress>> = items
                    .into_iter()
                    .map(|s| match s {
                        StreamSpread::Done(rec) => TaskSpread::Ready(rec),
                        StreamSpread::Pending(p) => TaskSpread::Pending(p),
                    })
                    .collect();
                if spread.is_empty() {
                    TaskStatus::Ignore
                } else {
                    TaskStatus::Spread(spread)
                }
            }
        }
    }

    fn on_generation_complete(
        &mut self,
        collected: &[Messages],
        ctx: &Ctx,
    ) -> TaskStatus<SessionRecord, AgentProgress> {
        let env = match ctx.require_env() {
            Ok(env) => env,
            Err(error) => return TaskStatus::Ready(env_failure(&error)),
        };
        // Run loop detection (F17) synchronously on the model outputs.
        // Check the coalesced turn, not the raw chunks: HTTP backends stream
        // snapshots (each chunk re-sends the text so far), and consecutive
        // snapshots look like a repeating answer to the loop detector.
        for msg in &coalesce_turn(collected) {
            if let Messages::Assistant { ref content, .. } = msg {
                let detection = self.detector.check(content);
                if detection != LoopDetection::NoLoop {
                    let escalation = self.detector.escalate();
                    match escalation {
                        Escalation::Redirect => {
                            // Inject a system redirect message and re-assemble.
                            let redirect = Messages::User {
                                id: env.ids().next_id(),
                                role: MessageRole::System,
                                content: UserModelContent::Text(TextContent {
                                    content: "Loop detected. Please try a different approach — \
                                              avoid repeating the same actions or responses."
                                        .into(),
                                    signature: None,
                                }),
                                signature: None,
                            };
                            self.push_user_message(redirect);
                            self.state = AgentLoopState::InnerAssemble;
                            return TaskStatus::Pending(AgentProgress::Steering {
                                source: std::borrow::Cow::Borrowed("loop_redirect"),
                            });
                        }
                        Escalation::SwitchModelOrTemperature { .. } => {
                            if let Some(fallback) = self.breaker.on_failure() {
                                self.current_model = fallback;
                            }
                            let redirect = Messages::User {
                                id: env.ids().next_id(),
                                role: MessageRole::System,
                                content: UserModelContent::Text(TextContent {
                                    content: "Loop detected after redirect. Switching approach."
                                        .into(),
                                    signature: None,
                                }),
                                signature: None,
                            };
                            self.push_user_message(redirect);
                            self.state = AgentLoopState::InnerAssemble;
                            return TaskStatus::Pending(AgentProgress::Steering {
                                source: std::borrow::Cow::Borrowed("loop_model_switch"),
                            });
                        }
                        Escalation::Terminate => {
                            // A model repeating the SAME empty answer is the
                            // vacuous case wearing a loop's clothes, and the
                            // agreed remedy there is to hand the weak answer
                            // over, not to replace it with an error. Failing
                            // here would turn `.` into "loop detected", which
                            // is strictly worse for whoever asked.
                            //
                            // A loop of substantive text still terminates —
                            // that is real token burn and stopping is the point.
                            if is_vacuous_answer(&assembled_answer(collected)) {
                                tracing::debug!(
                                    "agent: repeated empty answer, passing it \
                                     through rather than failing the turn"
                                );
                                break;
                            }

                            // redirect_count is small (bounded by max_redirects).
                            #[allow(clippy::cast_possible_truncation)]
                            let occurrences = self.detector.redirect_count() as u32;
                            let err = AgenticError::LoopDetected(
                                crate::agentic::errors::LoopDetectedInfo {
                                    kind: format!("{detection:?}"),
                                    occurrences,
                                },
                            );
                            self.state = AgentLoopState::Ending;
                            return TaskStatus::Ready(err.into_failed_action());
                        }
                    }
                }
            }
        }

        // A turn can finish having said nothing usable — a lone `.` or `,` and
        // little else. That is not a loop, but it is just as useless to the
        // caller, so it earns the same remedy: say what was wrong and let the
        // model have another go.
        //
        // Checked on the ASSEMBLED turn, not per message: a streaming model
        // emits one `Messages::Assistant` per token, and almost every single
        // token looks vacuous on its own.
        // A turn that called a tool is exempt: it legitimately produces no text,
        // and the tool result is the progress. Everything else — including a
        // turn that emitted nothing at all — is judged on its text, because an
        // empty answer is exactly as useless as a bare `.`.
        let called_a_tool = collected.iter().any(|message| {
            matches!(
                message,
                Messages::Assistant {
                    content: ModelOutput::ToolCall { .. },
                    ..
                }
            )
        });
        // Set when the ladder ran out on a vacuous answer, so the reset below
        // can tell "this turn was fine" from "this turn was junk we gave up on".
        let mut gave_up_on_a_bad_answer = false;

        if !called_a_tool {
            let answer = assembled_answer(collected);
            if self.detector.check_answer(&answer, &self.last_user_prompt) != LoopDetection::NoLoop
            {
                match self.detector.escalate() {
                    Escalation::Redirect | Escalation::SwitchModelOrTemperature { .. } => {
                        tracing::debug!(
                            answer = %answer,
                            attempt = self.detector.redirect_count(),
                            "agent: turn produced no usable answer, asking again"
                        );
                        self.push_user_message(match vacuous_answer_redirect(ctx) {
                            Ok(message) => message,
                            Err(error) => return TaskStatus::Ready(env_failure(&error)),
                        });
                        self.state = AgentLoopState::InnerAssemble;
                        // Streaming already handed the caller every token of the
                        // turn being thrown away, so tell it to drop them —
                        // otherwise the retry's answer is appended to the junk
                        // it was meant to replace.
                        return TaskStatus::Ready(SessionRecord::Retracted {
                            id: match ctx.require_env() {
                                Ok(env) => env.ids().next_id(),
                                Err(error) => return TaskStatus::Ready(env_failure(&error)),
                            },
                            reason: format!(
                                "turn produced no usable answer ({answer:?}), retrying"
                            ),
                            timestamp: ctx.clock().wall_now(),
                        });
                    }
                    // Deliberately NOT a failure. Out of retries, the best thing
                    // left is the weak answer itself — terminating would turn a
                    // poor reply into no reply, which is strictly worse for the
                    // caller. A real loop still terminates, because there the
                    // point is to stop burning tokens.
                    Escalation::Terminate => {
                        gave_up_on_a_bad_answer = true;
                        tracing::debug!(
                            answer = %answer,
                            "agent: still no usable answer after retries, passing it through"
                        );
                    }
                }
            }
        }

        // A turn that came back good earns a fresh allowance: one bad patch
        // early in a session must not leave it one hiccup from giving up hours
        // later, which is what happened when nothing ever reset this.
        //
        // Giving up on a bad answer is NOT that. Resetting there hands the next
        // outer pass a full ladder to spend on the same junk, so a model stuck
        // producing `0` burns max_redirects retries per outer iteration instead
        // of max_redirects in total. The count stands until something works.
        if !gave_up_on_a_bad_answer {
            self.detector.reset();
        }

        // Persist the accepted assistant turn to session history.
        //
        // The streaming path emits each message to the caller via
        // `Stream::Next` but never wrote it to `message_api` — only user
        // messages and tool results were persisted. So a resumed session (or
        // `message_api.recent()` on the next turn) saw the user's side of the
        // conversation but not the assistant's, silently losing multi-turn
        // context. Persist here — once per turn with the complete `collected`
        // set, NOT per `Stream::Next`, so token-streaming models do not write a
        // fragment per token. Loop redirect/terminate return above, so only an
        // accepted generation reaches this point.
        // One message per output, not per streamed chunk: a token-streaming
        // backend yields a message per token and the HTTP backends re-send the
        // text so far on every chunk, and either way persisting each chunk
        // filled the history (and the next turn's context) with fragments.
        for msg in coalesce_turn(collected) {
            let _ = self
                .message_api
                .append(SessionRecord::Conversation { message: msg });
        }

        // Record the model's reported usage into the session ledger.
        // `TokenLedger::record` existed but the loop never called it, so budget
        // tracking, usage snapshots and cost accounting stayed at zero
        // regardless of real token consumption. Streaming models report
        // CUMULATIVE usage on each token message, so record only the LAST
        // assistant message's usage (recording every one would multiply-count).
        if let Some(Messages::Assistant { usage, .. }) = collected
            .iter()
            .rev()
            .find(|m| matches!(m, Messages::Assistant { .. }))
        {
            self.ledger.record(usage);
            // Streaming usage is cumulative, so `total_tokens` of the last
            // message is this generation's total.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let tokens = usage.total_tokens.max(0.0) as u64;
            if let Err(err) = self.access.record_usage(&self.user, tokens) {
                tracing::warn!(
                    user = %self.user.0,
                    reason = %err.reason,
                    "access provider failed to record usage"
                );
            }
        }

        // Extract tool calls from assistant messages.
        let tool_calls = Self::extract_tool_calls(collected);

        if tool_calls.is_empty() {
            // No tools — go to output processing.
            self.state = AgentLoopState::OutputProcessing;
            TaskStatus::Ignore
        } else {
            let total = tool_calls.len();
            self.state = AgentLoopState::InnerToolCalls { calls: tool_calls };
            TaskStatus::Pending(AgentProgress::ExecutingTools {
                total,
                completed: 0,
            })
        }
    }

    fn extract_tool_calls(messages: &[Messages]) -> Vec<ToolCallRequest> {
        let mut calls = Vec::new();
        for msg in messages {
            if let Messages::Assistant {
                content:
                    ModelOutput::ToolCall {
                        id,
                        name,
                        arguments,
                        depends_on,
                        execution_hint,
                        ..
                    },
                ..
            } = msg
            {
                calls.push(ToolCallRequest {
                    id: id.clone(),
                    name: name.clone(),
                    arguments: arguments.clone().unwrap_or_default(),
                    depends_on: depends_on.clone(),
                    execution_hint: *execution_hint,
                });
            }
        }
        calls
    }

    fn transition_inner_tool_calls(&mut self) -> TaskStatus<SessionRecord, AgentProgress> {
        let previous = mem::replace(&mut self.state, AgentLoopState::Done);
        let actual = previous.variant_name();
        let AgentLoopState::InnerToolCalls { calls } = previous else {
            panic!(
                "transition_inner_tool_calls requires AgentLoopState::InnerToolCalls, found {actual}"
            )
        };

        // Build the workflow (topological sort by depends_on).
        let workflow = match self.tool_manager.build_workflow(&calls) {
            Ok(w) => w,
            Err(e) => {
                let err = AgenticError::ToolCall {
                    tool_name: "workflow".into(),
                    reason: e.to_string(),
                };
                self.state = AgentLoopState::OutputProcessing;
                return TaskStatus::Ready(err.into_failed_action());
            }
        };

        // Flatten the workflow stages into a flat execution order.
        let mut flat_calls = Vec::new();
        for stage in workflow.stages {
            match stage {
                crate::agentic::tool_impl::ToolCallStage::Parallel { calls: sc, .. }
                | crate::agentic::tool_impl::ToolCallStage::Sequential { calls: sc, .. } => {
                    flat_calls.extend(sc);
                }
            }
        }

        if flat_calls.is_empty() {
            self.state = AgentLoopState::OutputProcessing;
            return TaskStatus::Ignore;
        }

        self.state = AgentLoopState::InnerExecuting {
            calls: flat_calls,
            results: Vec::new(),
            idx: 0,
            active: None,
            cancel_signals: Vec::new(),
        };
        TaskStatus::Ignore
    }

    fn transition_inner_executing(
        &mut self,
        ctx: &Ctx,
    ) -> TaskStatus<SessionRecord, AgentProgress> {
        let previous = mem::replace(&mut self.state, AgentLoopState::Done);
        let actual = previous.variant_name();
        let AgentLoopState::InnerExecuting {
            calls,
            mut results,
            idx,
            mut active,
            mut cancel_signals,
        } = previous
        else {
            panic!(
                "transition_inner_executing requires AgentLoopState::InnerExecuting, found {actual}"
            )
        };
        let env = match ctx.require_env() {
            Ok(env) => env,
            Err(error) => return TaskStatus::Ready(env_failure(&error)),
        };

        if self.queues.take_abort() {
            for signal in &cancel_signals {
                signal.store(true, Ordering::Release);
            }
            self.state = AgentLoopState::Ending;
            return TaskStatus::Pending(AgentProgress::SessionEnding);
        }

        // Check for steering cancel — abort all in-flight tool futures.
        if self.queues.has_priority() {
            for sig in &cancel_signals {
                sig.store(true, Ordering::Release);
            }
            let msgs = self.queues.drain_priority();
            self.queues.reset_priority();
            for msg in msgs {
                self.push_user_message(msg);
            }
            self.state = AgentLoopState::InnerAssemble;
            return TaskStatus::Pending(AgentProgress::Steering {
                source: std::borrow::Cow::Borrowed("cancel_executing"),
            });
        }

        if idx >= calls.len() {
            // All tools executed — build result messages and emit them.
            let result_messages: Vec<Messages> = results
                .into_iter()
                .map(|(req, result)| {
                    let (content, error_detail) = match result {
                        Ok(r) => (r.content, r.error_detail),
                        Err(e) => (
                            UserModelContent::Text(TextContent {
                                content: e.to_string(),
                                signature: None,
                            }),
                            Some(e.to_string()),
                        ),
                    };
                    Messages::ToolResult {
                        id: env.ids().next_id(),
                        tool_call_id: req.id,
                        name: req.name,
                        timestamp: ctx.clock().wall_now(),
                        details: None,
                        content,
                        error_detail,
                        signature: None,
                    }
                })
                .collect();

            if result_messages.is_empty() {
                self.state = AgentLoopState::OutputProcessing;
                return TaskStatus::Ignore;
            }

            self.state = AgentLoopState::InnerEmitResults {
                results: result_messages,
                idx: 0,
            };
            return TaskStatus::Ignore;
        }

        // If no active driven iterator, start one via drive_future with CancellableFutureTask.
        if active.is_none() {
            let call = calls[idx].clone();
            let mgr = self.tool_manager.clone();
            let retry_config = mgr.retry_config(&call.name);
            // Ask the access provider before running anything. A refusal (or a
            // failing check) becomes an error result the model can read, the
            // same as any other tool failure.
            let denied = match self.access.can_use_tool(&self.user, &call.name) {
                Ok(true) => None,
                Ok(false) => Some(ToolError::Execution {
                    tool: call.name.clone(),
                    reason: format!(
                        "user '{}' is not authorized to use tool '{}'",
                        self.user.0, call.name
                    ),
                }),
                Err(err) => Some(ToolError::Execution {
                    tool: call.name.clone(),
                    reason: format!("authorization check failed: {}", err.reason),
                }),
            };
            // The model may only call `shed` and the tools `shed` has
            // returned; anything else gets an error telling it to look first.
            let refused = denied.or_else(|| mgr.check_offered(&call.name).err());
            let fut: core::pin::Pin<
                Box<dyn core::future::Future<Output = Result<ToolCallResult, ToolError>> + Send>,
            > = match refused {
                None => {
                    let tool_ctx = self
                        .tool_context
                        .as_ref()
                        .map_or_else(|| ctx.fork(), |session| session.rebase(ctx));
                    Box::pin(
                        async move { mgr.execute_with_retry(tool_ctx, &call, &retry_config).await },
                    )
                }
                Some(err) => Box::pin(async move { Err(err) }),
            };
            let signal = Arc::new(AtomicBool::new(false));
            cancel_signals.push(Arc::clone(&signal));
            let task = CancellableFutureTask::new(fut, signal);
            active = Some(drive_iterator(task, Ctx::clone(ctx)));
        }

        // Poll the driven iterator.
        let total = calls.len();
        let driven = active.as_mut().expect("just created");
        match driven.next() {
            Some(TaskStatus::Ready(Ok(result))) => {
                results.push((calls[idx].clone(), result));
                self.state = AgentLoopState::InnerExecuting {
                    calls,
                    results,
                    idx: idx + 1,
                    active: None,
                    cancel_signals,
                };
                TaskStatus::Pending(AgentProgress::ExecutingTools {
                    total,
                    completed: idx + 1,
                })
            }
            Some(TaskStatus::Ready(Err(CancelOutcome::Cancelled))) => {
                let err = ToolError::Cancelled(calls[idx].name.clone());
                results.push((calls[idx].clone(), Err(err)));
                self.state = AgentLoopState::InnerExecuting {
                    calls,
                    results,
                    idx: idx + 1,
                    active: None,
                    cancel_signals,
                };
                TaskStatus::Pending(AgentProgress::ExecutingTools {
                    total,
                    completed: idx + 1,
                })
            }
            Some(TaskStatus::Pending(())) => {
                self.state = AgentLoopState::InnerExecuting {
                    calls,
                    results,
                    idx,
                    active,
                    cancel_signals,
                };
                TaskStatus::Pending(AgentProgress::ExecutingTools {
                    total,
                    completed: idx,
                })
            }
            None => {
                // Driven iterator exhausted without Ready — treat as error.
                let err = ToolError::Execution {
                    tool: calls[idx].name.clone(),
                    reason: "future completed without result".into(),
                };
                results.push((calls[idx].clone(), Err(err)));
                self.state = AgentLoopState::InnerExecuting {
                    calls,
                    results,
                    idx: idx + 1,
                    active: None,
                    cancel_signals,
                };
                TaskStatus::Ignore
            }
            _ => {
                self.state = AgentLoopState::InnerExecuting {
                    calls,
                    results,
                    idx,
                    active,
                    cancel_signals,
                };
                TaskStatus::Ignore
            }
        }
    }

    fn transition_inner_emit_results(&mut self) -> TaskStatus<SessionRecord, AgentProgress> {
        let previous = mem::replace(&mut self.state, AgentLoopState::Done);
        let actual = previous.variant_name();
        let AgentLoopState::InnerEmitResults { results, idx } = previous else {
            panic!(
                "transition_inner_emit_results requires AgentLoopState::InnerEmitResults, found {actual}"
            )
        };

        if idx >= results.len() {
            tracing::trace!(
                "Loop index greater tan results len: idx={}, len={}",
                idx,
                results.len()
            );

            // All results emitted — loop back to InnerAssemble for the LLM
            // to process tool results (guarded by max_inner_iterations).
            self.inner_iteration += 1;
            if self.inner_iteration >= self.config.max_inner_iterations {
                tracing::trace!("Max loop iteration method");
                self.state = AgentLoopState::OutputProcessing;
                return TaskStatus::Pending(AgentProgress::SessionEnding);
            }
            self.state = AgentLoopState::InnerAssemble;
            return TaskStatus::Ignore;
        }

        let msg = results[idx].clone();
        tracing::trace!("Adding new message from model: {:?}", &msg);
        let _ = self.message_api.append(SessionRecord::Conversation {
            message: msg.clone(),
        });
        self.message_count += 1;

        self.state = AgentLoopState::InnerEmitResults {
            results,
            idx: idx + 1,
        };
        TaskStatus::Ready(SessionRecord::Conversation { message: msg })
    }

    fn transition_output_processing(&mut self) -> TaskStatus<SessionRecord, AgentProgress> {
        // Fire memory triggers (F15) — check if observation/reflection needed.
        let action = self.memory.check_triggers();
        self.state = AgentLoopState::OuterBoundary;
        match action {
            MemoryAction::GenerateObservation => {
                TaskStatus::Pending(AgentProgress::ProcessingMemory {
                    kind: MemoryKind::Observation,
                })
            }
            MemoryAction::GenerateReflection => {
                TaskStatus::Pending(AgentProgress::ProcessingMemory {
                    kind: MemoryKind::Reflection,
                })
            }
            MemoryAction::None => TaskStatus::Ignore,
        }
    }

    /// A task that flushes the message log.
    fn flush_task(&self) -> StoreTask<usize> {
        let message_api = self.message_api.clone();
        let flush: StoreFuture<usize> = Box::pin(async move { message_api.flush().await });
        FutureTask::new(flush)
    }

    /// Whether the loop may stop to flush the message log before running the
    /// current state. Not while a flush or assembly (which flushes) is
    /// already in flight, nor once the turn is ending (`Ending` flushes).
    fn can_flush_before(&self) -> bool {
        !matches!(
            self.state,
            AgentLoopState::InnerAssembling { .. }
                | AgentLoopState::Flushing { .. }
                | AgentLoopState::Ending
                | AgentLoopState::Summarizing
                | AgentLoopState::Done
        )
    }

    /// Poll the flush. When it is done, carry straight on with the state it
    /// interrupted (a ready store adds no extra scheduling step).
    fn transition_flushing(
        &mut self,
        ctx: Ctx,
    ) -> Option<TaskStatus<SessionRecord, AgentProgress>> {
        let actual = self.state.variant_name();
        let AgentLoopState::Flushing { task, .. } = &mut self.state else {
            panic!("transition_flushing requires AgentLoopState::Flushing, found {actual}")
        };
        match poll_store(task, ctx.clone()) {
            StorePoll::Waiting(wait) => Some(wait.status()),
            StorePoll::Done(result) => {
                let previous = mem::replace(&mut self.state, AgentLoopState::Done);
                let AgentLoopState::Flushing { then, .. } = previous else {
                    unreachable!("matched AgentLoopState::Flushing above")
                };
                match result {
                    Ok(_) => {
                        self.state = *then;
                        self.dispatch(ctx)
                    }
                    Err(error) => {
                        // The unwritten records stay buffered (`end()` retries
                        // them); the turn stops and reports the failure.
                        self.state = AgentLoopState::Summarizing;
                        Some(TaskStatus::Ready(
                            AgenticError::MessageStore(format!(
                                "flushing the message log of session {}: {error}",
                                self.session_id
                            ))
                            .into_failed_action(),
                        ))
                    }
                }
            }
        }
    }

    fn transition_ending(&mut self, ctx: Ctx) -> Option<TaskStatus<SessionRecord, AgentProgress>> {
        // Persist the turn's records before reporting it finished.
        self.state = AgentLoopState::Flushing {
            task: self.flush_task(),
            then: Box::new(AgentLoopState::Summarizing),
        };
        self.transition_flushing(ctx)
    }

    /// Run one step of the current state.
    fn dispatch(&mut self, ctx: Ctx) -> Option<TaskStatus<SessionRecord, AgentProgress>> {
        match &self.state {
            AgentLoopState::Initializing => {
                self.state = AgentLoopState::OuterBoundary;
                Some(TaskStatus::Init)
            }
            AgentLoopState::OuterBoundary => Some(self.transition_outer_boundary()),
            AgentLoopState::InnerAssemble => Some(self.transition_inner_assemble(ctx)),
            AgentLoopState::InnerAssembling { .. } => Some(self.transition_inner_assembling(ctx)),
            AgentLoopState::InnerGenerate { .. } => Some(self.transition_inner_generate(&ctx)),
            AgentLoopState::InnerToolCalls { .. } => Some(self.transition_inner_tool_calls()),
            AgentLoopState::InnerExecuting { .. } => Some(self.transition_inner_executing(&ctx)),
            AgentLoopState::InnerEmitResults { .. } => Some(self.transition_inner_emit_results()),
            AgentLoopState::OutputProcessing => Some(self.transition_output_processing()),
            AgentLoopState::Flushing { .. } => self.transition_flushing(ctx),
            AgentLoopState::Ending => self.transition_ending(ctx),
            AgentLoopState::Summarizing => Some(self.transition_summarizing()),
            AgentLoopState::Done => None,
        }
    }

    fn transition_summarizing(&mut self) -> TaskStatus<SessionRecord, AgentProgress> {
        let snapshot = self.ledger.snapshot();
        let summary = SessionRecord::Summary {
            message_count: self.message_count,
            usage: snapshot,
        };
        self.state = AgentLoopState::Done;
        TaskStatus::Ready(summary)
    }

    // -----------------------------------------------------------------------
    // Error handling (F02)

    fn handle_error(&mut self, error: AgenticError) -> TaskStatus<SessionRecord, AgentProgress> {
        let action = self.policy.classify(error.clone());
        match action {
            AgentAction::Continue => TaskStatus::Ignore,
            AgentAction::RetryWithReducedContext => {
                // Stay in InnerAssemble — the context provider will re-pack
                // with reduced budget on the next assemble call.
                self.state = AgentLoopState::InnerAssemble;
                TaskStatus::Pending(AgentProgress::Steering {
                    source: std::borrow::Cow::Borrowed("retry_reduced_context"),
                })
            }
            AgentAction::SwitchModel => {
                if let Some(fallback) = self.breaker.on_failure() {
                    self.current_model = fallback;
                    self.state = AgentLoopState::InnerAssemble;
                    TaskStatus::Pending(AgentProgress::Steering {
                        source: std::borrow::Cow::Borrowed("model_switch"),
                    })
                } else {
                    // All fallbacks exhausted — terminate.
                    self.state = AgentLoopState::Ending;
                    TaskStatus::Ready(error.into_failed_action())
                }
            }
            AgentAction::Terminate(err) => {
                self.state = AgentLoopState::Ending;
                TaskStatus::Ready(err.into_failed_action())
            }
        }
    }

    // -----------------------------------------------------------------------
    // Context pressure (OD-19-7)

    /// Shrink an over-budget context in place by dropping the OLDEST messages
    /// until it fits under `preflight_compression_threshold * budget`.
    ///
    /// WHY: the config threshold existed but nothing applied it. When a context
    /// is assembled that would blow the budget, sending it wastes tokens (or is
    /// rejected by the provider). Truncation-based compression keeps the most
    /// recent turns — the ones that matter most — and drops the oldest.
    ///
    /// A `0.0` threshold (or no budget) disables it. Recomputes `token_estimate`
    /// so downstream (context-pressure) sees the compressed size.
    fn apply_preflight_compression(&self, ctx: &mut AgentContext) {
        if self.config.preflight_compression_threshold <= 0.0 {
            return;
        }
        let Some(budget) = self.ledger.budget() else {
            return; // unlimited budget — nothing to compress against
        };
        if budget == 0 {
            return;
        }

        #[allow(clippy::cast_precision_loss)]
        let limit = f64::from(self.config.preflight_compression_threshold) * budget as f64;

        // Drop oldest messages (front) until under the limit or only one left.
        while ctx.messages.len() > 1 {
            #[allow(clippy::cast_precision_loss)]
            let ratio = ctx.token_estimate as f64;
            if ratio <= limit {
                break;
            }
            let dropped = ctx.messages.remove(0);
            let est = crate::agentic::context::estimate_tokens_pub(&dropped);
            ctx.token_estimate = ctx.token_estimate.saturating_sub(est);
        }
    }

    fn apply_context_pressure(&self, ctx: &AgentContext) -> Option<String> {
        if self.config.context_pressure_threshold <= 0.0 {
            return ctx.system_prompt.clone();
        }

        let budget = self.ledger.budget().unwrap_or(u64::MAX);
        // u64 → f64: precision loss acceptable for ratio computation.
        #[allow(clippy::cast_precision_loss)]
        let usage_ratio = ctx.token_estimate as f64 / budget as f64;

        if usage_ratio >= f64::from(self.config.context_pressure_threshold) {
            // Percentage is in [0, ~100]; truncation/sign loss are safe.
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let pct = (usage_ratio * 100.0) as u32;
            let pressure_note = format!(
                "Context is at {pct}% capacity — prefer concise responses \
                 and avoid requesting large tool outputs."
            );
            let base = ctx.system_prompt.as_deref().unwrap_or("");
            Some(format!("{base}\n\n[{pressure_note}]"))
        } else {
            ctx.system_prompt.clone()
        }
    }
}

// ---------------------------------------------------------------------------
// TaskIterator impl

struct ModelDelay {
    ctx: Ctx,
    deadline: Instant,
}

impl EventReadiness for ModelDelay {
    fn is_ready(&self, _duration: Option<Duration>) -> bool {
        self.ctx.clock().now() >= self.deadline
    }

    fn deadline(&self) -> Option<Instant> {
        Some(self.deadline)
    }

    fn register(&self, _waker: &ReadinessWaker) -> bool {
        // The executor wakes the task at the deadline.
        true
    }
}

impl<D, M> TaskIterator for AgentLoop<D, M>
where
    D: DocumentStore + 'static,
    M: MemoryStore + 'static,
{
    type Ready = SessionRecord;
    type Pending = AgentProgress;

    fn next_status(&mut self, ctx: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        // Keep the message buffer bounded: once it reaches the flush
        // threshold, await a flush before doing anything else.
        if self.message_api.needs_flush() && self.can_flush_before() {
            let then = mem::replace(&mut self.state, AgentLoopState::Done);
            self.state = AgentLoopState::Flushing {
                task: self.flush_task(),
                then: Box::new(then),
            };
        }
        self.dispatch(ctx)
    }
}
