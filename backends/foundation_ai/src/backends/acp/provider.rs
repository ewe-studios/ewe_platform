//! `AcpProvider`, `AcpModel`, and `AcpModelStream` implementing `foundation_ai` provider traits.

use std::future::poll_fn;
use std::sync::{Arc, Mutex};
use std::task::Poll;

use foundation_context::env::{CounterSource, IdSource};
use foundation_context::Ctx;
use foundation_core::valtron::{
    SendWakeCallback, Stream, WakeCallback, WakeResult, WakeableStream,
};

use crate::backends::backend_utils::empty_usage_report;
use crate::errors::{GenerationError, GenerationResult, ModelProviderErrors, ModelProviderResult};
use crate::types::base_types::{
    BoxModel, CostStatus, ExecutionHint, MessageType, Messages, Model, ModelAPI, ModelId,
    ModelInteraction, ModelOutput, ModelParams, ModelProvider, ModelProviderDescriptor,
    ModelProviders, ModelSpec, ModelState, ModelStreamBox, ModelUsageCosting, StopReason,
    TextBasedFormatter, TextContent, ToolArguments, ToolFormatter, UsageCosting, UsageReport,
};
use crate::types::routable_provider::RoutableProvider;

use super::config::AcpConfig;
use super::error::AcpError;
use super::jsonrpc::AcpSessionUpdate;
use super::transport::{AcpSessionHandle, AcpStreamItem, AcpTransport};

/// Pure-Rust Agent Client Protocol (ACP) provider implementing [`ModelProvider`] and [`RoutableProvider`].
pub struct AcpProvider {
    config: AcpConfig,
    transport: Arc<dyn AcpTransport>,
    ctx: Ctx,
    created: bool,
}

impl std::fmt::Debug for AcpProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcpProvider")
            .field("config", &self.config)
            .field("created", &self.created)
            .field("active_processes", &self.transport.active_process_count())
            .finish_non_exhaustive()
    }
}

impl AcpProvider {
    /// Creates an ACP provider using the platform default transport (`StdioProcessTransport` on native).
    #[must_use]
    pub fn new(config: AcpConfig, ctx: Ctx) -> Self {
        #[cfg(not(target_family = "wasm"))]
        let transport: Arc<dyn AcpTransport> =
            Arc::new(super::transport::StdioProcessTransport::new());
        #[cfg(target_family = "wasm")]
        let transport: Arc<dyn AcpTransport> =
            Arc::new(super::transport::UnsupportedWasmStdioTransport::new());

        Self {
            config,
            transport,
            ctx,
            created: false,
        }
    }

    /// Creates an ACP provider backed by an injected [`AcpTransport`] implementation.
    #[must_use]
    pub fn with_transport(config: AcpConfig, transport: Arc<dyn AcpTransport>, ctx: Ctx) -> Self {
        Self {
            config,
            transport,
            ctx,
            created: false,
        }
    }

    /// Returns the active [`AcpConfig`].
    #[must_use]
    pub fn config(&self) -> &AcpConfig {
        &self.config
    }

    /// Returns the number of live child processes currently tracked by the transport.
    #[must_use]
    pub fn active_process_count(&self) -> usize {
        self.transport.active_process_count()
    }

    fn descriptor_static_name(&self) -> &'static str {
        match &self.config.harness {
            super::config::AcpHarnessKind::Antigravity => "acp:antigravity",
            super::config::AcpHarnessKind::GeminiCli => "acp:gemini-cli",
            super::config::AcpHarnessKind::ClaudeCode => "acp:claude-code",
            super::config::AcpHarnessKind::Codex => "acp:codex",
            super::config::AcpHarnessKind::CodexAppServer => "acp:codex-app-server",
            super::config::AcpHarnessKind::Custom { .. } => "acp:custom",
        }
    }

    fn matches_model_id(&self, model_id: &ModelId) -> bool {
        let target = model_id.name();
        let harness_name = self.config.harness.name();
        target == harness_name
            || target == format!("acp:{harness_name}")
            || target.starts_with(&format!("acp:{harness_name}/"))
            || target.starts_with(&format!("acp/{harness_name}"))
            || target.starts_with(&format!("{harness_name}/"))
    }
}

impl ModelProvider for AcpProvider {
    type Config = AcpConfig;
    type Model = AcpModel;

    #[tracing::instrument(skip(self, config))]
    fn create(mut self, config: Option<Self::Config>) -> ModelProviderResult<Self>
    where
        Self: Sized,
    {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.validate()?;
        self.created = true;
        tracing::info!(
            harness = self.config.harness.name(),
            "initialized ACP provider"
        );
        Ok(self)
    }

    fn describe(&self) -> ModelProviderResult<ModelProviderDescriptor> {
        let label = self.descriptor_static_name();
        Ok(ModelProviderDescriptor {
            id: label,
            name: label,
            reasoning: true,
            api: ModelAPI::Custom(String::from("acp")),
            provider: ModelProviders::ACP,
            base_url: None,
            inputs: MessageType::Text,
            cost: ModelUsageCosting::default(),
            context_window: 200_000,
            max_tokens: 16_384,
        })
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        if !self.created {
            return Err(ModelProviderErrors::from(AcpError::InvalidConfig {
                message: String::from("ACP provider must be initialized via create() first"),
            }));
        }
        self.config.validate()?;
        let spec = ModelSpec {
            name: model_id.name().to_string(),
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        };
        Ok(AcpModel {
            spec,
            config: self.config.clone(),
            transport: Arc::clone(&self.transport),
            ctx: self.ctx.clone(),
            last_usage: Arc::new(Mutex::new(empty_usage_report())),
            descriptor: ModelProvider::describe(self).ok(),
        })
    }

    fn get_model_by_spec(&self, model_spec: ModelSpec) -> ModelProviderResult<Self::Model> {
        let mut model = ModelProvider::get_model(self, model_spec.id.clone())?;
        model.spec = model_spec;
        Ok(model)
    }

    fn get_one(&self, model_id: ModelId) -> ModelProviderResult<ModelSpec> {
        if self.matches_model_id(&model_id) {
            Ok(ModelSpec {
                name: model_id.name().to_string(),
                id: model_id,
                devices: None,
                model_location: None,
                lora_location: None,
            })
        } else {
            Err(ModelProviderErrors::NotFound(model_id.name().to_string()))
        }
    }

    fn get_all(&self, model_id: ModelId) -> ModelProviderResult<Vec<ModelSpec>> {
        let default_name = format!("acp:{}", self.config.harness.name());
        let query = model_id.name();
        if query.is_empty() || default_name.contains(query) || self.matches_model_id(&model_id) {
            Ok(vec![ModelSpec {
                name: default_name.clone(),
                id: ModelId::from(default_name),
                devices: None,
                model_location: None,
                lora_location: None,
            }])
        } else {
            Ok(Vec::new())
        }
    }
}

impl RoutableProvider for AcpProvider {
    fn name(&self) -> &str {
        self.descriptor_static_name()
    }

    fn provider_id(&self) -> ModelProviders {
        ModelProviders::ACP
    }

    fn describe(&self) -> Option<ModelProviderDescriptor> {
        ModelProvider::describe(self).ok()
    }

    fn serves(&self, model_id: &ModelId) -> bool {
        self.matches_model_id(model_id)
    }

    fn get_one(&self, model_id: &ModelId) -> Option<ModelSpec> {
        ModelProvider::get_one(self, model_id.clone()).ok()
    }

    fn get_all(&self, model_id: &ModelId) -> Vec<ModelSpec> {
        ModelProvider::get_all(self, model_id.clone()).unwrap_or_default()
    }

    fn get_model(&self, model_id: &ModelId) -> Option<BoxModel> {
        ModelProvider::get_model(self, model_id.clone())
            .ok()
            .map(|m| Box::new(m) as BoxModel)
    }
}

/// Model handle bound to one ACP harness configuration and transport.
pub struct AcpModel {
    spec: ModelSpec,
    config: AcpConfig,
    transport: Arc<dyn AcpTransport>,
    ctx: Ctx,
    last_usage: Arc<Mutex<UsageReport>>,
    descriptor: Option<ModelProviderDescriptor>,
}

impl std::fmt::Debug for AcpModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AcpModel")
            .field("spec", &self.spec)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl AcpModel {
    /// Opens an incremental [`AcpModelStream`] directly without boxing.
    ///
    /// # Errors
    ///
    /// Returns [`GenerationError`] when preflight validation or transport startup fails.
    #[tracing::instrument(skip(self, interaction, specs), fields(model = self.spec.id.name()))]
    pub fn open_stream(
        &self,
        interaction: &ModelInteraction,
        specs: Option<&ModelParams>,
    ) -> GenerationResult<AcpModelStream> {
        let handle = self.transport.open_prompt_stream(
            &self.config,
            &self.spec.id,
            interaction,
            specs,
            &self.ctx,
        )?;
        Ok(AcpModelStream::new(
            handle,
            self.spec.id.clone(),
            self.ctx.clone(),
            Arc::clone(&self.last_usage),
        ))
    }
}

#[async_trait::async_trait]
impl Model for AcpModel {
    fn spec(&self) -> ModelSpec {
        self.spec.clone()
    }

    fn tool_formatter(&self) -> Box<dyn ToolFormatter> {
        Box::new(TextBasedFormatter)
    }

    fn descriptor(&self) -> Option<ModelProviderDescriptor> {
        self.descriptor.clone()
    }

    fn costing(&self) -> GenerationResult<UsageReport> {
        let guard = self
            .last_usage
            .lock()
            .map_err(|_| GenerationError::Backend(String::from("usage lock poisoned")))?;
        Ok(guard.clone())
    }

    fn generate(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        futures_lite::future::block_on(self.generate_async(interaction, specs))
    }

    #[tracing::instrument(skip(self, interaction, specs), fields(model = self.spec.id.name()))]
    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        let mut stream = self.open_stream(&interaction, specs.as_ref())?;
        let mut collected = Vec::new();
        loop {
            let next_item = poll_fn(|cx| match stream.next() {
                Some(Stream::Wait) => {
                    let waker = cx.waker().clone();
                    let _ = stream.wake_send(Box::new(move || waker.wake()));
                    match stream.next() {
                        Some(Stream::Wait) => Poll::Pending,
                        other => Poll::Ready(other),
                    }
                }
                other => Poll::Ready(other),
            })
            .await;

            match next_item {
                Some(Stream::Next(msg)) => collected.push(msg),
                Some(Stream::Pending(ModelState::Error(msg))) => {
                    return Err(GenerationError::Backend(msg));
                }
                Some(Stream::Pending(ModelState::Finished)) | None => break,
                Some(_) => {}
            }
        }
        Ok(collected)
    }

    fn stream(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        let stream = self.open_stream(&interaction, specs.as_ref())?;
        Ok(Box::new(stream))
    }
}

/// Valtron [`WakeableStream`] yielding incremental [`Messages`] from an ACP [`AcpSessionHandle`].
///
/// Dropping the stream cancels the underlying ACP session and triggers child cleanup.
pub struct AcpModelStream {
    handle: AcpSessionHandle,
    model_id: ModelId,
    ctx: Ctx,
    ids: Arc<dyn IdSource>,
    last_usage: Arc<Mutex<UsageReport>>,
    ended: bool,
}

impl AcpModelStream {
    fn new(
        handle: AcpSessionHandle,
        model_id: ModelId,
        ctx: Ctx,
        last_usage: Arc<Mutex<UsageReport>>,
    ) -> Self {
        let ids: Arc<dyn IdSource> = ctx.env().map_or_else(
            || Arc::new(CounterSource::new(0)) as Arc<dyn IdSource>,
            |env| env.ids(),
        );
        Self {
            handle,
            model_id,
            ctx,
            ids,
            last_usage,
            ended: false,
        }
    }

    /// Explicitly cancels the active ACP session.
    pub fn cancel(&self) {
        self.handle.cancel();
    }

    /// Returns the underlying session handle for status inspection.
    #[must_use]
    pub fn session_handle(&self) -> &AcpSessionHandle {
        &self.handle
    }

    fn build_assistant_message(&self, content: ModelOutput, stop_reason: StopReason) -> Messages {
        let id = self.ids.next_id();
        let timestamp = self.ctx.clock().wall_now();
        let usage = self
            .last_usage
            .lock()
            .map_or_else(|_| empty_usage_report(), |g| g.clone());
        Messages::Assistant {
            id,
            model: self.model_id.clone(),
            timestamp,
            usage,
            content,
            stop_reason,
            provider: ModelProviders::ACP,
            error_detail: None,
            signature: None,
            metadata: None,
        }
    }
}

impl Drop for AcpModelStream {
    fn drop(&mut self) {
        if !self.ended {
            tracing::debug!("ACP stream dropped before completion; cancelling session");
            self.handle.cancel();
        }
    }
}

impl Iterator for AcpModelStream {
    type Item = Stream<Messages, ModelState>;

    #[allow(clippy::cast_precision_loss)]
    fn next(&mut self) -> Option<Self::Item> {
        if self.ended {
            return None;
        }
        match self.handle.queue.pop() {
            Ok(AcpStreamItem::Update(update)) => match update {
                AcpSessionUpdate::TextDelta { text, .. } => {
                    let msg = self.build_assistant_message(
                        ModelOutput::Text(TextContent {
                            content: text,
                            signature: None,
                        }),
                        StopReason::Stop,
                    );
                    Some(Stream::Next(msg))
                }
                AcpSessionUpdate::ThoughtDelta { text, .. } => {
                    let msg = self.build_assistant_message(
                        ModelOutput::ThinkingContent {
                            thinking: text,
                            signature: None,
                        },
                        StopReason::Stop,
                    );
                    Some(Stream::Next(msg))
                }
                AcpSessionUpdate::ToolCall {
                    id,
                    name,
                    arguments,
                    ..
                } => {
                    let parsed_args: Option<ToolArguments> =
                        arguments.and_then(|v| v.as_object().cloned());
                    let msg = self.build_assistant_message(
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
                    Some(Stream::Next(msg))
                }
                AcpSessionUpdate::Usage {
                    input_tokens,
                    output_tokens,
                    total_tokens,
                    ..
                } => {
                    let report = UsageReport {
                        input: input_tokens as f64,
                        output: output_tokens as f64,
                        cache_read: 0.0,
                        cache_write: 0.0,
                        total_tokens: total_tokens as f64,
                        cost: UsageCosting::zero(CostStatus::Unknown),
                    };
                    if let Ok(mut guard) = self.last_usage.lock() {
                        *guard = report.clone();
                    }
                    Some(Stream::Pending(ModelState::GeneratingTokens(Some(report))))
                }
                AcpSessionUpdate::Completed { .. } => {
                    self.ended = true;
                    Some(Stream::Pending(ModelState::Finished))
                }
                AcpSessionUpdate::Error { code, message, .. } => {
                    self.ended = true;
                    Some(Stream::Pending(ModelState::Error(
                        AcpError::JsonRpc { code, message }.to_string(),
                    )))
                }
                AcpSessionUpdate::Metadata { .. } => Some(Stream::Ignore),
            },
            Ok(AcpStreamItem::Completed { .. }) => {
                self.ended = true;
                Some(Stream::Pending(ModelState::Finished))
            }
            Ok(AcpStreamItem::Error(err)) => {
                self.ended = true;
                Some(Stream::Pending(ModelState::Error(err.to_string())))
            }
            Err(err) if err.is_closed() => {
                self.ended = true;
                None
            }
            Err(_) => Some(Stream::Wait),
        }
    }
}

impl WakeableStream for AcpModelStream {
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        let result = self.handle.wake_registry.register(cb);
        if result == WakeResult::Successful
            && (!self.handle.queue.is_empty() || self.handle.queue.is_closed())
        {
            self.handle.wake_registry.fire();
        }
        result
    }

    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        self.handle.wake_registry.register_send(cb);
        if !self.handle.queue.is_empty() || self.handle.queue.is_closed() {
            self.handle.wake_registry.fire();
        }
        WakeResult::Successful
    }
}
