//! Transport port trait, streaming SSE adapter, and `foundation_netio` + `foundation_connectrpc` client for A2A.

use std::future::poll_fn;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::Poll;
use std::time::Duration;

use foundation_connectrpc::{ClientOptions, H1Transport};
use foundation_core::valtron::{
    EventQueue, SendWakeCallback, Stream, WakeCallback, WakeResult, WakeableStream,
};
use foundation_netio::event_source::Event;
use foundation_netio::shared::client::body_reader::collect_bytes_bounded;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, SseProgress,
};
use foundation_netio::shared::http::{SimpleHeader, SimpleHeaders, SimpleMethod};
use foundation_netio::{DynNetClient, HttpClientBuilder};
use futures_lite::StreamExt as _;
use serde_json::{json, Value};

use crate::backends::acp::SendWakeRegistry;
use crate::backends::backend_utils::prepared_request;

use super::config::{A2aAuthMode, A2aConfig, A2aProtocolPreference};
use super::error::{A2aError, A2aRedactor};
use super::types::{
    decode_connect_json, encode_connect_json, parse_a2a_sse_data, A2aJsonRpcRequest,
    A2aJsonRpcResponse, A2aMessage, A2aStreamEvent, A2aTask, A2aTaskState, AgentCard,
};

/// Progress state emitted on an [`A2aTaskStream`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum A2aStreamProgress {
    /// Connecting or waiting for remote agent updates.
    Working,
    /// Remote task reached a terminal finished state.
    Finished,
    /// Remote task failed with a redacted structured error message.
    Error(String),
}

enum A2aStreamSource {
    Queue {
        queue: EventQueue<Result<A2aStreamEvent, A2aError>>,
        wake_registry: Arc<SendWakeRegistry>,
    },
    SseIterator {
        inner: BoxedSseIterator,
    },
    SseFuture {
        inner: BoxedSseFutureStream,
    },
}

/// Incremental A2A event stream enforcing byte caps, monotonic task states, and secret redaction.
///
/// Supports both asynchronous polling (`next_event().await`) and Valtron [`WakeableStream`].
pub struct A2aTaskStream {
    source: A2aStreamSource,
    max_sse_event_bytes: usize,
    redactor: A2aRedactor,
    last_state: Option<A2aTaskState>,
    cancelled: Arc<AtomicBool>,
    ended: bool,
}

impl A2aTaskStream {
    /// Creates an [`A2aTaskStream`] backed by a bounded Valtron [`EventQueue`] and [`SendWakeRegistry`].
    #[must_use]
    pub fn from_queue(
        queue: EventQueue<Result<A2aStreamEvent, A2aError>>,
        wake_registry: Arc<SendWakeRegistry>,
        config: &A2aConfig,
    ) -> Self {
        Self {
            source: A2aStreamSource::Queue {
                queue,
                wake_registry,
            },
            max_sse_event_bytes: config.max_sse_event_bytes,
            redactor: config.build_redactor(),
            last_state: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            ended: false,
        }
    }

    /// Creates an [`A2aTaskStream`] backed by a synchronous incremental [`BoxedSseIterator`].
    #[must_use]
    pub fn from_sse_iterator(inner: BoxedSseIterator, config: &A2aConfig) -> Self {
        Self {
            source: A2aStreamSource::SseIterator { inner },
            max_sse_event_bytes: config.max_sse_event_bytes,
            redactor: config.build_redactor(),
            last_state: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            ended: false,
        }
    }

    /// Creates an [`A2aTaskStream`] backed by an asynchronous [`BoxedSseFutureStream`].
    #[must_use]
    pub fn from_sse_future_stream(inner: BoxedSseFutureStream, config: &A2aConfig) -> Self {
        Self {
            source: A2aStreamSource::SseFuture { inner },
            max_sse_event_bytes: config.max_sse_event_bytes,
            redactor: config.build_redactor(),
            last_state: None,
            cancelled: Arc::new(AtomicBool::new(false)),
            ended: false,
        }
    }

    /// Marks this stream cancelled so no further events are delivered.
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
    }

    /// Returns the last observed [`A2aTaskState`], if any.
    #[must_use]
    pub fn last_state(&self) -> Option<A2aTaskState> {
        self.last_state
    }

    /// Awaits the next validated [`A2aStreamEvent`] or terminal [`A2aError`].
    pub async fn next_event(&mut self) -> Option<Result<A2aStreamEvent, A2aError>> {
        if self.ended || self.cancelled.load(Ordering::SeqCst) {
            self.ended = true;
            return None;
        }
        match &mut self.source {
            A2aStreamSource::SseFuture { inner } => loop {
                let item = inner.next().await?;
                match item {
                    Stream::Next(parse_result) => {
                        if let Some(res) = process_sse_event(
                            &parse_result.event,
                            self.max_sse_event_bytes,
                            &self.redactor,
                            &mut self.last_state,
                            &mut self.ended,
                        ) {
                            return Some(res);
                        }
                    }
                    Stream::Pending(SseProgress::Failed(msg)) => {
                        self.ended = true;
                        return Some(Err(self
                            .redactor
                            .redact_error(A2aError::Transport { message: msg })));
                    }
                    Stream::Pending(_)
                    | Stream::Init
                    | Stream::Ignore
                    | Stream::Wait
                    | Stream::Delayed(_) => {}
                    Stream::Spread(items) => {
                        for spread in items {
                            if let foundation_core::valtron::StreamSpread::Done(parse_result) =
                                spread
                            {
                                if let Some(res) = process_sse_event(
                                    &parse_result.event,
                                    self.max_sse_event_bytes,
                                    &self.redactor,
                                    &mut self.last_state,
                                    &mut self.ended,
                                ) {
                                    return Some(res);
                                }
                            }
                        }
                    }
                }
            },
            A2aStreamSource::Queue { .. } | A2aStreamSource::SseIterator { .. } => loop {
                let step = poll_fn(|cx| match self.next() {
                    Some(Stream::Wait) => {
                        let waker = cx.waker().clone();
                        let _ = self.wake_send(Box::new(move || waker.wake()));
                        match self.next() {
                            Some(Stream::Wait) => Poll::Pending,
                            other => Poll::Ready(other),
                        }
                    }
                    other => Poll::Ready(other),
                })
                .await;
                match step {
                    Some(Stream::Next(event)) => return Some(Ok(event)),
                    Some(Stream::Pending(A2aStreamProgress::Error(msg))) => {
                        self.ended = true;
                        return Some(Err(A2aError::Transport { message: msg }));
                    }
                    Some(Stream::Pending(A2aStreamProgress::Finished)) | None => {
                        self.ended = true;
                        return None;
                    }
                    Some(_) => {}
                }
            },
        }
    }
}

fn process_sse_event(
    event: &Event,
    max_sse_event_bytes: usize,
    redactor: &A2aRedactor,
    last_state: &mut Option<A2aTaskState>,
    ended: &mut bool,
) -> Option<Result<A2aStreamEvent, A2aError>> {
    let Event::Message { data, .. } = event else {
        return None;
    };
    if data.len() > max_sse_event_bytes {
        *ended = true;
        return Some(Err(A2aError::SseEventTooLarge {
            actual: data.len(),
            limit: max_sse_event_bytes,
        }));
    }
    let trimmed = data.trim();
    if trimmed.is_empty() || trimmed == "[DONE]" {
        return None;
    }
    match parse_a2a_sse_data(trimmed) {
        Ok(parsed) => {
            if let Err(transition_err) = validate_event_transition(last_state, &parsed) {
                *ended = true;
                return Some(Err(transition_err));
            }
            if matches!(
                &parsed,
                A2aStreamEvent::StatusUpdate {
                    final_event: true,
                    ..
                }
            ) {
                *ended = true;
            }
            Some(Ok(parsed))
        }
        Err(err) => {
            *ended = true;
            Some(Err(redactor.redact_error(err)))
        }
    }
}

fn validate_event_transition(
    last_state: &mut Option<A2aTaskState>,
    event: &A2aStreamEvent,
) -> Result<(), A2aError> {
    if let A2aStreamEvent::StatusUpdate { status, .. } = event {
        if let Some(prev) = *last_state {
            prev.validate_transition(status.state)?;
        }
        *last_state = Some(status.state);
    }
    Ok(())
}

impl Iterator for A2aTaskStream {
    type Item = Stream<A2aStreamEvent, A2aStreamProgress>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.ended || self.cancelled.load(Ordering::SeqCst) {
            self.ended = true;
            return None;
        }
        match &mut self.source {
            A2aStreamSource::Queue { queue, .. } => match queue.pop() {
                Ok(Ok(event)) => {
                    if let Err(err) = validate_event_transition(&mut self.last_state, &event) {
                        self.ended = true;
                        return Some(Stream::Pending(A2aStreamProgress::Error(err.to_string())));
                    }
                    if matches!(
                        &event,
                        A2aStreamEvent::StatusUpdate {
                            final_event: true,
                            ..
                        }
                    ) {
                        self.ended = true;
                    }
                    Some(Stream::Next(event))
                }
                Ok(Err(err)) => {
                    self.ended = true;
                    let redacted = self.redactor.redact_error(err);
                    Some(Stream::Pending(A2aStreamProgress::Error(
                        redacted.to_string(),
                    )))
                }
                Err(err) if err.is_closed() => {
                    self.ended = true;
                    None
                }
                Err(_) => Some(Stream::Wait),
            },
            A2aStreamSource::SseIterator { inner } => {
                let item = inner.next()?;
                match item {
                    Stream::Next(ref parse_result) => match process_sse_event(
                        &parse_result.event,
                        self.max_sse_event_bytes,
                        &self.redactor,
                        &mut self.last_state,
                        &mut self.ended,
                    ) {
                        Some(Ok(event)) => Some(Stream::Next(event)),
                        Some(Err(err)) => {
                            Some(Stream::Pending(A2aStreamProgress::Error(err.to_string())))
                        }
                        None => Some(Stream::Ignore),
                    },
                    Stream::Pending(SseProgress::Failed(msg)) => {
                        self.ended = true;
                        let redacted = self.redactor.redact(&msg);
                        Some(Stream::Pending(A2aStreamProgress::Error(redacted)))
                    }
                    Stream::Pending(_) => Some(Stream::Pending(A2aStreamProgress::Working)),
                    Stream::Delayed(d) => Some(Stream::Delayed(d)),
                    Stream::Init => Some(Stream::Init),
                    Stream::Ignore => Some(Stream::Ignore),
                    Stream::Wait => Some(Stream::Wait),
                    Stream::Spread(items) => {
                        for spread in items {
                            if let foundation_core::valtron::StreamSpread::Done(ref parse_result) =
                                spread
                            {
                                if let Some(res) = process_sse_event(
                                    &parse_result.event,
                                    self.max_sse_event_bytes,
                                    &self.redactor,
                                    &mut self.last_state,
                                    &mut self.ended,
                                ) {
                                    return match res {
                                        Ok(event) => Some(Stream::Next(event)),
                                        Err(err) => Some(Stream::Pending(
                                            A2aStreamProgress::Error(err.to_string()),
                                        )),
                                    };
                                }
                            }
                        }
                        Some(Stream::Ignore)
                    }
                }
            }
            A2aStreamSource::SseFuture { .. } => {
                self.ended = true;
                Some(Stream::Pending(A2aStreamProgress::Error(String::from(
                    "SseFuture source must be consumed via next_event().await",
                ))))
            }
        }
    }
}

impl WakeableStream for A2aTaskStream {
    fn wake(&mut self, cb: WakeCallback) -> WakeResult {
        match &mut self.source {
            A2aStreamSource::Queue {
                queue,
                wake_registry,
            } => {
                let result = wake_registry.register(cb);
                if result == WakeResult::Successful && (!queue.is_empty() || queue.is_closed()) {
                    wake_registry.fire();
                }
                result
            }
            A2aStreamSource::SseIterator { inner } => inner.wake(cb),
            A2aStreamSource::SseFuture { .. } => WakeResult::NotSupported,
        }
    }

    fn wake_send(&mut self, cb: SendWakeCallback) -> WakeResult {
        match &mut self.source {
            A2aStreamSource::Queue {
                queue,
                wake_registry,
            } => {
                wake_registry.register_send(cb);
                if !queue.is_empty() || queue.is_closed() {
                    wake_registry.fire();
                }
                WakeResult::Successful
            }
            A2aStreamSource::SseIterator { inner } => inner.wake_send(cb),
            A2aStreamSource::SseFuture { .. } => WakeResult::NotSupported,
        }
    }

    fn drives_its_producer(&self) -> bool {
        match &self.source {
            A2aStreamSource::SseIterator { inner } => inner.drives_its_producer(),
            A2aStreamSource::Queue { .. } | A2aStreamSource::SseFuture { .. } => false,
        }
    }

    fn can_make_progress(&self) -> bool {
        match &self.source {
            A2aStreamSource::SseIterator { inner } => inner.can_make_progress(),
            A2aStreamSource::Queue { .. } | A2aStreamSource::SseFuture { .. } => true,
        }
    }

    fn announce(&mut self) {
        if let A2aStreamSource::SseIterator { inner } = &mut self.source {
            inner.announce();
        }
    }
}

/// Port trait abstracting A2A HTTP/JSON-RPC/SSE and `ConnectRPC` network operations.
#[async_trait::async_trait]
pub trait A2aTransport: Send + Sync {
    /// Discovers the remote agent's [`AgentCard`], falling back when primary returns HTTP 404.
    async fn fetch_agent_card(&self, config: &A2aConfig) -> Result<AgentCard, A2aError>;

    /// Submits a unary `tasks/send` request to the remote agent.
    async fn send_task(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTask, A2aError>;

    /// Submits an asynchronous streaming `tasks/sendSubscribe` request.
    async fn stream_task(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTaskStream, A2aError>;

    /// Opens an incremental [`A2aTaskStream`] synchronously for `Model::stream` (`ModelStreamBox`).
    ///
    /// # Errors
    ///
    /// Returns [`A2aError`] when authentication or request setup fails.
    fn open_task_stream(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTaskStream, A2aError>;

    /// Queries the current status of a remote task (`tasks/get`).
    async fn get_task(&self, config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError>;

    /// Cancels an active remote task (`tasks/cancel`).
    async fn cancel_task(&self, config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError>;
}

/// Cross-platform A2A transport built on `foundation_netio::HttpClient` and `foundation_connectrpc`.
///
/// Works on both native hosts (`NativeHttpClient`) and WebAssembly (`FetchHttpClient` via `wasm-fetch`).
pub struct FoundationNetioA2aTransport {
    client: DynNetClient,
}

impl std::fmt::Debug for FoundationNetioA2aTransport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FoundationNetioA2aTransport")
            .finish_non_exhaustive()
    }
}

impl FoundationNetioA2aTransport {
    /// Creates a transport wrapping an existing [`DynNetClient`].
    #[must_use]
    pub fn new(client: DynNetClient) -> Self {
        Self { client }
    }

    /// Creates a transport with a default platform [`DynNetClient`] configured from `config`.
    #[must_use]
    pub fn from_config(config: &A2aConfig) -> Self {
        let client = HttpClientBuilder::new()
            .connect_timeout(Duration::from_millis(config.request_timeout_ms))
            .read_timeout(Duration::from_millis(config.stream_timeout_ms))
            .build();
        Self { client }
    }

    /// Builds a `foundation_connectrpc::H1Transport` bound to the same [`DynNetClient`] for `ConnectRPC` calls.
    #[must_use]
    pub fn connect_h1_transport(&self) -> H1Transport {
        H1Transport::new(Arc::clone(&self.client))
    }

    /// Builds `ConnectRPC` [`ClientOptions`] wired with JSON codec and configured limits.
    #[must_use]
    pub fn connect_client_options(&self, config: &A2aConfig) -> ClientOptions {
        ClientOptions::new()
            .with_connect()
            .with_codec("json")
            .with_timeout(Duration::from_millis(config.request_timeout_ms))
            .with_read_max_bytes(config.max_response_bytes)
            .with_error_body_max_bytes(config.max_error_body_bytes)
    }

    fn build_headers(config: &A2aConfig, accept: &str) -> SimpleHeaders {
        let mut headers = SimpleHeaders::new();
        headers.insert(SimpleHeader::ACCEPT, vec![accept.to_string()]);
        headers.insert(
            SimpleHeader::CONTENT_TYPE,
            vec![match config.protocol {
                A2aProtocolPreference::HttpJsonRpcSse | A2aProtocolPreference::ConnectRpc => {
                    String::from("application/json")
                }
            }],
        );
        if config.protocol == A2aProtocolPreference::ConnectRpc {
            headers.insert(
                SimpleHeader::Custom(String::from("Connect-Protocol-Version")),
                vec![String::from("1")],
            );
        }
        match &config.auth_mode {
            Some(A2aAuthMode::BearerToken { token }) => {
                headers.insert(
                    SimpleHeader::AUTHORIZATION,
                    vec![format!("Bearer {}", token.expose())],
                );
            }
            Some(A2aAuthMode::ApiKeyHeader { header, key }) => {
                headers.insert(
                    SimpleHeader::Custom(header.clone()),
                    vec![key.expose().to_string()],
                );
            }
            Some(A2aAuthMode::None) | None => {}
        }
        headers
    }

    async fn fetch_card_at(
        &self,
        config: &A2aConfig,
        path: &str,
        redactor: &A2aRedactor,
    ) -> Result<Result<AgentCard, u16>, A2aError> {
        let url = config.build_url(path);
        let headers = Self::build_headers(config, "application/json");
        let req = prepared_request(SimpleMethod::GET, &url, headers, "").map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: error.to_string(),
            })
        })?;

        let response = self.client.send_async(req).await.map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: format!("agent card request failed: {error}"),
            })
        })?;

        let (status, _headers, body) = response.into_async_parts();
        let status_code: usize = status.into();
        if status_code == 404 {
            return Ok(Err(404));
        }
        if !(200..=299).contains(&status_code) {
            let err_bytes = collect_bytes_bounded(body, config.max_error_body_bytes).await;
            let body_text = redactor.redact(&String::from_utf8_lossy(&err_bytes));
            return Err(A2aError::HttpStatus {
                status: u16::try_from(status_code).unwrap_or(500),
                body: body_text,
            });
        }

        let bounded = collect_bytes_bounded(body, config.max_card_bytes.saturating_add(1)).await;
        if bounded.len() > config.max_card_bytes {
            return Err(A2aError::CardTooLarge {
                limit: config.max_card_bytes,
            });
        }
        let card = AgentCard::from_json_bytes(&bounded)?;
        Ok(Ok(card))
    }

    async fn invoke_jsonrpc_task(
        &self,
        config: &A2aConfig,
        method: &str,
        task_id: &str,
        params: Value,
    ) -> Result<A2aTask, A2aError> {
        config.validate_for_execution()?;
        let redactor = config.build_redactor();
        let rpc_req = A2aJsonRpcRequest::new(task_id, method, params);
        let body_bytes = encode_connect_json(&rpc_req)?;
        let body_text =
            std::str::from_utf8(&body_bytes).map_err(|error| A2aError::ProtocolViolation {
                message: format!("non-UTF-8 serialized A2A request: {error}"),
            })?;

        let url = config.build_url(&config.rpc_path);
        let headers = Self::build_headers(config, "application/json");
        let req =
            prepared_request(SimpleMethod::POST, &url, headers, body_text).map_err(|error| {
                redactor.redact_error(A2aError::Transport {
                    message: error.to_string(),
                })
            })?;

        let response = self.client.send_async(req).await.map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: format!("A2A {method} transport failed: {error}"),
            })
        })?;

        let (status, _headers, body) = response.into_async_parts();
        let status_code: usize = status.into();
        if !(200..=299).contains(&status_code) {
            let err_bytes = collect_bytes_bounded(body, config.max_error_body_bytes).await;
            let err_text = redactor.redact(&String::from_utf8_lossy(&err_bytes));
            return Err(A2aError::HttpStatus {
                status: u16::try_from(status_code).unwrap_or(500),
                body: err_text,
            });
        }

        let bounded =
            collect_bytes_bounded(body, config.max_response_bytes.saturating_add(1)).await;
        if bounded.len() > config.max_response_bytes {
            return Err(A2aError::ProtocolViolation {
                message: format!(
                    "A2A {method} response exceeds max_response_bytes ({})",
                    config.max_response_bytes
                ),
            });
        }

        let envelope = decode_connect_json::<A2aJsonRpcResponse>(&bounded)?;
        if let Some(rpc_err) = envelope.error {
            return Err(redactor.redact_error(A2aError::JsonRpc {
                code: rpc_err.code,
                message: rpc_err.message,
            }));
        }
        envelope.result.ok_or_else(|| A2aError::ProtocolViolation {
            message: format!("A2A {method} response contained neither result nor error"),
        })
    }

    fn build_subscribe_request(
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
        redactor: &A2aRedactor,
    ) -> Result<foundation_netio::PreparedRequest, A2aError> {
        let rpc_req = A2aJsonRpcRequest::new(
            task_id,
            "tasks/sendSubscribe",
            json!({
                "id": task_id,
                "message": message,
            }),
        );
        let body_bytes = encode_connect_json(&rpc_req)?;
        let body_text =
            std::str::from_utf8(&body_bytes).map_err(|error| A2aError::ProtocolViolation {
                message: format!("non-UTF-8 serialized A2A subscribe request: {error}"),
            })?;
        let url = config.build_url(&config.rpc_path);
        let headers = Self::build_headers(config, "text/event-stream");
        prepared_request(SimpleMethod::POST, &url, headers, body_text).map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: error.to_string(),
            })
        })
    }
}

#[async_trait::async_trait]
impl A2aTransport for FoundationNetioA2aTransport {
    #[tracing::instrument(skip(self, config), fields(base_url = %config.base_url))]
    async fn fetch_agent_card(&self, config: &A2aConfig) -> Result<AgentCard, A2aError> {
        config.validate_for_discovery()?;
        let redactor = config.build_redactor();
        match self
            .fetch_card_at(config, &config.discovery_path, &redactor)
            .await?
        {
            Ok(card) => {
                tracing::info!(agent = %card.name, "discovered A2A agent card on primary path");
                Ok(card)
            }
            Err(404) => {
                tracing::debug!(
                    fallback = %config.fallback_discovery_path,
                    "primary agent card returned 404; trying fallback path"
                );
                match self
                    .fetch_card_at(config, &config.fallback_discovery_path, &redactor)
                    .await?
                {
                    Ok(card) => {
                        tracing::info!(agent = %card.name, "discovered A2A agent card on fallback path");
                        Ok(card)
                    }
                    Err(status) => Err(A2aError::DiscoveryFailed {
                        message: format!(
                            "primary ({}) and fallback ({}) discovery paths returned HTTP {status}",
                            config.discovery_path, config.fallback_discovery_path
                        ),
                    }),
                }
            }
            Err(status) => Err(A2aError::DiscoveryFailed {
                message: format!("agent card discovery returned HTTP {status}"),
            }),
        }
    }

    #[tracing::instrument(skip(self, config, message), fields(task_id = %task_id))]
    async fn send_task(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTask, A2aError> {
        self.invoke_jsonrpc_task(
            config,
            "tasks/send",
            task_id,
            json!({
                "id": task_id,
                "message": message,
            }),
        )
        .await
    }

    #[tracing::instrument(skip(self, config, message), fields(task_id = %task_id))]
    async fn stream_task(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTaskStream, A2aError> {
        config.validate_for_execution()?;
        let redactor = config.build_redactor();
        let req = Self::build_subscribe_request(config, task_id, message, &redactor)?;
        let sse_stream = self.client.send_sse_async(req).await.map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: format!("A2A tasks/sendSubscribe failed: {error}"),
            })
        })?;
        Ok(A2aTaskStream::from_sse_future_stream(sse_stream, config))
    }

    #[tracing::instrument(skip(self, config, message), fields(task_id = %task_id))]
    fn open_task_stream(
        &self,
        config: &A2aConfig,
        task_id: &str,
        message: &A2aMessage,
    ) -> Result<A2aTaskStream, A2aError> {
        config.validate_for_execution()?;
        let redactor = config.build_redactor();
        let req = Self::build_subscribe_request(config, task_id, message, &redactor)?;
        let sse_iter = self.client.send_sse(req).map_err(|error| {
            redactor.redact_error(A2aError::Transport {
                message: format!("A2A tasks/sendSubscribe stream failed: {error}"),
            })
        })?;
        Ok(A2aTaskStream::from_sse_iterator(sse_iter, config))
    }

    #[tracing::instrument(skip(self, config), fields(task_id = %task_id))]
    async fn get_task(&self, config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError> {
        self.invoke_jsonrpc_task(config, "tasks/get", task_id, json!({ "id": task_id }))
            .await
    }

    #[tracing::instrument(skip(self, config), fields(task_id = %task_id))]
    async fn cancel_task(&self, config: &A2aConfig, task_id: &str) -> Result<A2aTask, A2aError> {
        self.invoke_jsonrpc_task(config, "tasks/cancel", task_id, json!({ "id": task_id }))
            .await
    }
}
