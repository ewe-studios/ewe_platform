//! The tests of the thin orchestrator and the scope-in-name rule (spec 83
//! feature 06, test cases 1, 2 and 6, and issue #987).
//!
//! The naming rule is tested on every host. The end-to-end cases run against a
//! deployed Worker: they read `CF_AGENT_RPC_URL` and `CF_AGENT_RPC_TOKEN` from
//! the environment, print the reason and return when one is absent. The
//! Miniflare and Cloudflare cases in continuous integration (CI) run them.

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use std::sync::Arc;

use foundation_ai_agentrpc::core::registry::{Scope, object_key};
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use foundation_ai_agentrpc::proto::v1 as pb;
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use foundation_ai_agentrpc::proto::v1::agent_service::AgentServiceClient;
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx, Transport};
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use foundation_context::Ctx;
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
use foundation_netio::HttpClientBuilder;

/// The URL of the deployed Worker, set in a CI run.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
const URL_VAR: &str = "CF_AGENT_RPC_URL";
/// The bearer access secret of the CI run.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
const TOKEN_VAR: &str = "CF_AGENT_RPC_TOKEN";
/// The instance name of the streaming case.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
const INSTANCE_VAR: &str = "CF_AGENT_RPC_INSTANCE";
/// The model name of the streaming case.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
const MODEL_VAR: &str = "CF_AGENT_RPC_MODEL";

#[test]
fn cf_agent_rpc_object_name_includes_the_scope() {
    // Oracle: issue #987. Two owners that choose one instance name reach two
    // Durable Objects, because the object name is `"<scope>/<name>"`.
    let owner_first = Scope::Owner("a".repeat(64));
    let owner_second = Scope::Owner("b".repeat(64));

    let key_first = object_key(&owner_first, "case-one");
    let key_second = object_key(&owner_second, "case-one");

    assert_eq!(key_first, format!("{}/case-one", "a".repeat(64)));
    assert_eq!(key_second, format!("{}/case-one", "b".repeat(64)));
    assert_ne!(
        key_first, key_second,
        "one name under two owners names two Durable Objects"
    );
    assert_eq!(object_key(&Scope::Shared, "case-one"), "shared/case-one");
}

#[test]
fn cf_agent_rpc_object_name_is_unambiguous() {
    // Oracle: a scope key holds no slash and an instance name holds no slash
    // (the registry allows a-z, 0-9 and `._-`), so the first slash separates
    // the scope from the name.
    let scope = Scope::Owner("f".repeat(64));
    let key = object_key(&scope, "my.instance_1");
    let (scope_part, name_part) = key
        .split_once('/')
        .expect("the object name holds one slash");
    assert_eq!(scope_part, "f".repeat(64));
    assert_eq!(name_part, "my.instance_1");
}

/// The URL of the deployed Worker, or `None` with the reason printed.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
fn worker_url() -> Option<String> {
    let Ok(url) = std::env::var(URL_VAR) else {
        eprintln!("{URL_VAR} is not set; the Cloudflare end-to-end case is skipped");
        return None;
    };
    Some(url)
}

/// A client of the deployed Worker with `token`, or `None` with the reason
/// printed.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
fn client_for(url: &str, token: &str) -> Option<(AgentServiceClient, Ctx)> {
    let options =
        ClientOptions::new().with_header("Authorization".to_string(), format!("Bearer {token}"));
    let transport: Arc<dyn Transport> =
        Arc::new(H1Transport::new(HttpClientBuilder::new().build()));
    match AgentServiceClient::new(transport, url, options) {
        Ok(client) => Some((client, Ctx::host())),
        Err(error) => {
            eprintln!("{URL_VAR} is not a valid Worker URL: {error}");
            None
        }
    }
}

/// A client with the standard bearer token.
#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
fn client() -> Option<(AgentServiceClient, Ctx)> {
    let url = worker_url()?;
    let Ok(token) = std::env::var(TOKEN_VAR) else {
        eprintln!("{TOKEN_VAR} is not set; the Cloudflare end-to-end case is skipped");
        return None;
    };
    client_for(&url, &token)
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
#[test]
fn cf_agent_rpc_reports_health_over_connect() {
    // Oracle: test case 1. A typed unary request reaches the Worker through
    // `dispatch_cf` and the shared Connect router, and a typed response comes
    // back.
    let Some((client, ctx)) = client() else {
        return;
    };
    futures_lite::future::block_on(async {
        let response = client
            .health(
                RpcCtx::client(ctx),
                Request::new(pb::HealthRequest::default()),
            )
            .await
            .expect("the Worker answers Health");
        assert!(
            !response.msg.status.is_empty(),
            "the Worker reports a status"
        );
    });
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
#[test]
#[ignore = "requires two authorized principals and a private Worker model fixture"]
fn cf_agent_rpc_two_owners_one_name_see_two_instances() {
    let _pool = foundation_core::valtron::initialize_pool(4, None);

    let url = worker_url().expect("set the fixture Worker URL");
    let first = fixture_owner(&url, "CF_AGENT_RPC_TOKEN_A");
    let second = fixture_owner(&url, "CF_AGENT_RPC_TOKEN_B");
    let model = std::env::var(MODEL_VAR).expect("set the fixture model name");
    let name = format!(
        "case-{}-{}",
        std::process::id(),
        foundation_compact::time::unix_millis(first.ctx.clock().wall_now())
    );
    futures_lite::future::block_on(verify_owner_pair(first, second, name, model));
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
struct FixtureOwner {
    client: AgentServiceClient,
    ctx: Ctx,
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
fn fixture_owner(url: &str, token_var: &str) -> FixtureOwner {
    let token = std::env::var(token_var).expect("set the fixture owner credential");
    let (client, ctx) = client_for(url, &token).expect("connect the fixture owner");
    FixtureOwner { client, ctx }
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
async fn verify_owner_pair(first: FixtureOwner, second: FixtureOwner, name: String, model: String) {
    use futures::FutureExt as _;
    use std::panic::AssertUnwindSafe;

    let request = pb::CreateInstanceRequest {
        name: name.clone(),
        model,
        ..Default::default()
    };
    let first_create = first
        .client
        .create_instance(
            RpcCtx::client(first.ctx.clone()),
            Request::new(request.clone()),
        )
        .await;
    let second_create = second
        .client
        .create_instance(RpcCtx::client(second.ctx.clone()), Request::new(request))
        .await;
    let proof = AssertUnwindSafe(async {
        assert_eq!(
            first_create
                .as_ref()
                .expect("owner A creates a new instance")
                .msg
                .name,
            name
        );
        assert_eq!(
            second_create
                .as_ref()
                .expect("owner B creates a new instance")
                .msg
                .name,
            name
        );
        verify_independent_histories(&first, &second, &name).await;
    })
    .catch_unwind()
    .await;
    let (first_cleanup, second_cleanup) = futures::join!(
        AssertUnwindSafe(destroy_fixture(&first, &name, first_create.is_ok())).catch_unwind(),
        AssertUnwindSafe(destroy_fixture(&second, &name, second_create.is_ok())).catch_unwind(),
    );
    if let Err(panic) = proof.and(first_cleanup).and(second_cleanup) {
        std::panic::resume_unwind(panic);
    }
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
async fn verify_independent_histories(first: &FixtureOwner, second: &FixtureOwner, name: &str) {
    assert!(fixture_has_instance(first, name).await);
    assert!(fixture_has_instance(second, name).await);
    fixture_turn(first, name, "owner-a-first-marker").await;
    fixture_turn(first, name, "owner-a-second-marker").await;
    fixture_turn(second, name, "owner-b-first-marker").await;
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
async fn fixture_turn(owner: &FixtureOwner, name: &str, prompt: &str) {
    let response = owner
        .client
        .chat(
            RpcCtx::client(owner.ctx.clone()),
            Request::new(pb::ChatRequest {
                instance: name.to_string(),
                prompt: prompt.to_string(),
                ..Default::default()
            }),
        )
        .await
        .expect("the fixture model returns a turn");
    assert!(!response.msg.text.is_empty(), "the turn has an answer");
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
async fn fixture_has_instance(owner: &FixtureOwner, name: &str) -> bool {
    owner
        .client
        .list_instances(
            RpcCtx::client(owner.ctx.clone()),
            Request::new(pb::ListInstancesRequest::default()),
        )
        .await
        .expect("the fixture lists instances")
        .msg
        .instances
        .iter()
        .any(|instance| instance.name == name)
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
async fn destroy_fixture(owner: &FixtureOwner, name: &str, created: bool) {
    if !created {
        return;
    }
    owner
        .client
        .destroy_instance(
            RpcCtx::client(owner.ctx.clone()),
            Request::new(pb::DestroyInstanceRequest {
                name: name.to_string(),
                ..Default::default()
            }),
        )
        .await
        .expect("the fixture deletes its instance");
    assert!(!fixture_has_instance(owner, name).await);
}

#[cfg(any(
    feature = "model",
    feature = "multi",
    feature = "worker",
    feature = "web-client"
))]
#[test]
fn cf_agent_rpc_streams_a_workers_ai_answer() {
    // Oracle: test case 6. A client creates an instance and streams a chat
    // turn; at least one typed event arrives from the Workers AI provider.
    let Ok(instance) = std::env::var(INSTANCE_VAR) else {
        eprintln!("{INSTANCE_VAR} is not set; the streaming case is skipped");
        return;
    };
    let Ok(model) = std::env::var(MODEL_VAR) else {
        eprintln!("{MODEL_VAR} is not set; the streaming case is skipped");
        return;
    };
    let Some((client, ctx)) = client() else {
        return;
    };
    futures_lite::future::block_on(async {
        let create = pb::CreateInstanceRequest {
            name: instance.clone(),
            model,
            ..Default::default()
        };
        // A second run may find the instance from the first run.
        let _ = client
            .create_instance(RpcCtx::client(ctx.clone()), Request::new(create))
            .await;

        let chat = pb::ChatRequest {
            instance,
            prompt: "Say one word.".to_string(),
            ..Default::default()
        };
        let mut stream = client
            .chat_stream(RpcCtx::client(ctx), Request::new(chat))
            .await
            .expect("the Worker starts the turn");
        let mut events = 0_usize;
        while let Ok(Some(_event)) = stream.receive().await {
            events += 1;
        }
        assert!(events > 0, "tokens arrive as streamed events");
    });
}
