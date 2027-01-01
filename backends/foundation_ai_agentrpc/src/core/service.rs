//! The `AgentService` handlers over the core traits.
//!
//! WHY: one handler set serves every host. The handlers see a model catalog,
//! an instance registry and the checked caller, and nothing else.
//!
//! WHAT: [`AgentRpcService`] implements the generated `AgentService` trait,
//! [`agent_router`] registers it on a connectrpc `Router`, and
//! `GetCapabilities` reports the model kinds and limits of the host.
//!
//! HOW: the auth interceptor has already checked the call and put the
//! [`Principal`] into the call context. A handler turns it into a [`Caller`]
//! and calls the registry. A streamed turn goes out event by event.

use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Poll};

use buffa::Message;
use foundation_auth::client_auth::Principal;
use foundation_connectrpc::{
    ConnectError, ConnectResult, ErrorDetail, Request, Response, Router, RpcCtx,
};
use foundation_connectrpc_auth::{get_auth_artifact, get_auth_info};
use foundation_errstacks::ErrorTrace;
use futures::{channel::oneshot, future::BoxFuture, Stream, StreamExt};

use crate::core::config::{RegistryConfig, TurnLimits};
#[cfg(any(
    feature = "multi",
    feature = "worker",
    feature = "dst",
    feature = "model",
    feature = "v2"
))]
use crate::core::model::decision::{
    decide_request_from_wire, decide_response_to_wire, map_decision_error, DecisionCatalog,
    EmptyDecisionCatalog,
};
use crate::core::model::{Device, ModelCapabilities, ModelCatalog, ModelKind};
use crate::core::registry::{
    Caller, InstanceInfo, InstanceRegistry, ScopePolicy, TextDelivery, TurnEventStream,
};
use crate::error::{AgentRpcError, AgentRpcResult};
use crate::proto::v1::agent_service::{register_agent_service, AgentService};
use crate::proto::v1::{
    self as pb, ChatRequest, ChatResponse, CreateInstanceRequest, DecideRequest, DecideResponse,
    DestroyInstanceRequest, DestroyInstanceResponse, GetCapabilitiesRequest,
    GetCapabilitiesResponse, HealthRequest, HealthResponse, InstanceInfo as PbInstanceInfo,
    InstanceLimits, ListInstancesRequest, ListInstancesResponse, ModelDescriptor, ModelInfo,
    ModelKindSupport, ModelSelectionError,
};

/// The wire event stream of one turn (the generated trait's shape).
type WireTurnEventStream =
    std::pin::Pin<Box<dyn futures::Stream<Item = ConnectResult<pb::TurnEvent>> + Send>>;

/// `AgentService` over the core traits.
pub struct AgentRpcService {
    registry: Arc<dyn InstanceRegistry>,
    catalog: Arc<dyn ModelCatalog>,
    #[cfg(any(
        feature = "multi",
        feature = "worker",
        feature = "dst",
        feature = "model",
        feature = "v2"
    ))]
    decision_catalog: Arc<dyn DecisionCatalog>,
    config: RegistryConfig,
    turns: TurnLimits,
    turn_spawner: Option<TurnSpawner>,
    protocols: Vec<String>,
    auth_modes: Vec<String>,
    host_kind: String,
}

impl std::fmt::Debug for AgentRpcService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AgentRpcService")
            .field("host_kind", &self.host_kind)
            .field("config", &self.config)
            .field("turns", &self.turns)
            .finish_non_exhaustive()
    }
}

impl AgentRpcService {
    /// Serve `registry`'s instances and `catalog`'s models.
    #[must_use]
    pub fn new(
        registry: Arc<dyn InstanceRegistry>,
        catalog: Arc<dyn ModelCatalog>,
        config: RegistryConfig,
        turns: TurnLimits,
        protocols: Vec<String>,
        auth_modes: Vec<String>,
        host_kind: impl Into<String>,
    ) -> Self {
        Self {
            registry,
            catalog,
            #[cfg(any(
                feature = "multi",
                feature = "worker",
                feature = "dst",
                feature = "model",
                feature = "v2"
            ))]
            decision_catalog: Arc::new(EmptyDecisionCatalog),
            config,
            turns,
            turn_spawner: None,
            protocols,
            auth_modes,
            host_kind: host_kind.into(),
        }
    }

    /// Install the task scheduler on the host that runs the model.
    #[cfg(any(
        all(feature = "multi", not(target_family = "wasm")),
        all(feature = "worker", target_family = "wasm")
    ))]
    pub(crate) fn with_turn_spawner(mut self, spawn: TurnSpawner) -> Self {
        if self.turns.model_disconnect_policy
            == crate::core::config::ModelDisconnectPolicy::Continue
        {
            self.turn_spawner = Some(spawn);
        }
        self
    }

    /// The registry this service operates on.
    #[must_use]
    pub fn registry(&self) -> &Arc<dyn InstanceRegistry> {
        &self.registry
    }

    /// The catalog that this service reports and serves.
    #[must_use]
    pub fn catalog(&self) -> &Arc<dyn ModelCatalog> {
        &self.catalog
    }

    /// Attach a System One [`DecisionCatalog`] to serve `AgentService::Decide`.
    #[cfg(any(
        feature = "multi",
        feature = "worker",
        feature = "dst",
        feature = "model",
        feature = "v2"
    ))]
    #[must_use]
    pub fn with_decision_catalog(mut self, decision_catalog: Arc<dyn DecisionCatalog>) -> Self {
        self.decision_catalog = decision_catalog;
        self
    }

    /// The decision catalog that this service reports and serves.
    #[cfg(any(
        feature = "multi",
        feature = "worker",
        feature = "dst",
        feature = "model",
        feature = "v2"
    ))]
    #[must_use]
    pub fn decision_catalog(&self) -> &Arc<dyn DecisionCatalog> {
        &self.decision_catalog
    }
}

/// The caller of one checked call.
fn caller(ctx: &RpcCtx, policy: ScopePolicy) -> AgentRpcResult<Caller> {
    let principal = get_auth_artifact::<Principal>(ctx)
        .cloned()
        .ok_or_else(|| AgentRpcError::Auth("the auth provider set no principal".to_string()))?;
    Ok(policy.caller(principal))
}

/// A `Router` with every `AgentService` procedure registered.
#[must_use]
pub fn agent_router(service: Arc<AgentRpcService>) -> Router {
    let mut router = Router::new();
    register_agent_service(&mut router, service);
    router
}

impl AgentService for AgentRpcService {
    fn health(
        &self,
        ctx: RpcCtx,
        _request: Request<HealthRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<HealthResponse>>> + Send {
        let registry = Arc::clone(&self.registry);
        let capabilities = self.catalog.capabilities();
        let policy = self.config.scope_policy;
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            let instances = registry
                .count(&caller)
                .await
                .map_err(|error| trace_rpc_error(&error))?;
            let models = capabilities
                .models
                .iter()
                .map(|model| ModelInfo {
                    name: model.name.clone(),
                    kind: model.kind.to_enum_value(),
                    device: device_field(model.device),
                    ..Default::default()
                })
                .collect();
            Ok(Response::new(HealthResponse {
                status: "serving".into(),
                models,
                instances: u32::try_from(instances).unwrap_or(u32::MAX),
                ..Default::default()
            }))
        }
    }

    fn get_capabilities(
        &self,
        ctx: RpcCtx,
        _request: Request<GetCapabilitiesRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<GetCapabilitiesResponse>>> + Send
    {
        let mut capabilities = self.catalog.capabilities();
        #[cfg(any(
            feature = "multi",
            feature = "worker",
            feature = "dst",
            feature = "model",
            feature = "v2"
        ))]
        {
            let decision_models = self.decision_catalog.list_decision_models();
            if !decision_models.is_empty() {
                let mut devices = Vec::new();
                for model in &decision_models {
                    if !devices.contains(&model.device) {
                        devices.push(model.device);
                    }
                }
                capabilities.kinds.push(crate::core::model::KindSupport {
                    kind: ModelKind::Decision,
                    devices,
                });
                capabilities.models.extend(decision_models);
            }
        }
        let protocols = self.protocols.clone();
        let auth_modes = self.auth_modes.clone();
        let host_kind = self.host_kind.clone();
        let config = self.config.clone();
        let turns = self.turns.clone();
        async move {
            // The auth interceptor already checked the call. This call also
            // proves that the caller is a known principal, as the other calls
            // require.
            if get_auth_info(&ctx).is_none() {
                return Err(rpc_error(&AgentRpcError::Auth(
                    "no authenticated caller".to_string(),
                )));
            }
            Ok(Response::new(GetCapabilitiesResponse {
                model_kinds: capabilities
                    .kinds
                    .iter()
                    .map(|support| ModelKindSupport {
                        kind: support.kind.to_enum_value(),
                        devices: support
                            .devices
                            .iter()
                            .map(|device| device.to_wire())
                            .collect(),
                        ..Default::default()
                    })
                    .collect(),
                models: capabilities
                    .models
                    .iter()
                    .map(|model| ModelDescriptor {
                        name: model.name.clone(),
                        kind: model.kind.to_enum_value(),
                        device: device_field(model.device),
                        state: buffa::EnumValue::Known(model.state.to_wire()),
                        ..Default::default()
                    })
                    .collect(),
                protocols,
                auth_modes,
                limits: Some(InstanceLimits {
                    max_instances: u32::try_from(config.max_instances).unwrap_or(u32::MAX),
                    max_name_len: u32::try_from(config.max_name_len).unwrap_or(u32::MAX),
                    max_prompt_bytes: u32::try_from(turns.max_prompt_bytes).unwrap_or(u32::MAX),
                    ..Default::default()
                })
                .into(),
                host_kind,
                ..Default::default()
            }))
        }
    }

    fn create_instance(
        &self,
        ctx: RpcCtx,
        request: Request<CreateInstanceRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<PbInstanceInfo>>> + Send {
        let registry = Arc::clone(&self.registry);
        let capabilities = self.catalog.capabilities();
        let policy = self.config.scope_policy;
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            let request = request.msg;
            let spec = crate::core::registry::InstanceSpec::from_wire(&request)
                .map_err(|error| create_error(error.current_context(), &request, &capabilities))?;
            let info = registry
                .create(&caller, spec)
                .await
                .map_err(|error| create_error(error.current_context(), &request, &capabilities))?;
            Ok(Response::new(instance_info(info)))
        }
    }

    fn list_instances(
        &self,
        ctx: RpcCtx,
        request: Request<ListInstancesRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<ListInstancesResponse>>> + Send
    {
        let registry = Arc::clone(&self.registry);
        let policy = self.config.scope_policy;
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            let request = request.msg;
            let page = registry
                .list(
                    &caller,
                    request.page_size,
                    Some(request.page_token.as_str()),
                )
                .await
                .map_err(|error| trace_rpc_error(&error))?;
            Ok(Response::new(ListInstancesResponse {
                instances: page.items.into_iter().map(instance_info).collect(),
                next_page_token: page.next_token.unwrap_or_default(),
                ..Default::default()
            }))
        }
    }

    fn destroy_instance(
        &self,
        ctx: RpcCtx,
        request: Request<DestroyInstanceRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<DestroyInstanceResponse>>> + Send
    {
        let registry = Arc::clone(&self.registry);
        let policy = self.config.scope_policy;
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            registry
                .destroy(&caller, &request.msg.name)
                .await
                .map_err(|error| trace_rpc_error(&error))?;
            Ok(Response::new(DestroyInstanceResponse::default()))
        }
    }

    fn chat(
        &self,
        ctx: RpcCtx,
        request: Request<ChatRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<ChatResponse>>> + Send {
        let registry = Arc::clone(&self.registry);
        let policy = self.config.scope_policy;
        let limit = self.turns.max_unary_reply_bytes;
        let spawn = self.turn_spawner.clone();
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            check_caller_waits(&ctx)?;
            let continuation =
                register_continuation(spawn).map_err(|error| trace_rpc_error(&error))?;
            let request = request.msg;
            let stream = registry
                .start_turn_as(
                    &caller,
                    &request.instance,
                    request.prompt,
                    TextDelivery::Delta,
                )
                .await
                .map_err(|error| trace_rpc_error(&error))?;
            let mut stream = ResponseTurn::new(stream, continuation);
            let mut text = String::new();
            let mut usage = pb::Usage::default();
            let mut message_count = 0_u64;
            let mut finished = false;
            while let Some(event) = stream.next().await {
                let event = event.map_err(|error| trace_rpc_error(&error))?;
                match event.event {
                    Some(pb::__buffa::oneof::turn_event::Event::Text(chunk)) => {
                        text.push_str(&chunk);
                        if text.len() > limit {
                            stream.cancel_on_drop();
                            return Err(rpc_error(&AgentRpcError::ReplyTooLarge(limit)));
                        }
                    }
                    Some(pb::__buffa::oneof::turn_event::Event::Failed(failed)) => {
                        return Err(rpc_error(&AgentRpcError::Inference(failed.message)));
                    }
                    Some(pb::__buffa::oneof::turn_event::Event::Done(done)) => {
                        usage = done.usage.into_option().unwrap_or_default();
                        message_count = done.message_count;
                        finished = true;
                        break;
                    }
                    _ => {}
                }
            }
            if !finished {
                return Err(rpc_error(&AgentRpcError::Inference(
                    "the turn ended without a result".to_string(),
                )));
            }
            Ok(Response::new(ChatResponse {
                text,
                usage: usage.into(),
                message_count,
                ..Default::default()
            }))
        }
    }

    fn chat_stream(
        &self,
        ctx: RpcCtx,
        request: Request<ChatRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<WireTurnEventStream>> + Send {
        let registry = Arc::clone(&self.registry);
        let policy = self.config.scope_policy;
        let spawn = self.turn_spawner.clone();
        async move {
            let caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            check_caller_waits(&ctx)?;
            let continuation =
                register_continuation(spawn).map_err(|error| trace_rpc_error(&error))?;
            let request = request.msg;
            let stream = registry
                .start_turn(&caller, &request.instance, request.prompt)
                .await
                .map_err(|error| trace_rpc_error(&error))?;
            let stream = ResponseTurn::new(stream, continuation);
            Ok(Box::pin(ConnectTurnEvents { inner: stream }) as WireTurnEventStream)
        }
    }

    #[cfg(any(
        feature = "multi",
        feature = "worker",
        feature = "dst",
        feature = "model",
        feature = "v2"
    ))]
    fn decide(
        &self,
        ctx: RpcCtx,
        request: Request<DecideRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<DecideResponse>>> + Send {
        let decision_catalog = Arc::clone(&self.decision_catalog);
        let policy = self.config.scope_policy;
        async move {
            let _caller = caller(&ctx, policy).map_err(|error| trace_rpc_error(&error))?;
            check_caller_waits(&ctx)?;
            let req = request.msg;
            if req.model.trim().is_empty() {
                return Err(rpc_error(&AgentRpcError::InvalidArgument(
                    "decide request requires a non-empty model name".to_string(),
                )));
            }
            let domain_req =
                decide_request_from_wire(&req).map_err(|error| trace_rpc_error(&error))?;
            let model_id = foundation_ai::types::ModelId::from(req.model.as_str());
            let model = decision_catalog
                .resolve_decision(&model_id)
                .map_err(|error| trace_rpc_error(&error))?;
            let domain_resp = model
                .decide(domain_req)
                .await
                .map_err(|err| rpc_error(&map_decision_error(err)))?;
            Ok(Response::new(decide_response_to_wire(domain_resp)))
        }
    }

    #[cfg(not(any(
        feature = "multi",
        feature = "worker",
        feature = "dst",
        feature = "model",
        feature = "v2"
    )))]
    fn decide(
        &self,
        _ctx: RpcCtx,
        _request: Request<DecideRequest>,
    ) -> impl std::future::Future<Output = ConnectResult<Response<DecideResponse>>> + Send {
        async move {
            Err(rpc_error(&AgentRpcError::Unsupported(
                "decision models are not enabled in this build".to_string(),
            )))
        }
    }
}

fn check_caller_waits(ctx: &RpcCtx) -> ConnectResult<()> {
    if ctx.is_canceled() {
        return Err(
            ConnectError::new(foundation_connectrpc::Code::Canceled, "turn canceled").into(),
        );
    }
    Ok(())
}

type TurnSpawner = Arc<dyn Fn(BoxFuture<'static, ()>) -> AgentRpcResult<()> + Send + Sync>;

fn register_continuation(
    spawner: Option<TurnSpawner>,
) -> AgentRpcResult<Option<oneshot::Sender<TurnEventStream>>> {
    let Some(spawn) = spawner else {
        return Ok(None);
    };
    let (send, receive) = oneshot::channel::<TurnEventStream>();
    spawn(Box::pin(async move {
        if let Ok(mut turn) = receive.await {
            while let Some(event) = turn.next().await {
                if let Err(error) = event {
                    tracing::warn!(%error, "accepted turn failed after disconnect");
                    break;
                }
            }
        }
    }))?;
    Ok(Some(send))
}

/// Keep one guarded turn with its response until the response disconnects.
struct ResponseTurn {
    inner: Option<TurnEventStream>,
    continuation: Option<oneshot::Sender<TurnEventStream>>,
}

impl ResponseTurn {
    fn new(inner: TurnEventStream, continuation: Option<oneshot::Sender<TurnEventStream>>) -> Self {
        Self {
            inner: Some(inner),
            continuation,
        }
    }

    fn cancel_on_drop(&mut self) {
        self.continuation = None;
    }
}

impl Stream for ResponseTurn {
    type Item = AgentRpcResult<pb::TurnEvent>;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        use pb::__buffa::oneof::turn_event::Event;

        let this = self.get_mut();
        let Some(inner) = &mut this.inner else {
            return Poll::Ready(None);
        };
        let next = inner.as_mut().poll_next(cx);
        let ended = match &next {
            Poll::Ready(Some(Ok(event))) => {
                matches!(&event.event, Some(Event::Done(_) | Event::Failed(_)))
            }
            Poll::Ready(_) => true,
            Poll::Pending => false,
        };
        if ended {
            this.continuation = None;
            this.inner = None;
        }
        next
    }
}

impl Drop for ResponseTurn {
    fn drop(&mut self) {
        if let (Some(continuation), Some(turn)) = (self.continuation.take(), self.inner.take()) {
            // If the host stopped, dropping the returned turn aborts it.
            let _ = continuation.send(turn);
        }
    }
}

/// The wire stream of one turn.
struct ConnectTurnEvents {
    inner: ResponseTurn,
}

impl futures::Stream for ConnectTurnEvents {
    type Item = ConnectResult<pb::TurnEvent>;

    fn poll_next(
        self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<Self::Item>> {
        let stream = std::pin::Pin::new(&mut self.get_mut().inner);
        match futures::Stream::poll_next(stream, cx) {
            std::task::Poll::Ready(Some(Ok(event))) => std::task::Poll::Ready(Some(Ok(event))),
            std::task::Poll::Ready(Some(Err(error))) => {
                std::task::Poll::Ready(Some(Err(trace_rpc_error(&error))))
            }
            std::task::Poll::Ready(None) => std::task::Poll::Ready(None),
            std::task::Poll::Pending => std::task::Poll::Pending,
        }
    }
}

fn device_field(device: Device) -> buffa::MessageField<pb::Device, buffa::Inline<pb::Device>> {
    device.to_wire().into()
}

fn instance_info(info: InstanceInfo) -> PbInstanceInfo {
    PbInstanceInfo {
        name: info.name,
        model: info.model,
        created_unix_ms: info.created_unix_ms,
        turns: info.turns,
        kind: info.kind.to_enum_value(),
        device: device_field(info.device),
        ..Default::default()
    }
}

/// The wire error for `err`, logged at the boundary.
fn rpc_error(err: &AgentRpcError) -> ErrorTrace<ConnectError> {
    tracing::debug!(code = err.code().as_str(), error = %err, "rpc error");
    err.clone().into()
}

/// The wire error of a core result.
fn trace_rpc_error(error: &ErrorTrace<AgentRpcError>) -> ErrorTrace<ConnectError> {
    rpc_error(error.current_context())
}

/// The wire error of a failed model selection, with the detail message
/// (proto.md section 5).
fn selection_error(
    error: &AgentRpcError,
    request: &CreateInstanceRequest,
    capabilities: &ModelCapabilities,
) -> ErrorTrace<ConnectError> {
    tracing::debug!(code = error.code().as_str(), error = %error, "model selection failed");
    let requested_device: buffa::MessageField<pb::Device, buffa::Inline<pb::Device>> =
        match request.device.as_option() {
            Some(device) => Some(device.clone()).into(),
            None => buffa::MessageField::default(),
        };
    let detail = ModelSelectionError {
        requested_model: request.model.clone(),
        requested_kind: request.kind,
        requested_device,
        supported: capabilities
            .kinds
            .iter()
            .map(|support| ModelKindSupport {
                kind: support.kind.to_enum_value(),
                devices: support
                    .devices
                    .iter()
                    .map(|device| device.to_wire())
                    .collect(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let mut wire = ConnectError::from(error.clone());
    wire.add_detail(ErrorDetail::from_raw(
        ModelSelectionError::TYPE_URL,
        detail.encode_to_vec(),
    ));
    ErrorTrace::new(wire)
}

/// The wire error of a failed `CreateInstance`.
///
/// A selection failure carries the `ModelSelectionError` detail; every other
/// failure keeps its own code and message.
fn create_error(
    error: &AgentRpcError,
    request: &CreateInstanceRequest,
    capabilities: &ModelCapabilities,
) -> ErrorTrace<ConnectError> {
    if matches!(error, AgentRpcError::ModelSelection { .. }) {
        selection_error(error, request, capabilities)
    } else {
        rpc_error(error)
    }
}
