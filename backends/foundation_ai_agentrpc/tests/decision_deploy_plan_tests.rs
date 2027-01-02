//! Tests for decision model `ServeManifest` parsing and Cloudflare `agent_rpc_plan`
//! Workers AI (`Binding::Ai`) emission.

use foundation_ai_agentrpc::cli::serve::{ServeManifest, ServeModel};
use foundation_ai_agentrpc::cloudflare::plan::{
    agent_rpc_plan, AgentRpcConfig, ARCHIVE_BINDING, DATABASE_BINDING, DEFAULT_INSTANCE_BINDING,
};
use foundation_context::Ctx;
use foundation_deployment_cloudflare::Binding;
use serde_json::json;

fn host_context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).expect("host context");
    ctx
}

fn manifest_with_model(model: &serde_json::Value) -> serde_json::Value {
    json!({
        "bind": "127.0.0.1:7443",
        "state_dir": "agent-state",
        "token_policy": "loopback_plaintext",
        "model": model
    })
}

#[test]
fn serve_manifest_parses_all_five_decision_model_kinds() {
    let jev: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "jev",
        "id": "jev-mini",
        "base_url": "https://api.jev.example",
        "api_key_secret": "JEV_API_KEY"
    })))
    .expect("jev manifest");
    assert!(matches!(
        jev.model,
        ServeModel::Jev {
            ref id,
            base_url: Some(_),
            ref api_key_secret,
        } if id == "jev-mini" && api_key_secret == "JEV_API_KEY"
    ));

    let clef_http: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "workers-ai-clef",
        "id": "@cf/qwen/qwen2.5-7b-instruct",
        "account_id_secret": "CF_ACCOUNT_ID",
        "api_token_secret": "CF_API_TOKEN"
    })))
    .expect("workers-ai-clef manifest");
    assert!(matches!(
        clef_http.model,
        ServeModel::WorkersAiClef {
            ref id,
            ref account_id_secret,
            ref api_token_secret,
            base_url: None,
        } if id == "@cf/qwen/qwen2.5-7b-instruct"
            && account_id_secret == "CF_ACCOUNT_ID"
            && api_token_secret == "CF_API_TOKEN"
    ));

    let clef_binding: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "workers-ai-clef-binding",
        "id": "@cf/qwen/qwen2.5-7b-instruct",
        "binding": "AI"
    })))
    .expect("workers-ai-clef-binding manifest");
    assert!(matches!(
        clef_binding.model,
        ServeModel::WorkersAiClefBinding {
            ref id,
            binding: Some(ref binding),
        } if id == "@cf/qwen/qwen2.5-7b-instruct" && binding == "AI"
    ));

    let qwen_jev: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "qwen-jev",
        "id": "qwen-decision-local",
        "base_url": "http://127.0.0.1:8081",
        "endpoint_path": "/v1/decisions",
        "api_key_secret": "QWEN_API_KEY"
    })))
    .expect("qwen-jev manifest");
    assert!(matches!(
        qwen_jev.model,
        ServeModel::QwenJev {
            ref id,
            ref base_url,
            endpoint_path: Some(ref endpoint_path),
            api_key_secret: Some(ref api_key_secret),
        } if id == "qwen-decision-local"
            && base_url == "http://127.0.0.1:8081"
            && endpoint_path == "/v1/decisions"
            && api_key_secret == "QWEN_API_KEY"
    ));

    let llamacpp: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "llamacpp-decision",
        "id": "qwen-decision-gguf",
        "path": "/models/qwen-decision.gguf",
        "vision_enabled": true
    })))
    .expect("llamacpp-decision manifest");
    assert!(matches!(
        llamacpp.model,
        ServeModel::LlamaCppDecision {
            ref id,
            ref path,
            vision_enabled: Some(true),
        } if id == "qwen-decision-gguf" && path == "/models/qwen-decision.gguf"
    ));
}

#[test]
fn serve_manifest_rejects_unknown_fields_on_decision_models() {
    let invalid = manifest_with_model(&json!({
        "kind": "jev",
        "id": "jev-mini",
        "api_key_secret": "JEV_API_KEY",
        "unexpected_field": true
    }));
    assert!(serde_json::from_value::<ServeManifest>(invalid).is_err());
}

#[test]
fn serve_manifest_wires_decision_catalog_for_http_decision_providers() {
    let ctx = host_context();

    let jev: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "jev",
        "id": "jev-mini",
        "api_key_secret": "JEV_API_KEY"
    })))
    .expect("jev manifest");
    let config = jev
        .host_config(
            &|name| (name == "JEV_API_KEY").then(|| "test-jev-key".into()),
            &ctx,
        )
        .expect("jev host config");
    let catalog = config.decision_catalog.expect("jev decision catalog");
    assert_eq!(catalog.list_decision_models().len(), 1);
    assert_eq!(catalog.list_decision_models()[0].name, "jev-mini");

    let clef: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "workers-ai-clef",
        "id": "@cf/qwen/qwen2.5-7b-instruct",
        "account_id_secret": "CF_ACCOUNT_ID",
        "api_token_secret": "CF_API_TOKEN"
    })))
    .expect("workers-ai-clef manifest");
    let config = clef
        .host_config(
            &|name| match name {
                "CF_ACCOUNT_ID" => Some("acct-123".into()),
                "CF_API_TOKEN" => Some("token-456".into()),
                _ => None,
            },
            &ctx,
        )
        .expect("workers-ai-clef host config");
    let catalog = config.decision_catalog.expect("clef decision catalog");
    assert_eq!(catalog.list_decision_models().len(), 1);
    assert_eq!(
        catalog.list_decision_models()[0].name,
        "@cf/qwen/qwen2.5-7b-instruct"
    );

    let qwen: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "qwen-jev",
        "id": "qwen-decision-local",
        "base_url": "http://127.0.0.1:8081"
    })))
    .expect("qwen-jev manifest");
    let config = qwen
        .host_config(&|_| None, &ctx)
        .expect("qwen-jev host config");
    let catalog = config.decision_catalog.expect("qwen decision catalog");
    assert_eq!(catalog.list_decision_models().len(), 1);
    assert_eq!(
        catalog.list_decision_models()[0].name,
        "qwen-decision-local"
    );

    let binding_only: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "workers-ai-clef-binding",
        "id": "@cf/qwen/qwen2.5-7b-instruct",
        "binding": "AI"
    })))
    .expect("workers-ai-clef-binding manifest");
    assert!(binding_only.host_config(&|_| None, &ctx).is_err());
}

#[test]
fn agent_rpc_plan_emits_ai_binding_when_configured() {
    let mut config =
        AgentRpcConfig::new("cf-agent-rpc", "build/worker/shim.mjs").with_ai_binding("AI");
    config.database_id = Some("db-123".into());
    config.archive_bucket = Some("archive-bucket".into());

    let plan = agent_rpc_plan(&config).expect("valid plan with AI binding");
    foundation_deployment_cloudflare::validate(&plan).expect("plan passes validation");

    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::DurableObject { name, .. } if name == DEFAULT_INSTANCE_BINDING
    )));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::D1 { name, .. } if name == DATABASE_BINDING
    )));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::R2 { name, .. } if name == ARCHIVE_BINDING
    )));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::Ai { name } if name == "AI"
    )));
}

#[test]
fn agent_rpc_plan_omits_ai_binding_when_not_configured() {
    let mut config = AgentRpcConfig::new("cf-agent-rpc", "build/worker/shim.mjs");
    config.database_id = Some("db-123".into());
    config.archive_bucket = Some("archive-bucket".into());

    let plan = agent_rpc_plan(&config).expect("valid plan without AI binding");
    foundation_deployment_cloudflare::validate(&plan).expect("plan passes validation");

    assert!(!plan
        .bindings
        .iter()
        .any(|binding| matches!(binding, Binding::Ai { .. })));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::DurableObject { name, .. } if name == DEFAULT_INSTANCE_BINDING
    )));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::D1 { name, .. } if name == DATABASE_BINDING
    )));
    assert!(plan.bindings.iter().any(|binding| matches!(
        binding,
        Binding::R2 { name, .. } if name == ARCHIVE_BINDING
    )));
}

#[test]
fn agent_rpc_plan_rejects_blank_ai_binding() {
    let config =
        AgentRpcConfig::new("cf-agent-rpc", "build/worker/shim.mjs").with_ai_binding("   ");
    assert!(agent_rpc_plan(&config).is_err());
}

#[test]
fn serve_manifest_rejects_identical_clef_secret_names() {
    let ctx = host_context();
    let clef: ServeManifest = serde_json::from_value(manifest_with_model(&json!({
        "kind": "workers-ai-clef",
        "id": "@cf/cloudflare/clef-flash",
        "account_id_secret": "SHARED_SECRET",
        "api_token_secret": "SHARED_SECRET"
    })))
    .expect("workers-ai-clef manifest");
    assert!(clef
        .host_config(&|_| Some("secret-value".into()), &ctx)
        .is_err());
}

#[foundation_core::valtron::valtron_test]
async fn native_host_boots_remote_decision_model_without_local_backends_and_serves_rpc() {
    use std::sync::Arc;
    use std::time::Duration;

    use foundation_ai_agentrpc::host::native::NativeHost;
    use foundation_ai_agentrpc::proto::v1 as pb;
    use foundation_connectrpc::{ClientOptions, Code, H1Transport, Request, RpcCtx};
    use foundation_netio::http::NativeHttpClient;

    let state_dir = tempfile::tempdir().expect("tempdir");
    let manifest: ServeManifest = serde_json::from_value(json!({
        "bind": "127.0.0.1:0",
        "state_dir": state_dir.path(),
        "token_policy": "loopback_plaintext",
        "model": {
            "kind": "jev",
            "id": "jev-mini",
            "api_key_secret": "JEV_API_KEY"
        }
    }))
    .expect("jev manifest");

    let ctx = host_context();
    let config = manifest
        .host_config(
            &|name| (name == "JEV_API_KEY").then(|| "test-jev-key".into()),
            &ctx,
        )
        .expect("jev host config");
    assert!(config.catalog.is_none());
    assert!(config.decision_catalog.is_some());

    let server = NativeHost::start(config, ctx)
        .await
        .expect("NativeHost starts with remote decision model and no local backend");

    let client = pb::agent_service::AgentServiceClient::new(
        Arc::new(H1Transport::new(Arc::new(NativeHttpClient::from_system()))),
        server.base_url(),
        ClientOptions::new().with_connect(),
    )
    .expect("client");

    let caps = client
        .get_capabilities(
            RpcCtx::background().with_deadline(Duration::from_secs(10)),
            Request::new(pb::GetCapabilitiesRequest::default()),
        )
        .await
        .expect("get_capabilities succeeds")
        .msg;
    assert!(
        caps.models.iter().any(|model| model.name == "jev-mini"),
        "expected decision model jev-mini in capabilities: {:?}",
        caps.models
    );

    // Calling Decide for an unregistered model must reach the wired DecisionCatalog
    // and return NotFound (proving the Decide RPC route and catalog are live).
    let err = client
        .decide(
            RpcCtx::background().with_deadline(Duration::from_secs(10)),
            Request::new(pb::DecideRequest {
                model: "unknown-decision-model".to_string(),
                state: Some(pb::DecisionState {
                    kind: Some(pb::__buffa::oneof::decision_state::Kind::Text(
                        "ping".to_string(),
                    )),
                    ..Default::default()
                })
                .into(),
                questions: std::iter::once((
                    "q1".to_string(),
                    pb::DecisionQuestion {
                        kind: Some(pb::__buffa::oneof::decision_question::Kind::Noul(Box::new(
                            pb::NoulQuestion {
                                instructions: "Is this valid?".to_string(),
                                ..Default::default()
                            },
                        ))),
                        ..Default::default()
                    },
                ))
                .collect(),
                ..Default::default()
            }),
        )
        .await
        .expect_err("unknown decision model must return NotFound");
    assert_eq!(err.current_context().code(), Code::NotFound);

    server.graceful_shutdown().expect("graceful shutdown");
}
