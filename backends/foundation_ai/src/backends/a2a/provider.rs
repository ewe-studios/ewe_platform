//! `A2aProvider`, `A2aModel`, and `A2aModelStream` implementing `foundation_ai` provider traits.

use std::sync::{Arc, RwLock};

use foundation_context::env::{CounterSource, IdSource};
use foundation_context::Ctx;
use foundation_core::valtron::{
    SendWakeCallback, Stream, WakeCallback, WakeResult, WakeableStream,
};
use foundation_netio::DynNetClient;

use crate::backends::backend_utils::empty_usage_report;
use crate::errors::{GenerationError, GenerationResult, ModelProviderErrors, ModelProviderResult};
use crate::types::base_types::{
    BoxModel, MessageType, Messages, Model, ModelAPI, ModelId, ModelInteraction, ModelOutput,
    ModelParams, ModelProvider, ModelProviderDescriptor, ModelProviders, ModelSpec, ModelState,
    ModelStreamBox, ModelUsageCosting, StopReason, TextBasedFormatter, TextContent, ToolFormatter,
    UsageReport, UserModelContent,
};
use crate::types::routable_provider::RoutableProvider;

use super::config::A2aConfig;
use super::error::A2aError;
use super::transport::{
    A2aStreamProgress, A2aTaskStream, A2aTransport, FoundationNetioA2aTransport,
};
use super::types::{A2aMessage, A2aPart, A2aStreamEvent, A2aTask, A2aTaskState, AgentCard};

/// Pure-Rust `Agent2Agent` (A2A) remote agent provider implementing [`ModelProvider`] and [`RoutableProvider`].
pub struct A2aProvider {
    config: A2aConfig,
    transport: Arc<dyn A2aTransport>,
    ctx: Ctx,
    cached_card: Arc<RwLock<Option<AgentCard>>>,
    created: bool,
}

impl std::fmt::Debug for A2aProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("A2aProvider")
            .field("config", &self.config)
            .field("created", &self.created)
            .finish_non_exhaustive()
    }
}

impl A2aProvider {
    /// Creates an A2A provider using a default platform [`FoundationNetioA2aTransport`].
    #[must_use]
    pub fn new(config: A2aConfig, ctx: Ctx) -> Self {
        let transport: Arc<dyn A2aTransport> =
            Arc::new(FoundationNetioA2aTransport::from_config(&config));
        Self {
            config,
            transport,
            ctx,
            cached_card: Arc::new(RwLock::new(None)),
            created: false,
        }
    }

    /// Creates an A2A provider backed by a caller-supplied [`DynNetClient`].
    #[must_use]
    pub fn with_http_client(config: A2aConfig, client: DynNetClient, ctx: Ctx) -> Self {
        let transport: Arc<dyn A2aTransport> = Arc::new(FoundationNetioA2aTransport::new(client));
        Self {
            config,
            transport,
            ctx,
            cached_card: Arc::new(RwLock::new(None)),
            created: false,
        }
    }

    /// Creates an A2A provider backed by an injected [`A2aTransport`] implementation.
    #[must_use]
    pub fn with_transport(config: A2aConfig, transport: Arc<dyn A2aTransport>, ctx: Ctx) -> Self {
        Self {
            config,
            transport,
            ctx,
            cached_card: Arc::new(RwLock::new(None)),
            created: false,
        }
    }

    /// Returns the active [`A2aConfig`].
    #[must_use]
    pub fn config(&self) -> &A2aConfig {
        &self.config
    }

    /// Returns the most recently discovered [`AgentCard`], if cached.
    #[must_use]
    pub fn cached_agent_card(&self) -> Option<AgentCard> {
        self.cached_card.read().ok().and_then(|g| g.clone())
    }

    /// Discovers the remote agent's [`AgentCard`] and caches it on success.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] if authentication, network discovery, size limits, or card validation fail.
    #[tracing::instrument(skip(self), fields(base_url = %self.config.base_url))]
    pub async fn discover_agent_card(&self) -> Result<AgentCard, A2aError> {
        let card = self.transport.fetch_agent_card(&self.config).await?;
        if let Ok(mut guard) = self.cached_card.write() {
            *guard = Some(card.clone());
        }
        Ok(card)
    }

    /// Submits a unary remote task (`tasks/send`) after enforcing explicit authentication.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] on missing authentication, invalid response, or transport error.
    #[tracing::instrument(skip(self, task_id, message))]
    pub async fn send_task(
        &self,
        task_id: impl Into<String>,
        message: A2aMessage,
    ) -> Result<A2aTask, A2aError> {
        let id = task_id.into();
        self.config.validate_for_execution()?;
        self.transport.send_task(&self.config, &id, &message).await
    }

    /// Submits a streaming remote task (`tasks/sendSubscribe`) after enforcing explicit authentication.
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] on missing authentication or transport error.
    #[tracing::instrument(skip(self, task_id, message))]
    pub async fn stream_task(
        &self,
        task_id: impl Into<String>,
        message: A2aMessage,
    ) -> Result<A2aTaskStream, A2aError> {
        let id = task_id.into();
        self.config.validate_for_execution()?;
        self.transport
            .stream_task(&self.config, &id, &message)
            .await
    }

    /// Queries the status of an existing remote task (`tasks/get`).
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] on missing authentication or transport error.
    #[tracing::instrument(skip(self), fields(task_id = %task_id))]
    pub async fn get_task(&self, task_id: &str) -> Result<A2aTask, A2aError> {
        self.config.validate_for_execution()?;
        self.transport.get_task(&self.config, task_id).await
    }

    /// Cancels an active remote task (`tasks/cancel`).
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] on missing authentication or transport error.
    #[tracing::instrument(skip(self), fields(task_id = %task_id))]
    pub async fn cancel_task(&self, task_id: &str) -> Result<A2aTask, A2aError> {
        self.config.validate_for_execution()?;
        self.transport.cancel_task(&self.config, task_id).await
    }

    fn matches_model_id(&self, model_id: &ModelId) -> bool {
        let name = model_id.name();
        if name == "a2a" || name.starts_with("a2a:") || name.starts_with("a2a/") {
            return true;
        }
        if let Some(card) = self.cached_agent_card() {
            if card.name == name {
                return true;
            }
            if card.skills.iter().any(|skill| skill.id == name) {
                return true;
            }
        }
        false
    }
}

impl ModelProvider for A2aProvider {
    type Config = A2aConfig;
    type Model = A2aModel;

    #[tracing::instrument(skip(self, config))]
    fn create(mut self, config: Option<Self::Config>) -> ModelProviderResult<Self>
    where
        Self: Sized,
    {
        if let Some(cfg) = config {
            self.config = cfg;
        }
        self.config.validate_for_discovery()?;
        self.created = true;
        tracing::info!(base_url = %self.config.base_url, "initialized A2A provider");
        Ok(self)
    }

    fn describe(&self) -> ModelProviderResult<ModelProviderDescriptor> {
        Ok(ModelProviderDescriptor {
            id: "a2a:remote-agent",
            name: "a2a:remote-agent",
            reasoning: true,
            api: ModelAPI::Custom(String::from("a2a")),
            provider: ModelProviders::A2A,
            base_url: None,
            inputs: MessageType::Text,
            cost: ModelUsageCosting::default(),
            context_window: 128_000,
            max_tokens: 16_384,
        })
    }

    fn get_model(&self, model_id: ModelId) -> ModelProviderResult<Self::Model> {
        if !self.created {
            return Err(ModelProviderErrors::from(A2aError::InvalidConfig {
                message: String::from("A2A provider must be initialized via create() first"),
            }));
        }
        self.config.validate_for_execution()?;
        let spec = ModelSpec {
            name: model_id.name().to_string(),
            id: model_id,
            devices: None,
            model_location: None,
            lora_location: None,
        };
        Ok(A2aModel {
            spec,
            config: self.config.clone(),
            transport: Arc::clone(&self.transport),
            ctx: self.ctx.clone(),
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
        let default_name = self.cached_agent_card().map_or_else(
            || String::from("a2a:remote-agent"),
            |c| format!("a2a:{}", c.name),
        );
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

impl RoutableProvider for A2aProvider {
    #[allow(clippy::unnecessary_literal_bound)]
    fn name(&self) -> &str {
        "a2a:remote-agent"
    }

    fn provider_id(&self) -> ModelProviders {
        ModelProviders::A2A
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

/// Model handle delegating prompts to a remote A2A agent.
pub struct A2aModel {
    spec: ModelSpec,
    config: A2aConfig,
    transport: Arc<dyn A2aTransport>,
    ctx: Ctx,
    descriptor: Option<ModelProviderDescriptor>,
}

impl std::fmt::Debug for A2aModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("A2aModel")
            .field("spec", &self.spec)
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl A2aModel {
    fn id_source(&self) -> Arc<dyn IdSource> {
        self.ctx.env().map_or_else(
            || Arc::new(CounterSource::new(0)) as Arc<dyn IdSource>,
            |env| env.ids(),
        )
    }

    fn next_task_id(&self) -> String {
        format!("task-{}", self.id_source().next_id())
    }

    fn interaction_to_message(interaction: &ModelInteraction) -> A2aMessage {
        let mut parts = Vec::new();
        if let Some(sys) = &interaction.system_prompt {
            if !sys.trim().is_empty() {
                parts.push(A2aPart::Text { text: sys.clone() });
            }
        }
        for msg in &interaction.messages {
            match msg {
                Messages::User { content, .. } => match content {
                    UserModelContent::Text(t) => parts.push(A2aPart::Text {
                        text: t.content.clone(),
                    }),
                    UserModelContent::Image(img) => parts.push(A2aPart::File {
                        name: Some(String::from("image")),
                        mime_type: Some(format!("{:?}", img.mime_type)),
                        bytes: Some(img.b64.clone()),
                        uri: None,
                    }),
                },
                Messages::Assistant { content, .. } => {
                    if let ModelOutput::Text(t) = content {
                        parts.push(A2aPart::Text {
                            text: t.content.clone(),
                        });
                    }
                }
                Messages::ToolResult { name, content, .. } => {
                    let text = match content {
                        UserModelContent::Text(t) => t.content.clone(),
                        UserModelContent::Image(_) => String::from("[image]"),
                    };
                    parts.push(A2aPart::Text {
                        text: format!("[{name}] {text}"),
                    });
                }
            }
        }
        if parts.is_empty() {
            parts.push(A2aPart::Text {
                text: String::new(),
            });
        }
        A2aMessage {
            role: String::from("user"),
            parts,
            metadata: None,
        }
    }

    fn make_assistant_message(&self, text: String, stop_reason: StopReason) -> Messages {
        let id = self.id_source().next_id();
        let timestamp = self.ctx.clock().wall_now();
        Messages::Assistant {
            id,
            model: self.spec.id.clone(),
            timestamp,
            usage: empty_usage_report(),
            content: ModelOutput::Text(TextContent {
                content: text,
                signature: None,
            }),
            stop_reason,
            provider: ModelProviders::A2A,
            error_detail: None,
            signature: None,
            metadata: None,
        }
    }
}

#[async_trait::async_trait]
impl Model for A2aModel {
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
        Ok(empty_usage_report())
    }

    fn generate(
        &self,
        interaction: ModelInteraction,
        specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        futures_lite::future::block_on(self.generate_async(interaction, specs))
    }

    #[tracing::instrument(skip(self, interaction, _specs), fields(model = self.spec.id.name()))]
    async fn generate_async(
        &self,
        interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<Vec<Messages>> {
        self.config.validate_for_execution()?;
        let task_id = self.next_task_id();
        let message = Self::interaction_to_message(&interaction);
        let task = self
            .transport
            .send_task(&self.config, &task_id, &message)
            .await?;
        let text = task.extract_text();
        let stop_reason = match task.status.state {
            A2aTaskState::Canceled => StopReason::Aborted,
            A2aTaskState::Failed => {
                return Err(GenerationError::Backend(if text.is_empty() {
                    String::from("remote A2A task failed")
                } else {
                    text
                }));
            }
            A2aTaskState::Completed
            | A2aTaskState::Submitted
            | A2aTaskState::Working
            | A2aTaskState::InputRequired => StopReason::Stop,
        };
        Ok(vec![self.make_assistant_message(text, stop_reason)])
    }

    #[tracing::instrument(skip(self, interaction, _specs), fields(model = self.spec.id.name()))]
    fn stream(
        &self,
        interaction: ModelInteraction,
        _specs: Option<ModelParams>,
    ) -> GenerationResult<ModelStreamBox> {
        self.config.validate_for_execution()?;
        let task_id = self.next_task_id();
        let message = Self::interaction_to_message(&interaction);
        let task_stream = self
            .transport
            .open_task_stream(&self.config, &task_id, &message)?;
        Ok(Box::new(A2aModelStream {
            inner: task_stream,
            model_id: self.spec.id.clone(),
            ctx: self.ctx.clone(),
            ids: self.id_source(),
            ended: false,
        }))
    }
}

/// Valtron [`WakeableStream`] mapping incremental [`A2aStreamEvent`] items into `foundation_ai` [`Messages`].
pub struct A2aModelStream {
    inner: A2aTaskStream,
    model_id: ModelId,
    ctx: Ctx,
    ids: Arc<dyn IdSource>,
    ended: bool,
}

impl A2aModelStream {
    fn build_message(&self, text: String, stop_reason: StopReason) -> Messages {
        Messages::Assistant {
            id: self.ids.next_id(),
            model: self.model_id.clone(),
            timestamp: self.ctx.clock().wall_now(),
            usage: empty_usage_report(),
            content: ModelOutput::Text(TextContent {
                content: text,
                signature: None,
            }),
            stop_reason,
            provider: ModelProviders::A2A,
            error_detail: None,
            signature: None,
            metadata: None,
        }
    }
}

impl Iterator for A2aModelStream {
    type Item = Stream<Messages, ModelState>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ended {
            return None;
        }
        match self.inner.next()? {
            Stream::Next(event) => match event {
                A2aStreamEvent::ArtifactUpdate { artifact, .. } => {
                    let text = artifact.extract_text();
                    if text.is_empty() {
                        Some(Stream::Pending(ModelState::GeneratingTokens(None)))
                    } else {
                        Some(Stream::Next(self.build_message(text, StopReason::Stop)))
                    }
                }
                A2aStreamEvent::StatusUpdate {
                    status,
                    final_event,
                    ..
                } => match status.state {
                    A2aTaskState::Failed => {
                        self.ended = true;
                        let detail = status
                            .message
                            .as_ref()
                            .map(A2aMessage::extract_text)
                            .filter(|s| !s.is_empty())
                            .unwrap_or_else(|| String::from("remote A2A task failed"));
                        Some(Stream::Pending(ModelState::Error(detail)))
                    }
                    A2aTaskState::Canceled => {
                        self.ended = true;
                        Some(Stream::Pending(ModelState::Error(String::from(
                            "remote A2A task cancelled",
                        ))))
                    }
                    A2aTaskState::Completed => {
                        if let Some(msg) = status.message {
                            let text = msg.extract_text();
                            if !text.is_empty() {
                                if final_event {
                                    self.ended = true;
                                }
                                return Some(Stream::Next(
                                    self.build_message(text, StopReason::Stop),
                                ));
                            }
                        }
                        self.ended = true;
                        Some(Stream::Pending(ModelState::Finished))
                    }
                    A2aTaskState::Submitted
                    | A2aTaskState::Working
                    | A2aTaskState::InputRequired => {
                        if let Some(msg) = status.message {
                            let text = msg.extract_text();
                            if !text.is_empty() {
                                return Some(Stream::Next(
                                    self.build_message(text, StopReason::Stop),
                                ));
                            }
                        }
                        Some(Stream::Pending(ModelState::GeneratingTokens(None)))
                    }
                },
            },
            Stream::Pending(A2aStreamProgress::Working) => {
                Some(Stream::Pending(ModelState::GeneratingTokens(None)))
            }
            Stream::Pending(A2aStreamProgress::Finished) => {
                self.ended = true;
                Some(Stream::Pending(ModelState::Finished))
            }
            Stream::Pending(A2aStreamProgress::Error(msg)) => {
                self.ended = true;
                Some(Stream::Pending(ModelState::Error(msg)))
            }
            Stream::Wait => Some(Stream::Wait),
            Stream::Init => Some(Stream::Init),
            Stream::Ignore | Stream::Spread(_) => Some(Stream::Ignore),
            Stream::Delayed(d) => Some(Stream::Delayed(d)),
        }
    }
}

impl WakeableStream for A2aModelStream {
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        self.inner.wake(cb)
    }

    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        self.inner.wake_send(cb)
    }

    fn drives_its_producer(&self) -> bool {
        self.inner.drives_its_producer()
    }

    fn can_make_progress(&self) -> bool {
        self.inner.can_make_progress()
    }

    fn announce(&mut self) {
        self.inner.announce();
    }
}
