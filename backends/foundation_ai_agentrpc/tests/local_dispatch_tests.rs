//! The same-isolate local dispatch and the strict external path (issue #1367).
//!
//! WHAT: one `AgentService` router behind the real `ClientAuthInterceptor`.
//! The local path puts a checked `AuthInfo` into the request, so the
//! interceptor keeps it and never runs the transport providers. The external
//! path carries only a forged `EWE-FORWARDED-PRINCIPAL` header, so the real
//! `SignedSecretAuth` finds no credential and rejects the call.
//!
//! HOW: the router dispatches over an in-memory request, as the Worker's
//! `dispatch_local` does. No socket, no Cloudflare binding.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use buffa::Message;
use foundation_ai_agentrpc::core::config::{RegistryConfig, TurnLimits};
use foundation_ai_agentrpc::core::local::{local_auth_info, local_principal};
use foundation_ai_agentrpc::core::model::{
    AgentRpcFuture, Device, KindSupport, LoadState, ModelCapabilities, ModelCatalog,
    ModelDescriptor, ModelHandle, ModelKind, ModelRequest, SelectionError,
};
use foundation_ai_agentrpc::core::registry::{
    Caller, InstanceInfo, InstanceRegistry, InstanceSpec, Page, TurnEventStream,
};
use foundation_ai_agentrpc::core::service::AgentRpcService;
use foundation_ai_agentrpc::proto::v1 as pb;
use foundation_ai_agentrpc::proto::v1::agent_service::register_agent_service;
use foundation_ai_agentrpc::AgentRpcError;
use foundation_auth::client_auth::{AccessPolicy, SignedSecretAuth, FORWARDED_PRINCIPAL_HEADER};
use foundation_auth::secret::{SecretDomain, SecretVerifier, SigningKey, VerifyPolicy};
use foundation_auth::trust::{MemoryTrustStore, TrustConfig, TrustedClients};
use foundation_connectrpc::{Interceptor, Router};
use foundation_connectrpc_auth::ClientAuthInterceptor;
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::shared::http::{
    Extensions, Proto, SendSafeBody, SimpleHeader, SimpleIncomingRequest, SimpleMethod,
    SimpleOutgoingResponse,
};

const PROCEDURE_GET_CAPABILITIES: &str = "/ewe.agent_rpc.v1.AgentService/GetCapabilities";
const PROCEDURE_CREATE_INSTANCE: &str = "/ewe.agent_rpc.v1.AgentService/CreateInstance";
const PROCEDURE_CHAT_STREAM: &str = "/ewe.agent_rpc.v1.AgentService/ChatStream";

const UNARY: &str = "application/proto";
const STREAM: &str = "application/connect+proto";

#[test]
fn only_the_agent_paths_route_to_the_agent_host() {
    // Oracle: issue #1368. The sandbox Durable Object routes every service
    // path and the liveness path to the agent host, and the sandbox control
    // paths to its own control plane.
    use foundation_ai_agentrpc::core::paths::{is_agent_path, SERVICE_PATHS};
    for path in SERVICE_PATHS {
        assert!(is_agent_path(path), "{path} is an agent path");
    }
    assert!(
        is_agent_path("/healthz"),
        "the liveness path is an agent path"
    );
    assert!(
        !is_agent_path("/ewe.sandbox.control.v1.SandboxService/Create"),
        "a sandbox control path stays with the sandbox control plane"
    );
    assert!(!is_agent_path(
        "/ewe.sandbox.control.v1.SandboxService/Exec"
    ));
}

/// One instance, in memory.
#[derive(Default)]
struct FakeRegistry {
    instances: Mutex<BTreeMap<String, InstanceInfo>>,
}

impl InstanceRegistry for FakeRegistry {
    fn create<'a>(
        &'a self,
        _caller: &'a Caller,
        spec: InstanceSpec,
    ) -> AgentRpcFuture<'a, InstanceInfo> {
        Box::pin(async move {
            let info = InstanceInfo {
                name: spec.name.clone(),
                model: "mock".into(),
                kind: ModelKind::Api,
                device: Device::Remote,
                created_unix_ms: 1,
                turns: 0,
            };
            self.instances
                .lock()
                .unwrap()
                .insert(spec.name, info.clone());
            Ok(info)
        })
    }

    fn get<'a>(&'a self, _caller: &'a Caller, name: &'a str) -> AgentRpcFuture<'a, InstanceInfo> {
        Box::pin(async move {
            self.instances
                .lock()
                .unwrap()
                .get(name)
                .cloned()
                .ok_or_else(|| AgentRpcError::InstanceNotFound(name.to_string()).into())
        })
    }

    fn list<'a>(
        &'a self,
        _caller: &'a Caller,
        _page_size: u32,
        _page_token: Option<&'a str>,
    ) -> AgentRpcFuture<'a, Page<InstanceInfo>> {
        Box::pin(async move {
            Ok(Page {
                items: self.instances.lock().unwrap().values().cloned().collect(),
                next_token: None,
            })
        })
    }

    fn destroy<'a>(&'a self, _caller: &'a Caller, name: &'a str) -> AgentRpcFuture<'a, ()> {
        Box::pin(async move {
            self.instances
                .lock()
                .unwrap()
                .remove(name)
                .map(|_| ())
                .ok_or_else(|| AgentRpcError::InstanceNotFound(name.to_string()).into())
        })
    }

    fn start_turn<'a>(
        &'a self,
        _caller: &'a Caller,
        name: &'a str,
        _prompt: String,
    ) -> AgentRpcFuture<'a, TurnEventStream> {
        Box::pin(async move {
            if !self.instances.lock().unwrap().contains_key(name) {
                return Err(AgentRpcError::InstanceNotFound(name.to_string()).into());
            }
            let text = pb::TurnEvent {
                event: Some(pb::__buffa::oneof::turn_event::Event::Text(
                    "hello from the local host".to_string(),
                )),
                ..Default::default()
            };
            let done = pb::TurnEvent {
                event: Some(pb::__buffa::oneof::turn_event::Event::from(pb::TurnDone {
                    message_count: 2,
                    ..Default::default()
                })),
                ..Default::default()
            };
            Ok(Box::pin(futures::stream::iter(vec![Ok(text), Ok(done)])) as TurnEventStream)
        })
    }

    fn count<'a>(&'a self, _caller: &'a Caller) -> AgentRpcFuture<'a, u64> {
        Box::pin(async move {
            Ok(u64::try_from(self.instances.lock().unwrap().len()).unwrap_or(u64::MAX))
        })
    }
}

struct FakeCatalog;

impl ModelCatalog for FakeCatalog {
    fn capabilities(&self) -> ModelCapabilities {
        ModelCapabilities {
            kinds: vec![KindSupport {
                kind: ModelKind::Api,
                devices: vec![Device::Remote],
            }],
            models: vec![ModelDescriptor {
                name: "mock".into(),
                kind: ModelKind::Api,
                device: Device::Remote,
                state: LoadState::Remote,
            }],
        }
    }

    fn resolve<'a>(&'a self, _request: &'a ModelRequest) -> AgentRpcFuture<'a, ModelHandle> {
        // The local calls in this test never run a model: the registry is a
        // fake and its turn returns a scripted event. A resolve therefore
        // answers a selection error rather than assemble a provider.
        Box::pin(async move {
            Err(AgentRpcError::ModelSelection {
                code: SelectionError::NotFound,
                detail: "the fake catalog runs no model".to_string(),
            }
            .into())
        })
    }
}

/// The router behind the real external provider.
async fn router() -> Result<Router, String> {
    let ctx = Ctx::host();
    // The signing key reads its entropy from the environment bundle.
    let _ = foundation_core::env::install(&ctx, foundation_core::env::system);
    let trust = TrustedClients::open(
        Arc::new(MemoryTrustStore::new()),
        &ctx,
        TrustConfig::default(),
    )
    .await
    .map_err(|error| format!("the in-memory trust store: {error}"))?;
    let verifying = SigningKey::generate_ed25519(&ctx, None)
        .map_err(|error| format!("a test signing key: {error}"))?
        .verifying_key()
        .clone();
    let verifier = SecretVerifier::new(
        SecretDomain::AGENT_RPC,
        vec![verifying],
        ctx.clone(),
        VerifyPolicy::access("https://local.test".to_string()),
    );
    let provider: Arc<dyn foundation_auth::client_auth::ClientAuth> = Arc::new(
        SignedSecretAuth::new(verifier, trust, AccessPolicy::default()),
    );
    let interceptor: Arc<dyn Interceptor> = Arc::new(ClientAuthInterceptor::new(provider));
    let service = Arc::new(AgentRpcService::new(
        Arc::new(FakeRegistry::default()),
        Arc::new(FakeCatalog),
        RegistryConfig::default(),
        TurnLimits::default(),
        vec!["connect".into()],
        vec!["signed-secret".into()],
        "test",
    ));
    let mut router = Router::new().with_global_interceptors(vec![interceptor]);
    register_agent_service(&mut router, service);
    Ok(router)
}

/// One request over the in-memory request type.
fn request(
    path: &str,
    content_type: &str,
    body: Vec<u8>,
    extensions: Extensions,
    extra_headers: &[(&str, &str)],
) -> SimpleIncomingRequest {
    // The router looks up the request URL as a Connect procedure path, not as
    // an absolute URL (the Cloudflare bridge has the same rule, issue #988).
    let mut builder = SimpleIncomingRequest::builder()
        .with_plain_url(path)
        .with_proto(Proto::HTTP11)
        .with_method(SimpleMethod::POST)
        .add_header_raw(SimpleHeader::CONTENT_TYPE, content_type)
        .with_body(SendSafeBody::Bytes(body))
        .with_extensions(extensions);
    for &(name, value) in extra_headers {
        builder = builder.add_header_raw(SimpleHeader::custom(name), value);
    }
    builder.build().expect("the request builds")
}

/// One Connect server-stream request envelope.
fn envelope(message: &impl Message) -> Vec<u8> {
    let payload = message.encode_to_vec();
    let mut out = Vec::with_capacity(5 + payload.len());
    out.push(0);
    out.extend_from_slice(&(u32::try_from(payload.len()).unwrap_or(u32::MAX)).to_be_bytes());
    out.extend_from_slice(&payload);
    out
}

/// The data frames of one Connect stream body.
fn frames(body: &[u8]) -> Vec<pb::TurnEvent> {
    let mut events = Vec::new();
    let mut at = 0;
    while body.len() >= at + 5 {
        let flags = body[at];
        let length =
            u32::from_be_bytes([body[at + 1], body[at + 2], body[at + 3], body[at + 4]]) as usize;
        let start = at + 5;
        let end = start + length;
        if body.len() < end {
            break;
        }
        if flags & 0x02 == 0 && flags & 0x01 == 0 {
            if let Ok(event) = pb::TurnEvent::decode_from_slice(&body[start..end]) {
                events.push(event);
            }
        }
        at = end;
    }
    events
}

fn status(response: &SimpleOutgoingResponse) -> usize {
    response.status.clone().into_usize()
}

fn body(response: SimpleOutgoingResponse) -> Vec<u8> {
    match response.body {
        Some(SendSafeBody::Bytes(bytes)) => bytes,
        Some(SendSafeBody::Text(text)) => text.into_bytes(),
        _ => Vec::new(),
    }
}

#[valtron_test(threads = 4)]
async fn a_local_call_with_a_principal_answers() {
    // Oracle: the local path puts a checked principal into the request, so the
    // interceptor keeps it and `GetCapabilities` answers.
    let handler = router().await.expect("the router builds").into_handler();
    let mut extensions = Extensions::new();
    extensions.insert(local_auth_info(
        PROCEDURE_GET_CAPABILITIES,
        local_principal("worker-isolate"),
    ));
    let request = request(
        PROCEDURE_GET_CAPABILITIES,
        UNARY,
        pb::GetCapabilitiesRequest::default().encode_to_vec(),
        extensions,
        &[],
    );
    let response = handler.dispatch(Ctx::host(), request).await;
    assert_eq!(status(&response), 200, "the local call is accepted");
    let answer =
        pb::GetCapabilitiesResponse::decode_from_slice(&body(response)).expect("a typed answer");
    assert_eq!(answer.models.len(), 1, "the local caller sees the catalog");
    assert_eq!(answer.models[0].name, "mock");
}

#[valtron_test(threads = 4)]
async fn an_external_forged_forwarded_header_is_refused() {
    // Oracle: the external providers do not read `EWE-FORWARDED-PRINCIPAL`.
    // A request with only that header has no credential, so the call fails.
    let handler = router().await.expect("the router builds").into_handler();
    let request = request(
        PROCEDURE_GET_CAPABILITIES,
        UNARY,
        pb::GetCapabilitiesRequest::default().encode_to_vec(),
        Extensions::new(),
        &[(FORWARDED_PRINCIPAL_HEADER, "victim")],
    );
    let response = handler.dispatch(Ctx::host(), request).await;
    assert_eq!(
        status(&response),
        401,
        "a forged forwarded header is not a credential"
    );
}

#[valtron_test(threads = 4)]
async fn a_local_turn_streams_an_answer() {
    // Oracle: local create, local stream, and the scripted turn arrives. The
    // same isolate reaches the service without a network provider.
    let handler = router().await.expect("the router builds").into_handler();
    let create = pb::CreateInstanceRequest {
        name: "alpha".into(),
        model: "mock".into(),
        ..Default::default()
    };
    let mut extensions = Extensions::new();
    extensions.insert(local_auth_info(
        PROCEDURE_CREATE_INSTANCE,
        local_principal("worker-isolate"),
    ));
    let response = handler
        .dispatch(
            Ctx::host(),
            request(
                PROCEDURE_CREATE_INSTANCE,
                UNARY,
                create.encode_to_vec(),
                extensions,
                &[],
            ),
        )
        .await;
    assert_eq!(status(&response), 200, "the local create is accepted");

    let chat = pb::ChatRequest {
        instance: "alpha".into(),
        prompt: "say hello".into(),
        ..Default::default()
    };
    let mut extensions = Extensions::new();
    extensions.insert(local_auth_info(
        PROCEDURE_CHAT_STREAM,
        local_principal("worker-isolate"),
    ));
    let response = handler
        .dispatch(
            Ctx::host(),
            request(
                PROCEDURE_CHAT_STREAM,
                STREAM,
                envelope(&chat),
                extensions,
                &[],
            ),
        )
        .await;
    assert_eq!(status(&response), 200, "the local stream is accepted");
    let events = frames(&body(response));
    assert!(
        events.iter().any(|event| matches!(
            event.event,
            Some(pb::__buffa::oneof::turn_event::Event::Text(ref text))
                if text == "hello from the local host"
        )),
        "the scripted turn arrives as a text event: {events:?}"
    );
    assert!(
        events.iter().any(|event| matches!(
            event.event,
            Some(pb::__buffa::oneof::turn_event::Event::Done(_))
        )),
        "the stream ends with a Done event"
    );
}
