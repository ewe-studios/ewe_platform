use std::sync::Arc;
use std::time::Duration;

use foundation_ai_agentrpc::cli::serve::ServeManifest;
use foundation_ai_agentrpc::core::config::ModelDisconnectPolicy;
use foundation_ai_agentrpc::core::model::{
    ApiModelConfig, Device, ModelCatalog, ModelKind, RemoteCatalog,
};
use foundation_ai_agentrpc::host::native::{NativeHost, NativeSecurity};
use foundation_ai_agentrpc::proto::v1 as pb;
use foundation_connectrpc::{ClientOptions, H1Transport, Request, RpcCtx};
use foundation_context::Ctx;
use foundation_core::valtron::valtron_test;
use foundation_netio::http::NativeHttpClient;
use foundation_netio::HttpClientBuilder;
use proptest::prelude::*;
use serde_json::json;

fn context() -> Ctx {
    let ctx = Ctx::host();
    foundation_core::env::install(&ctx, foundation_core::env::system).expect("host context");
    ctx
}

fn manifest(state_dir: &std::path::Path) -> serde_json::Value {
    json!({
        "bind": "127.0.0.1:0",
        "state_dir": state_dir,
        "token_policy": "loopback_plaintext",
        "model": {
            "kind": "api",
            "name": "catalog-model",
            "provider": "openrouter",
            "model_id": "test/model",
            "api_key_secret": {"kind":"worker_secret","name":"TEST_KEY"}
        }
    })
}

#[test]
fn model_continuation_requires_an_explicit_manifest_setting() {
    let mut declaration = manifest(std::path::Path::new("state"));
    let config = |value| {
        serde_json::from_value::<ServeManifest>(value)
            .expect("valid service manifest")
            .host_config(&|_| Some("provider-key".into()), &context())
            .expect("valid host configuration")
    };
    assert_eq!(
        config(declaration.clone()).turns.model_disconnect_policy,
        ModelDisconnectPolicy::Cancel,
    );
    declaration["model_disconnect_policy"] = json!("continue");
    assert_eq!(
        config(declaration.clone()).turns.model_disconnect_policy,
        ModelDisconnectPolicy::Continue,
    );
    declaration["model_disconnect_policy"] = json!("always");
    assert!(serde_json::from_value::<ServeManifest>(declaration).is_err());
}

#[test]
fn legacy_and_invalid_model_references_fail_in_both_configuration_forms() {
    let rejected = [
        json!("private-sentinel"),
        json!(r#"{"kind":"worker_secret","name":"private-sentinel"}"#),
        json!({"kind": "private-sentinel", "name": "VALID"}),
        json!({"kind": "worker_secret", "name": "private-sentinel"}),
        json!({"kind": "secrets_store", "name": "private-sentinel"}),
        json!({"kind": "secrets_store", "binding": "VALID", "value": "private-sentinel"}),
        json!({"kind": "secrets_store"}),
        json!({"kind": "worker_secret", "name": ""}),
        json!({"kind": "worker_secret", "name": ["private-sentinel"]}),
        json!(["worker_secret", "VALID"]),
        json!(null),
    ];
    for reference in rejected {
        let mut declaration = manifest(std::path::Path::new("state"));
        declaration["model"]["api_key_secret"] = reference;
        let native_error = serde_json::from_value::<ServeManifest>(declaration.clone())
            .expect_err("the service manifest must reject the reference");
        let mut model = declaration["model"].clone();
        model.as_object_mut().expect("model object").remove("kind");
        let worker_error = serde_json::from_value::<Vec<ApiModelConfig>>(json!([model]))
            .expect_err("the Worker model list must reject the reference");
        for error in [native_error, worker_error] {
            let diagnostic = error.to_string();
            assert!(diagnostic.contains("api_key_secret requires an object"));
            assert!(!diagnostic.contains("private-sentinel"));
        }
    }
}

#[test]
fn both_model_reference_kinds_use_the_native_host_lookup() {
    for reference in [
        json!({"kind":"worker_secret","name":"MODEL_KEY"}),
        json!({"kind":"secrets_store","binding":"MODEL_KEY"}),
    ] {
        let mut declaration = manifest(std::path::Path::new("state"));
        declaration["model"]["api_key_secret"] = reference;
        let manifest =
            serde_json::from_value::<ServeManifest>(declaration).expect("valid service manifest");
        let config = manifest
            .host_config(
                &|name| (name == "MODEL_KEY").then(|| "provider-key".into()),
                &context(),
            )
            .expect("the host resolves the configured reference");
        assert!(config.catalog.is_some());
    }
}

async fn capabilities(
    server: &foundation_ai_agentrpc::host::native::RunningServer,
) -> pb::GetCapabilitiesResponse {
    let client = pb::agent_service::AgentServiceClient::new(
        Arc::new(H1Transport::new(Arc::new(NativeHttpClient::from_system()))),
        server.base_url(),
        ClientOptions::new().with_connect(),
    )
    .expect("client");
    client
        .get_capabilities(
            RpcCtx::background().with_deadline(Duration::from_secs(20)),
            Request::new(pb::GetCapabilitiesRequest::default()),
        )
        .await
        .expect("model capabilities")
        .msg
}

#[valtron_test(threads = 8)]
async fn serve_reports_the_configured_api_model() {
    let dir = tempfile::tempdir().expect("state directory");
    let ctx = context();
    let manifest: ServeManifest = serde_json::from_value(manifest(dir.path())).expect("manifest");
    let config = manifest
        .host_config(&|name| (name == "TEST_KEY").then(|| "test".into()), &ctx)
        .expect("host configuration");
    let server = NativeHost::start(config, ctx).await.expect("native host");
    let response = capabilities(&server).await;
    assert_eq!(response.models.len(), 1);
    assert_eq!(response.models[0].name, "catalog-model");
    assert_eq!(response.models[0].kind, pb::ModelKind::MODEL_KIND_API);
    server.graceful_shutdown().expect("clean shutdown");
}

#[cfg(feature = "gguf")]
#[valtron_test(threads = 8)]
async fn serve_reports_a_gguf_cpu_model() {
    use std::path::Path;

    use foundation_ai_agentrpc::model::ModelSource;

    let model_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../artefacts/test-models/tiny-random-LlamaForCausalLM/tiny-llama-f16.gguf");
    let dir = tempfile::tempdir().expect("state directory");
    let ctx = context();
    let mut input = manifest(dir.path());
    input["model"] = json!({ "kind": "gguf", "name": "local-model", "path": model_path });
    let manifest: ServeManifest = serde_json::from_value(input).expect("manifest");
    let config = manifest
        .host_config(&|_| None, &ctx)
        .expect("host configuration");
    assert_eq!(
        config.models,
        vec![ModelSource::gguf("local-model", model_path)]
    );

    let server = NativeHost::start(config, ctx).await.expect("native host");
    let response = capabilities(&server).await;
    let model = &response.models[0];
    assert_eq!(model.name, "local-model");
    assert_eq!(model.kind, pb::ModelKind::MODEL_KIND_GGUF);
    assert_eq!(model.state, pb::ModelLoadState::MODEL_LOAD_STATE_LOADED);
    assert_eq!(
        model.device.as_option().expect("device").kind,
        pb::DeviceKind::DEVICE_KIND_CPU
    );
    server.graceful_shutdown().expect("clean shutdown");
}

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: proptest::test_runner::RngSeed::Fixed(
            include_str!("../fixtures/serve-manifest-seed.txt").trim().parse().expect("test seed")
        ),
        ..ProptestConfig::default()
    })]

    #[test]
    fn serve_reads_every_value_from_the_manifest(
        port in 1u16..,
        enroll_port in 1u16..,
        state_dir in "[a-z]{1,20}",
        model_name in "[a-z]{1,20}",
        token_policy in 0u8..3,
    ) {
        let bind = format!("127.0.0.1:{port}");
        let enroll = format!("127.0.0.1:{enroll_port}");
        let public_url = format!("https://{model_name}.example.com");
        let public_enroll = format!("{public_url}:{enroll_port}");
        let policies = ["mtls", "signed_access", "loopback_plaintext"];
        let mut input = manifest(std::path::Path::new(&state_dir));
        input["bind"] = json!(bind);
        input["bootstrap_bind"] = json!(enroll);
        input["public_url"] = json!(public_url);
        input["public_enroll_url"] = json!(public_enroll);
        input["token_policy"] = json!(policies[usize::from(token_policy)]);
        input["model"]["name"] = json!(model_name);
        let manifest: ServeManifest = serde_json::from_value(input).expect("manifest");
        let config = manifest.host_config(&|_| Some("test".to_string()), &context()).expect("config");

        prop_assert_eq!(config.bind, bind);
        prop_assert_eq!(config.bootstrap_bind, Some(enroll));
        prop_assert_eq!(config.public_url, Some(public_url));
        prop_assert_eq!(config.public_enroll_url, Some(public_enroll));
        prop_assert_eq!(config.state_dir, std::path::PathBuf::from(state_dir));
        let expected_policy = match token_policy {
            0 => NativeSecurity::Mtls { accept_access_secrets: false },
            1 => NativeSecurity::Mtls { accept_access_secrets: true },
            _ => NativeSecurity::InsecurePlaintext,
        };
        prop_assert_eq!(config.security, expected_policy);
        let catalog = config.catalog.expect("API catalog");
        prop_assert_eq!(&catalog.capabilities().models[0].name, &model_name);
    }

    #[test]
    fn capability_report_matches_the_catalog(names in prop::collection::vec("[a-z]{1,16}", 0..10)) {
        let configs: Vec<_> = names.iter().map(|name| ApiModelConfig {
            name: name.clone(),
            provider: "openrouter".into(),
            model_id: name.clone(),
            base_url: None,
            api_key_secret: foundation_ai_agentrpc::core::config::SecretRef::WorkerSecret { name: "TEST_KEY".into() },
            account_id: None,
        }).collect();
        let client = HttpClientBuilder::new().build();
        let catalog = RemoteCatalog::from_config(&configs, &|_| Some("test".into()), &client, &context())
            .expect("catalog");
        let actual: Vec<_> = catalog.capabilities().models.into_iter()
            .map(|model| (model.name, model.kind, model.device)).collect();
        let expected: Vec<_> = names.into_iter().map(|name| (name, ModelKind::Api, Device::Remote)).collect();
        prop_assert_eq!(actual, expected);
    }
}

#[valtron_test(threads = 8)]
async fn ingress_host_requires_its_own_bearer_on_http2() {
    verify_ingress(false).await;
}

#[valtron_test(threads = 8)]
async fn both_ingress_protocols_require_the_server_bearer() {
    verify_ingress(true).await;
}

async fn verify_ingress(allow_http1: bool) {
    use foundation_connectrpc::{Code, H2Transport};
    use foundation_netio::shared::http::SimpleHeader;

    let dir = tempfile::tempdir().expect("state directory");
    let ctx = context();
    let mut input = manifest(dir.path());
    if allow_http1 {
        input["ingress_http1"] = json!(true);
    }
    input["token_policy"] = json!("ingress_bearer");
    input["ingress_token_secret"] = json!("APP_TOKEN");
    let model_key_only = |name: &str| (name == "TEST_KEY").then(|| "provider-key".into());
    let invalid: ServeManifest = serde_json::from_value(input.clone()).expect("manifest");
    assert!(invalid.host_config(&model_key_only, &ctx).is_err());

    let manifest: ServeManifest = serde_json::from_value(input).expect("manifest");
    let config = manifest
        .host_config(
            &|name| match name {
                "APP_TOKEN" => Some("test-service-token".into()),
                _ => model_key_only(name),
            },
            &ctx,
        )
        .expect("the ingress policy resolves its token");
    assert_eq!(config.ingress_http1, allow_http1);
    let server = NativeHost::start(config, ctx.clone())
        .await
        .expect("the ingress service starts");
    assert!(server.bootstrap_addr().is_none());
    assert!(server.base_url().starts_with("https://"));
    let private = format!("http://{}", server.local_addr());
    let mut transports: Vec<Arc<dyn foundation_connectrpc::Transport>> =
        vec![Arc::new(H2Transport::new())];
    if allow_http1 {
        transports.push(Arc::new(H1Transport::new(Arc::new(
            NativeHttpClient::from_system(),
        ))));
    }
    for transport in transports {
        for token in [
            None,
            Some("other-service-token"),
            Some("test-service-token"),
        ] {
            let mut options = ClientOptions::new().with_connect();
            if let Some(token) = token {
                options =
                    options.with_header(SimpleHeader::AUTHORIZATION, format!("Bearer {token}"));
            }
            let client =
                pb::agent_service::AgentServiceClient::new(transport.clone(), &private, options)
                    .expect("ingress client");
            let result = client
                .get_capabilities(
                    RpcCtx::client(ctx.clone()).with_deadline(Duration::from_secs(20)),
                    Request::new(pb::GetCapabilitiesRequest::default()),
                )
                .await;
            if token == Some("test-service-token") {
                let reply = result.expect("the matching token succeeds");
                assert_eq!(reply.msg.models[0].name, "catalog-model");
            } else {
                let error = result.expect_err("the unauthorized request fails");
                assert_eq!(error.current_context().code(), Code::Unauthenticated);
            }
        }
    }
    server.graceful_shutdown().expect("clean shutdown");
}

#[cfg(unix)]
#[valtron_test(threads = 8)]
async fn a_private_socket_and_tcp_serve_one_agent() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().expect("state directory");
    let socket = dir.path().join("agent.sock");
    let mut settings = manifest(dir.path());
    settings["unix_socket"] = json!(socket);
    let manifest: ServeManifest = serde_json::from_value(settings).expect("service manifest");
    let ctx = context();
    let config = manifest
        .host_config(&|_| Some("fixture".into()), &ctx)
        .expect("host configuration");
    let server = NativeHost::start(config, ctx)
        .await
        .expect("dual listeners");
    let addr = server.local_addr();
    let mode = socket
        .metadata()
        .expect("socket metadata")
        .permissions()
        .mode();
    assert_eq!(mode & 0o777, 0o600);
    let tcp = capabilities(&server).await;
    let client = pb::agent_service::AgentServiceClient::new(
        Arc::new(H1Transport::new(
            HttpClientBuilder::new().unix_socket(&socket).build(),
        )),
        server.base_url(),
        ClientOptions::new().with_connect(),
    )
    .expect("Unix socket client");
    let unix = client
        .get_capabilities(
            RpcCtx::background().with_deadline(Duration::from_secs(10)),
            Request::new(pb::GetCapabilitiesRequest::default()),
        )
        .await
        .expect("Unix capabilities");
    assert_eq!(unix.msg.models[0].name, tcp.models[0].name);
    server.graceful_shutdown().expect("clean shutdown");
    assert!(!socket.exists());
    assert!(std::net::TcpStream::connect(addr).is_err());
}
