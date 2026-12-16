//! Check when a project deployment opens a Docker Engine client.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundation_context::Ctx;
use foundation_core::valtron::{TaskIterator, TaskStatus};
use foundation_deployment_cloudflare::deploy::ContainerImage;
use foundation_netio::DynNetClient;
use foundation_netio::shared::client::http_client::{
    BoxedSseFutureStream, BoxedSseIterator, HttpClient,
};
use foundation_netio::shared::client::request::PreparedRequest;
use foundation_netio::shared::client::request_task::{
    HttpExchange, HttpExchangeClientTask, HttpExchangePending,
};
use foundation_netio::shared::http::{
    HttpClientError, SendSafeBody, SimpleHeader, SimpleHeaders, SimpleResponse, Status,
};
use foundation_netio::websocket::shared::client::{
    MessageDelivery, WebSocketClient, WebSocketConnectConfig,
};
use foundation_netio::websocket::shared::connector::{WebSocketConnector, WsExchangeTask};
use foundation_netio::websocket::shared::error::WebSocketError;
use foundation_sandbox::native::deploy::{
    CloudflareAccount, CloudflareDeploymentError, cloudflare_project_host_for_image,
    verify_personal_control_plane,
};
use foundation_sandbox::project_deploy::tasks::PresetForm;
use foundation_sandbox::project_deploy::{DeploymentVerification, verify_deployment_address};
#[cfg(unix)]
use foundation_sandbox::shared::ids::SandboxId;
use foundation_sandbox::shared::{
    Secret,
    limits::SandboxLimits,
    personal_host::PersonalHostKey,
    rpc::messages::{ListResponse, ProbeResponse},
};
use sha2::{Digest, Sha256};

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const WORKER: &str = "project-preview";

/// A Cloudflare API that answers only the Worker subdomain lookup.
#[derive(Default)]
struct Api {
    requests: AtomicUsize,
    lists: AtomicUsize,
    probe: Option<ProbeResponse>,
    request_bodies: Mutex<Vec<SendSafeBody>>,
    deny_container_read: bool,
    deny_list: bool,
    steps: Option<Mutex<VecDeque<ProviderStep>>>,
}

struct ProviderStep {
    method: &'static str,
    path: String,
    status: Status,
    result: serde_json::Value,
}

fn step(method: &'static str, path: impl Into<String>, result: serde_json::Value) -> ProviderStep {
    ProviderStep {
        method,
        path: path.into(),
        status: Status::OK,
        result,
    }
}

fn denied(path: impl Into<String>) -> ProviderStep {
    ProviderStep {
        method: "GET",
        path: path.into(),
        status: Status::Forbidden,
        result: serde_json::Value::Null,
    }
}

fn application(name: &str) -> serde_json::Value {
    serde_json::json!({
        "id": "existing-container", "name": name,
        "created_at": "2026-01-01T00:00:00Z", "updated_at": "2026-01-01T00:00:00Z",
        "version": 1, "max_instances": 10,
        "configuration": { "image": "example.com/guest:old", "instance_type": "lite" },
        "durable_objects": { "namespace_id": "existing-namespace" }
    })
}

impl Api {
    fn client(self: &Arc<Self>) -> DynNetClient {
        Arc::<Self>::clone(self)
    }
}

#[async_trait::async_trait]
impl HttpClient for Api {
    async fn send_async(
        &self,
        request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        self.requests.fetch_add(1, Ordering::SeqCst);
        let method = request.method.to_string();
        let path = request.url.path();
        if let Some(steps) = &self.steps {
            let step = steps
                .lock()
                .unwrap()
                .pop_front()
                .expect("no unexpected provider operation");
            assert_eq!(method, step.method);
            assert!(
                path.ends_with(&step.path),
                "{method} {path}, expected {}",
                step.path
            );
            let ok = step.status == Status::OK;
            return Ok(SimpleResponse::new(
                step.status,
                SimpleHeaders::new(),
                SendSafeBody::Bytes(serde_json::to_vec(&serde_json::json!({
                    "success": ok,
                    "errors": if ok { vec![] } else { vec![serde_json::json!({"code": 10000, "message": "untrusted fixture-secret"})] },
                    "messages": [],
                    "result": step.result,
                    "result_info": { "total_pages": 1 },
                })).unwrap()),
            ));
        }
        let result = if self.deny_container_read
            && method == "GET"
            && path.ends_with("/containers/applications")
        {
            let body = serde_json::to_vec(&serde_json::json!({
                "success": false,
                "errors": [{"code": 10000, "message": "untrusted fixture-secret"}],
                "messages": [],
                "result": null,
            }))
            .unwrap();
            return Ok(SimpleResponse::new(
                Status::Forbidden,
                SimpleHeaders::new(),
                SendSafeBody::Bytes(body),
            ));
        } else if self.deny_container_read && method == "GET" && path.ends_with("/workers/scripts")
        {
            serde_json::json!([])
        } else if method == "POST"
            && path.ends_with(&format!(
                "/accounts/{ACCOUNT}/containers/registries/registry.cloudflare.com/credentials"
            ))
        {
            serde_json::json!({
                "account_id": ACCOUNT,
                "registry_host": "registry.cloudflare.com",
                "username": "fixture-user",
                "password": "fixture-registry-secret"
            })
        } else {
            assert!(
                method == "GET"
                    && path.ends_with(&format!("/accounts/{ACCOUNT}/workers/subdomain")),
                "{method} {path}"
            );
            serde_json::json!({"subdomain":"test"})
        };
        let body = serde_json::to_vec(&serde_json::json!({
            "success": true,
            "errors": [],
            "messages": [],
            "result": result,
        }))
        .unwrap();
        Ok(SimpleResponse::new(
            Status::OK,
            SimpleHeaders::new(),
            SendSafeBody::Bytes(body),
        ))
    }

    async fn send_sse_async(
        &self,
        _request: PreparedRequest,
    ) -> Result<BoxedSseFutureStream, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send(
        &self,
        _request: PreparedRequest,
    ) -> Result<SimpleResponse<SendSafeBody>, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn send_sse(&self, _request: PreparedRequest) -> Result<BoxedSseIterator, HttpClientError> {
        Err(HttpClientError::NotSupported)
    }

    fn open_exchange(&self, request: PreparedRequest) -> HttpExchangeClientTask {
        let mut status = Status::OK;
        let body = match request.url.path().rsplit('/').next() {
            Some("Probe") => serde_json::to_vec(self.probe.as_ref().expect("fixture probe")),
            Some("List") => {
                self.lists.fetch_add(1, Ordering::SeqCst);
                if self.deny_list {
                    status = Status::Forbidden;
                    serde_json::to_vec(&serde_json::json!({
                        "code": "permission_denied",
                        "message": "untrusted fixture-secret",
                    }))
                } else {
                    serde_json::to_vec(&ListResponse { sandboxes: vec![] })
                }
            }
            _ => panic!("unexpected control-plane request"),
        }
        .unwrap();
        // Keep the request reader alive while Connect sends the unary body.
        self.request_bodies.lock().unwrap().push(request.body);
        let mut headers = SimpleHeaders::new();
        headers.insert(SimpleHeader::CONTENT_TYPE, vec!["application/json".into()]);
        Box::new(Exchange(
            [
                HttpExchange::Head { status, headers },
                HttpExchange::BodyChunk(body.into()),
            ]
            .into_iter(),
        ))
    }
}

struct Exchange(std::array::IntoIter<HttpExchange, 2>);

impl TaskIterator for Exchange {
    type Ready = HttpExchange;
    type Pending = HttpExchangePending;

    fn next_status(&mut self, _: Ctx) -> Option<TaskStatus<Self::Ready, Self::Pending>> {
        self.0.next().map(TaskStatus::Ready)
    }
}

impl WebSocketConnector for Api {
    fn open_websocket(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<WebSocketClient, WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the test API has no WebSocket".into(),
        ))
    }

    fn open_websocket_task(
        &self,
        _url: &str,
        _config: WebSocketConnectConfig,
    ) -> Result<(WsExchangeTask, MessageDelivery), WebSocketError> {
        Err(WebSocketError::ProtocolError(
            "the test API has no WebSocket".into(),
        ))
    }
}

fn account() -> CloudflareAccount {
    CloudflareAccount {
        id: ACCOUNT.to_owned(),
        token: Secret::new("test-deployment-token"),
    }
}

fn registry_image() -> ContainerImage {
    ContainerImage::Registry {
        tag: "docker.io/ewe/agent-rpc-worker".to_owned(),
        digest: Some(format!("sha256:{}", "a".repeat(64))),
    }
}

#[test]
fn personal_readiness_lists_only_after_the_complete_identity_matches() {
    crate::pool::block_on(async {
        let key = PersonalHostKey::new(ACCOUNT, "owner@example.test", "dev").unwrap();
        let worker = format!("ewe-ph-{}", &key.digest()[..56]);
        let address = format!("https://{worker}.test.workers.dev");
        let identity: foundation_sandbox::host_client::HostIdentity = format!(
            "{:x}",
            Sha256::new()
                .chain_update(ACCOUNT)
                .chain_update(b"\0")
                .chain_update(&worker)
                .finalize()
        )
        .parse()
        .unwrap();
        let other_owner = PersonalHostKey::new(ACCOUNT, "other@example.test", "dev").unwrap();
        for (reported_key, deny_list, succeeds, expected_lists) in [
            (other_owner, false, false, 0),
            (key.clone(), true, false, 1),
            (key.clone(), false, true, 1),
        ] {
            let api = Arc::new(Api {
                probe: Some(ProbeResponse {
                    reports: vec![],
                    host_identity: Some(identity.clone()),
                    personal_host: Some(reported_key),
                    guest_arch: None,
                }),
                deny_list,
                ..Api::default()
            });
            assert_eq!(
                verify_personal_control_plane(
                    &Ctx::host(),
                    api.client(),
                    &key,
                    &address,
                    Secret::new("fixture-control-token"),
                    SandboxLimits {
                        boot_timeout: std::time::Duration::from_secs(2),
                        rpc_timeout: std::time::Duration::from_secs(1),
                        ..SandboxLimits::default()
                    },
                )
                .await,
                succeeds
            );
            assert_eq!(api.lists.load(Ordering::SeqCst), expected_lists);
        }
    });
}

#[test]
fn a_registry_image_prepares_without_a_docker_client() {
    crate::pool::block_on(async {
        let api = Arc::new(Api::default());
        let host = cloudflare_project_host_for_image(
            None,
            api.client(),
            account(),
            WORKER,
            &registry_image(),
        )
        .await
        .expect("a digest-pinned registry image needs no Docker Engine");
        assert_eq!(
            host.worker_url,
            format!("https://{WORKER}.test.workers.dev")
        );
        assert_eq!(api.requests.load(Ordering::SeqCst), 1);
    });
}

#[test]
fn a_local_image_without_a_docker_client_is_rejected() {
    crate::pool::block_on(async {
        let api = Arc::new(Api::default());
        let result = cloudflare_project_host_for_image(
            None,
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await;
        let error = result.err().expect("a local image needs Docker Engine");
        assert!(matches!(
            error,
            CloudflareDeploymentError::Input(message) if message.contains("Docker Engine")
        ));
        assert_eq!(
            api.requests.load(Ordering::SeqCst),
            0,
            "the task stops before it contacts Cloudflare"
        );
    });
}

#[cfg(unix)]
#[test]
fn a_local_image_inspects_the_docker_engine() {
    use foundation_deployment_docker::client::DockerClient;

    crate::pool::block_on(async {
        let directory = std::env::temp_dir().join(format!(
            "ewe-preset-engine-{}",
            SandboxId::generate(&Ctx::host())
        ));
        let socket = directory.join("docker.sock");
        let api = Arc::new(Api::default());
        let result = cloudflare_project_host_for_image(
            Some(DockerClient::connect_unix(socket)),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await;
        let error = result
            .err()
            .expect("the absent Docker Engine cannot inspect the image");
        assert!(
            matches!(
                error,
                CloudflareDeploymentError::Input(message) if message.contains("cannot inspect")
            ),
            "{error:?}"
        );
        assert_eq!(
            api.requests.load(Ordering::SeqCst),
            1,
            "the local image inspects Docker after the account check"
        );
    });
}

#[test]
fn a_registry_layer_commit_timeout_reports_only_safe_details() {
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    use foundation_deployment_docker::client::DockerClient;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind the Docker fixture");
    let address = listener.local_addr().unwrap().to_string();
    let daemon = std::thread::spawn(move || {
        for (request_part, body) in [
            ("/version", r#"{"ApiVersion":"1.47","MinAPIVersion":"1.24"}"#.to_owned()),
            (
                "/json",
                serde_json::json!({"Id": format!("sha256:{}", "a".repeat(64)), "Os": "linux", "Architecture": "amd64"}).to_string(),
            ),
            (
                "/push?",
                format!("{}\n{}\n",
                    serde_json::json!({"status":"Pushing"}),
                    serde_json::json!({"errorDetail":{"message":"failed to commit layer: Put https://registry.invalid/v2/demo/blobs/uploads/test?signature=fixture-signed-secret: context deadline exceeded"}}),
                ),
            ),
        ] {
            let (mut connection, _) = listener.accept().expect("accept a Docker call");
            connection.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            let mut lines = BufReader::new(&mut connection).lines();
            let request = lines.next().unwrap().unwrap();
            assert!(request.contains(request_part), "unexpected request {request}");
            for line in lines.take(32) {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            write!(connection, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    let error = crate::pool::block_on(async move {
        let api = Arc::new(Api::default());
        let engine = DockerClient::connect_tcp(&address);
        let host = cloudflare_project_host_for_image(
            Some(engine),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".to_owned()),
        )
        .await
        .expect("inspect the staged guest image");
        host.deployment
            .images
            .unwrap()
            .push("registry.cloudflare.com/fixture:latest")
            .await
            .expect_err("the registry times out during the layer commit")
    });
    daemon
        .join()
        .expect("the Docker fixture answers every call");
    let message = error.to_string();
    assert!(
        message.contains("registry layer commit timed out"),
        "{message}"
    );
    assert!(message.contains("retryable"), "{message}");
    assert!(!message.contains("fixture-signed-secret"), "{message}");
    assert!(!message.contains("fixture-registry-secret"), "{message}");
}

/// See [Deploy a Cloudflare workload](../../docs/guides/how-to-run-a-cloudflare-sandbox.md).
#[test]
fn a_denied_container_read_stops_registered_deployment_before_writes() {
    use foundation_deployment_cloudflare::deploy::{
        DeployError, DeployFuture, DeploymentPlan, SecretSource, SecretStore,
    };
    use foundation_sandbox::project_deploy::{
        CloudflareRegistryCredentials, CloudflareRegistryProvider, DeploymentDefinition,
        DeploymentKey, ProjectDeploymentProvider,
    };

    struct UnusedSecrets;

    impl SecretStore for UnusedSecrets {
        fn get(&self, _: &str, _: &SecretSource) -> DeployFuture<'_, Result<Secret, DeployError>> {
            panic!("provider preflight must finish before reading secrets");
        }
    }

    crate::pool::block_on(async {
        let api = Arc::new(Api {
            deny_container_read: true,
            ..Api::default()
        });
        let provider =
            CloudflareRegistryProvider::new(None, api.client(), SandboxLimits::default());
        let definition = DeploymentDefinition {
            key: DeploymentKey::new("example", "test-plane").unwrap(),
            account_id: ACCOUNT.to_owned(),
            worker_name: WORKER.to_owned(),
            container_name: "test-container".to_owned(),
            plan_ref: "test-plan.toml".to_owned(),
            durable_object_location_hint: None,
        };
        let mut plan = DeploymentPlan::sandbox_worker();
        plan.worker.name = definition.worker_name.clone();
        plan.containers[0].name = definition.container_name.clone();
        plan.containers[0].image = registry_image();
        let failure = provider
            .reconcile(
                &Ctx::host(),
                &definition,
                plan,
                CloudflareRegistryCredentials {
                    deployment_token: account().token,
                    control_token: Secret::new("control-fixture-token"),
                    worker_secrets: Arc::new(UnusedSecrets),
                },
            )
            .await
            .expect_err("the Containers API denial must stop deployment");
        let diagnostic = failure.to_string();
        for part in [
            ACCOUNT,
            "test-plane",
            WORKER,
            "test-container",
            "403",
            "read the registered container",
        ] {
            assert!(diagnostic.contains(part), "{diagnostic}");
        }
        assert!(!diagnostic.contains("fixture-secret"), "{diagnostic}");
        assert!(failure.partial.is_none());
        assert_eq!(api.requests.load(Ordering::SeqCst), 3);
    });
}

/// A preset Worker does not serve the sandbox control plane.
///
/// The provider must not probe it with the sandbox control token. The probe is
/// injected here so a wrong mode shows as a failed assertion.
#[test]
fn a_preset_worker_skips_the_sandbox_control_plane_probe() {
    crate::pool::block_on(async {
        let calls = Arc::new(AtomicUsize::new(0));
        let probe = {
            let calls = Arc::clone(&calls);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                false
            }
        };
        assert!(
            verify_deployment_address(DeploymentVerification::PresetWorker, probe).await,
            "the preset Worker address stays valid without a sandbox probe"
        );
        assert_eq!(
            calls.load(Ordering::SeqCst),
            0,
            "the preset Worker must not probe the sandbox control plane"
        );
    });
}

/// A sandbox Worker still runs the control-plane probe.
#[test]
fn a_sandbox_worker_runs_the_control_plane_probe() {
    crate::pool::block_on(async {
        let calls = Arc::new(AtomicUsize::new(0));
        let probe = {
            let calls = Arc::clone(&calls);
            async move {
                calls.fetch_add(1, Ordering::SeqCst);
                false
            }
        };
        assert!(
            !verify_deployment_address(DeploymentVerification::SandboxControlPlane, probe).await,
            "a refused control plane fails the verification"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    });
}

/// The preset form selects the verification mode.
#[test]
fn the_preset_form_selects_the_verification_mode() {
    assert_eq!(
        DeploymentVerification::from(PresetForm::Worker),
        DeploymentVerification::PresetWorker
    );
    assert_eq!(
        DeploymentVerification::from(PresetForm::Container),
        DeploymentVerification::SandboxControlPlane
    );
}

fn image_inspection_engine() -> (
    foundation_deployment_docker::client::DockerClient,
    std::thread::JoinHandle<()>,
) {
    use foundation_deployment_docker::client::DockerClient;
    use std::io::{BufRead, BufReader, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let engine = DockerClient::connect_tcp(&listener.local_addr().unwrap().to_string());
    let fixture = std::thread::spawn(move || {
        for (path, body) in [
            (
                "/version",
                serde_json::json!({"ApiVersion":"1.47","MinAPIVersion":"1.24"}),
            ),
            (
                "/json",
                serde_json::json!({"Id": format!("sha256:{}", "a".repeat(64)), "Os":"linux","Architecture":"amd64"}),
            ),
        ] {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(3)))
                .unwrap();
            let mut lines = BufReader::new(&mut stream).lines();
            assert!(lines.next().unwrap().unwrap().contains(path));
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let body = body.to_string();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    (engine, fixture)
}

#[test]
fn a_fresh_personal_worker_never_adopts_an_occupied_container_name() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::deploy::{CloudflareDeployment, cloudflare_with_docker};

    let scratch = tempfile::tempdir().unwrap();
    let (engine, fixture) = image_inspection_engine();
    let key = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let worker = format!("ewe-ph-{}", &key.digest()[..56]);
    let api = Arc::new(Api {
        steps: Some(Mutex::new(VecDeque::from([
            step(
                "GET",
                "/workers/subdomain",
                serde_json::json!({"subdomain":"test"}),
            ),
            step("GET", "/workers/scripts", serde_json::json!([])),
            step(
                "GET",
                "/containers/applications",
                serde_json::json!([application(&worker)]),
            ),
        ]))),
        ..Api::default()
    });
    let entry = scratch.path().join("index.js");
    std::fs::write(&entry, "export default {};").unwrap();
    let ctx = Ctx::host();
    ctx.store(NativeFs::for_host(scratch.path()).unwrap());
    let error = crate::pool::block_on(cloudflare_with_docker(
        &ctx,
        engine,
        api.client(),
        account(),
        CloudflareDeployment {
            identity: key,
            worker_main: entry,
            image: ContainerImage::LocalImage("guest:latest".into()),
            sandbox_token: Secret::new("fixture-control-token"),
            program_runtime: None,
        },
        SandboxLimits::default(),
    ))
    .expect_err("the existing container cannot be adopted");
    assert!(
        error.to_string().contains("container already occupies"),
        "{error}"
    );
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
    fixture.join().unwrap();
}

#[test]
fn a_partial_project_deployment_preserves_known_ids_when_readback_is_denied() {
    use foundation_deployment_cloudflare::deploy::{
        DeployError, DeployFuture, DeploymentPlan, SecretSource, SecretStore,
    };
    use foundation_sandbox::project_deploy::{
        CloudflareRegistryCredentials, CloudflareRegistryProvider, DeploymentDefinition,
        DeploymentKey, ProjectDeploymentProvider,
    };

    struct TestSecrets;
    impl SecretStore for TestSecrets {
        fn get(&self, _: &str, _: &SecretSource) -> DeployFuture<'_, Result<Secret, DeployError>> {
            Box::pin(async { Ok(Secret::new("fixture-control-token")) })
        }
    }

    const CONTAINER: &str = "test-container";
    let scratch = tempfile::tempdir().unwrap();
    let main = scratch.path().join("index.js");
    std::fs::write(&main, "export default {};").unwrap();
    let api = Arc::new(Api {
        steps: Some(Mutex::new(VecDeque::from([
            step(
                "GET",
                "/workers/subdomain",
                serde_json::json!({"subdomain":"test"}),
            ),
            step("GET", "/workers/scripts", serde_json::json!([])),
            step(
                "GET",
                "/containers/applications",
                serde_json::json!([application(CONTAINER)]),
            ),
            step("GET", "/workers/scripts", serde_json::json!([])),
            step(
                "PUT",
                format!("/workers/scripts/{WORKER}"),
                serde_json::json!({
                    "id": WORKER, "deployment_id": "new-deployment", "startup_time_ms": 1
                }),
            ),
            denied("/containers/applications"),
            denied("/workers/scripts"),
            denied("/containers/applications"),
        ]))),
        ..Api::default()
    });
    let mut plan = DeploymentPlan::sandbox_worker();
    plan.worker.name = WORKER.to_owned();
    plan.worker.main = main;
    plan.containers[0].name = CONTAINER.to_owned();
    plan.containers[0].image = registry_image();
    let definition = DeploymentDefinition {
        key: DeploymentKey::new("example", "test-plane").unwrap(),
        account_id: ACCOUNT.to_owned(),
        worker_name: WORKER.to_owned(),
        container_name: CONTAINER.to_owned(),
        plan_ref: "test-plan.toml".to_owned(),
        durable_object_location_hint: None,
    };
    let provider = CloudflareRegistryProvider::new(None, api.client(), SandboxLimits::default());
    let failure = crate::pool::block_on(provider.reconcile(
        &Ctx::host(),
        &definition,
        plan,
        CloudflareRegistryCredentials {
            deployment_token: account().token,
            control_token: Secret::new("fixture-control-token"),
            worker_secrets: Arc::new(TestSecrets),
        },
    ))
    .expect_err("denied container read leaves a partial deployment");
    let diagnostic = failure.to_string();
    let partial = failure.partial.expect("preserve partial identifiers");
    assert_eq!(partial.deployment_id.as_deref(), Some("new-deployment"));
    assert_eq!(partial.container_id.as_deref(), Some("existing-container"));
    assert!(partial.inspection_failed);
    assert!(diagnostic.contains("new-deployment"));
    assert!(!diagnostic.contains("fixture-secret"));
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
}

#[cfg(feature = "deploy-cloudflare-cli")]
#[test]
fn personal_project_checks_the_saved_access_app_and_policy_before_upload() {
    use foundation_deployment_cloudflare::deploy::{
        DeployError, DeployFuture, DeploymentPlan, SecretSource, SecretStore,
    };
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::project_deploy::{
        DeploymentKey, FileRegistry, PersonalWorkerRequest, storage::DeploymentManager,
    };

    struct NoSecrets;
    impl SecretStore for NoSecrets {
        fn get(&self, _: &str, _: &SecretSource) -> DeployFuture<'_, Result<Secret, DeployError>> {
            panic!("a foreign Access resource must fail before reading secrets");
        }
    }

    const TAG: &str = "reserved-worker";
    let ctx = Ctx::host();
    let identity = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let key = DeploymentKey::new("example", "test-plane").unwrap();
    let worker = format!("ewe-ph-{}", &identity.digest()[..56]);
    let scratch = tempfile::tempdir().unwrap();
    let files = NativeFs::for_host(scratch.path()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files.clone()).unwrap();
    crate::pool::block_on(
        DeploymentManager::client(&ctx, key.project(), files, identity.clone())
            .unwrap()
            .initialize(),
    )
    .expect("initialize the verified pair");
    let receipt = scratch
        .path()
        .join("personal-deployments/client/example")
        .join(identity.digest())
        .join("repository/deploy/cf/sandboxes")
        .join(identity.digest())
        .join("personal.toml");
    std::fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    let original = toml::to_string(&serde_json::json!({
        "host": identity, "key": key, "team": "test", "with_cf_access": true,
        "worker_name": worker, "worker_tag": TAG, "managed_policy_id": "saved-policy",
        "access": { "worker_tag": TAG, "app_id": "saved-app", "audience": "saved-audience" }
    }))
    .unwrap();
    std::fs::write(&receipt, &original).unwrap();

    for (target, expected_error) in [
        ("foreign-worker", "Access does not protect exactly"),
        (TAG, "managed policy identity changed"),
    ] {
        let api = Arc::new(Api {
            steps: Some(Mutex::new(saved_access_preflight(&worker, TAG, target))),
            ..Api::default()
        });
        let (engine, fixture) = image_inspection_engine();
        let mut plan = DeploymentPlan::sandbox_worker();
        plan.containers[0].image = ContainerImage::LocalImage("guest:latest".into());
        let failure = crate::pool::block_on(registry.provision_personal_worker(
            &ctx,
            PersonalWorkerRequest {
                key: &key,
                host: &identity,
                with_cf_access: true,
                expected_endpoint: None,
                team: "test",
                account: account(),
                plan,
                worker_upload: scratch.path().join("no-worker-upload"),
                secrets: Arc::new(NoSecrets),
                engine,
                http: api.client(),
                limits: &SandboxLimits::default(),
            },
        ))
        .expect_err("the saved Access app and policy must both match");
        assert!(failure.to_string().contains(expected_error), "{failure}");
        assert_eq!(std::fs::read_to_string(&receipt).unwrap(), original);
        assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
        fixture.join().unwrap();
    }
}

fn saved_access_preflight(worker: &str, tag: &str, target: &str) -> VecDeque<ProviderStep> {
    let scripts = || {
        step(
            "GET",
            "/workers/scripts",
            serde_json::json!([{ "id": worker, "tag": tag }]),
        )
    };
    let mut steps = VecDeque::from([
        step(
            "GET",
            "/workers/subdomain",
            serde_json::json!({"subdomain":"test"}),
        ),
        scripts(),
        scripts(),
        step(
            "GET",
            format!("/workers/workers/{tag}"),
            serde_json::json!({
                "id": tag, "name": worker, "created_on":"2026-12-15T00:00:00Z",
                "updated_on":"2026-12-15T00:00:00Z", "deployed_on":null,
                "logpush":false, "observability":{}, "references":{}, "subdomain":{},
                "tags":[], "tail_consumers":[]
            }),
        ),
        step("GET", "/containers/applications", serde_json::json!([])),
        step(
            "GET",
            "/access/apps/saved-app",
            serde_json::json!({
                "id":"saved-app", "aud":"saved-audience", "type":"self_hosted",
                "destinations":[{"type":"worker","worker_id":target}],
                "oauth_configuration":{"enabled":true}
            }),
        ),
    ]);
    if target == tag {
        steps.push_back(step("GET", "/access/apps/saved-app/policies", serde_json::json!([
            { "id":"different-policy", "name":"Initial access", "decision":"allow", "include":[], "reusable":false }
        ])));
    }
    steps
}
