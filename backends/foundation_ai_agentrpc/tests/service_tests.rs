//! T5 — the generated `AgentService`, implemented over the registry and wired
//! into a connectrpc `Router`.

use std::sync::Arc;

use foundation_ai::agentic::testing::{mock_text, MockModelProvider};
use foundation_ai_agentrpc::proto::v1::agent_service::AgentService;
use foundation_ai_agentrpc::proto::v1::{
    ChatRequest, CreateInstanceRequest, DestroyInstanceRequest, HealthRequest, ListInstancesRequest,
};
use foundation_ai_agentrpc::{
    agent_router, AgentRpcService, InstanceRegistry, ModelHandle, RegistryConfig,
};
use foundation_ai_agentrpc::{Device, ModelKind};
use foundation_connectrpc::{Code, Request, RpcCtx};
use foundation_core::valtron::valtron_test;

fn service(reply: &str) -> Arc<AgentRpcService> {
    let mut mock = MockModelProvider::new();
    mock.on_any(vec![mock_text(reply)]);
    let model = ModelHandle::from_router(
        "mock",
        ModelKind::Api,
        Device::Remote,
        "mock",
        mock.into_router(),
    );
    let registry = InstanceRegistry::new(
        vec![model],
        RegistryConfig::default(),
        foundation_context::Ctx::host(),
    )
    .expect("registry");
    Arc::new(AgentRpcService::new(Arc::new(registry)))
}

fn create(name: &str) -> CreateInstanceRequest {
    CreateInstanceRequest {
        name: name.into(),
        model: "mock".into(),
        ..Default::default()
    }
}

#[test]
fn every_agent_service_procedure_is_registered() {
    let router = agent_router(service("hi"));
    assert_eq!(
        router.len(),
        8,
        "Health, GetCapabilities, Create/List/DestroyInstance, Chat, ChatStream, Decide"
    );
    assert_eq!(
        foundation_ai_agentrpc::proto::v1::agent_service::procedure::DECIDE,
        "/ewe.agent_rpc.v1.AgentService/Decide"
    );
    assert!(
        foundation_ai_agentrpc::core::paths::SERVICE_PATHS
            .contains(&foundation_ai_agentrpc::proto::v1::agent_service::procedure::DECIDE),
        "SERVICE_PATHS must include Decide"
    );
}

#[valtron_test]
async fn health_reports_models_and_instances() {
    let svc = service("hi");
    svc.create_instance(RpcCtx::background(), Request::new(create("a")))
        .await
        .expect("create");
    let health = svc
        .health(RpcCtx::background(), Request::new(HealthRequest::default()))
        .await
        .expect("health")
        .msg;
    assert_eq!(health.status, "serving");
    assert_eq!(health.instances, 1);
    let models: Vec<String> = health.models.iter().map(|m| m.name.clone()).collect();
    assert_eq!(models, vec!["mock".to_string()]);
}

#[valtron_test]
async fn instance_lifecycle_through_the_service() {
    let svc = service("hi");
    let info = svc
        .create_instance(RpcCtx::background(), Request::new(create("alpha")))
        .await
        .expect("create")
        .msg;
    assert_eq!((info.name.as_str(), info.model.as_str()), ("alpha", "mock"));

    let listed = svc
        .list_instances(
            RpcCtx::background(),
            Request::new(ListInstancesRequest::default()),
        )
        .await
        .expect("list")
        .msg;
    assert_eq!(listed.instances.len(), 1);

    svc.destroy_instance(
        RpcCtx::background(),
        Request::new(DestroyInstanceRequest {
            name: "alpha".into(),
            ..Default::default()
        }),
    )
    .await
    .expect("destroy");

    let err = svc
        .destroy_instance(
            RpcCtx::background(),
            Request::new(DestroyInstanceRequest {
                name: "alpha".into(),
                ..Default::default()
            }),
        )
        .await
        .expect_err("already gone");
    assert_eq!(err.current_context().code(), Code::NotFound);
}

/// The server drives handlers with a waker-only executor (it sleeps until a
/// waker fires): the turn stream must wake it when items arrive.
#[valtron_test(threads = 4)]
fn chat_completes_under_a_waker_driven_executor() {
    let svc = service("woken");
    futures::executor::block_on(async {
        svc.create_instance(RpcCtx::background(), Request::new(create("alpha")))
            .await
            .expect("create");
    });
    let reply = std::thread::spawn(move || {
        futures::executor::block_on(svc.chat(
            RpcCtx::background(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "hi".into(),
                ..Default::default()
            }),
        ))
    })
    .join()
    .expect("thread")
    .expect("chat")
    .msg;
    assert_eq!(reply.text, "woken");
}

#[valtron_test]
async fn chat_runs_a_turn_on_the_instance() {
    let svc = service("hello from the model");
    svc.create_instance(RpcCtx::background(), Request::new(create("alpha")))
        .await
        .expect("create");
    let reply = svc
        .chat(
            RpcCtx::background(),
            Request::new(ChatRequest {
                instance: "alpha".into(),
                prompt: "hi".into(),
                ..Default::default()
            }),
        )
        .await
        .expect("chat")
        .msg;
    assert_eq!(reply.text, "hello from the model");
    assert!(reply.message_count > 0);
}
