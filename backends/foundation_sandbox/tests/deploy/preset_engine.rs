//! Check when a project deployment opens a Docker Engine client.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use foundation_connectrpc::shared::transport::Transport;
use foundation_context::Ctx;
use foundation_core::valtron::{TaskIterator, TaskStatus};
use foundation_deployment_cloudflare::deploy::{ContainerImage, DeployError};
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
use foundation_netio::DynNetClient;
use foundation_sandbox::native::deploy::{
    cloudflare_project_host_for_image, verify_personal_control_plane, CloudflareAccount,
    CloudflareDeploymentError,
};
use foundation_sandbox::project_deploy::tasks::PresetForm;
use foundation_sandbox::project_deploy::{verify_deployment_address, DeploymentVerification};
use foundation_sandbox::shared::driver::SlaveEndpoint;
use foundation_sandbox::shared::error::SandboxResult;
#[cfg(unix)]
use foundation_sandbox::shared::host::{ChildProcess, ProcessSpawner, ProcessSpec};
use foundation_sandbox::shared::host::{HostConfig, SandboxHost, SlaveConnector};
#[cfg(unix)]
use foundation_sandbox::shared::ids::SandboxId;
#[cfg(unix)]
use foundation_sandbox::shared::BoxFuture;
use foundation_sandbox::shared::{
    limits::SandboxLimits,
    personal_host::PersonalHostKey,
    rpc::messages::{ListResponse, ProbeResponse},
    Secret,
};
use sha2::{Digest, Sha256};

const ACCOUNT: &str = "a0123456789abcdef0123456789abcde";
const WORKER: &str = "project-preview";

type RequestHook = dyn Fn(&str, &str) + Send + Sync;

/// A scripted Cloudflare API for the deployment tests.
#[derive(Default)]
struct Api {
    requests: AtomicUsize,
    lists: AtomicUsize,
    probe: Option<ProbeResponse>,
    request_bodies: Mutex<Vec<SendSafeBody>>,
    deny_container_read: bool,
    deny_list: bool,
    steps: Option<Mutex<VecDeque<ProviderStep>>>,
    step_hook: Option<Arc<RequestHook>>,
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
            if let Some(hook) = &self.step_hook {
                hook(&method, path);
            }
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
                    workload_capabilities: None,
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

/// See [Deploy a Cloudflare workload](../../docs/guides/cloudflare/how-to-run-a-cloudflare-sandbox.md).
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
    image_registry_engine(Vec::new())
}

fn image_registry_engine(
    replies: Vec<(String, &'static str, serde_json::Value)>,
) -> (
    foundation_deployment_docker::client::DockerClient,
    std::thread::JoinHandle<()>,
) {
    use foundation_deployment_docker::client::DockerClient;
    use std::io::{BufRead, BufReader, Write};

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let engine = DockerClient::connect_tcp(&listener.local_addr().unwrap().to_string());
    let fixture = std::thread::spawn(move || {
        let preparation = [
            (
                "/version".into(),
                "200 OK",
                serde_json::json!({"ApiVersion":"1.47","MinAPIVersion":"1.24"}),
            ),
            (
                "/images/guest:latest/json".into(),
                "200 OK",
                serde_json::json!({"Id": format!("sha256:{}", "a".repeat(64)), "Os":"linux","Architecture":"amd64"}),
            ),
        ];
        for (path, status, body) in preparation.into_iter().chain(replies) {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(3)))
                .unwrap();
            let mut lines = BufReader::new(&mut stream).lines();
            assert!(lines.next().unwrap().unwrap().contains(&path));
            for line in lines {
                if line.unwrap().is_empty() {
                    break;
                }
            }
            let body = body.to_string();
            write!(stream, "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
        }
    });
    (engine, fixture)
}

#[test]
fn a_fresh_personal_worker_never_adopts_an_occupied_container_name() {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::deploy::{cloudflare_with_docker, CloudflareDeployment};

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
        storage::DeploymentManager, DeploymentKey, FileRegistry, PersonalWorkerRequest,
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
                engine: Some(engine),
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

#[cfg(feature = "deploy-cloudflare-cli")]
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

fn direct_reservation_attempt(
    root: &std::path::Path,
    owner: &PersonalHostKey,
    response: Option<Status>,
    valid_receipt: bool,
) -> String {
    let scripts = || step("GET", "/workers/scripts", serde_json::json!([]));
    let mut steps = VecDeque::from([
        step(
            "GET",
            "/workers/subdomain",
            serde_json::json!({"subdomain": "test"}),
        ),
        scripts(),
        step("GET", "/containers/applications", serde_json::json!([])),
    ]);
    if valid_receipt {
        steps.push_back(scripts());
    }
    if let Some(status) = response {
        steps.push_back(ProviderStep {
            method: "POST",
            path: "/workers/workers".into(),
            status,
            result: serde_json::Value::Null,
        });
    }
    let api = Arc::new(Api {
        steps: Some(Mutex::new(steps)),
        ..Api::default()
    });
    run_direct_provisioning(root, owner, &api)
}

/// The provisioning fixture uses only the local registry.
struct RegistryOnlyHost;

impl SlaveConnector for RegistryOnlyHost {
    fn connect(
        &self,
        _ctx: &Ctx,
        _endpoint: &SlaveEndpoint,
        _limits: &SandboxLimits,
    ) -> SandboxResult<Arc<dyn Transport>> {
        panic!("provisioning must not connect to a sandbox");
    }
}

#[cfg(unix)]
impl ProcessSpawner for RegistryOnlyHost {
    fn spawn(&self, _spec: ProcessSpec) -> BoxFuture<'_, SandboxResult<Box<dyn ChildProcess>>> {
        panic!("provisioning must not start a host process");
    }

    fn is_running(&self, _pid: u32) -> bool {
        panic!("provisioning must not check a host process");
    }
}

fn run_direct_provisioning(
    root: &std::path::Path,
    owner: &PersonalHostKey,
    api: &Arc<Api>,
) -> String {
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::native::deploy::{cloudflare_with_docker, CloudflareDeployment};

    let ctx = Ctx::host();
    ctx.store(NativeFs::for_host(root).unwrap());
    ctx.store(SandboxHost {
        #[cfg(unix)]
        processes: Arc::new(RegistryOnlyHost),
        connector: Arc::new(RegistryOnlyHost),
        config: Arc::new(HostConfig {
            registry_dir: root.join("registry"),
            ..HostConfig::default()
        }),
    });
    let (engine, fixture) = image_inspection_engine();
    let error = crate::pool::block_on(cloudflare_with_docker(
        &ctx,
        engine,
        api.client(),
        account(),
        CloudflareDeployment {
            identity: owner.clone(),
            worker_main: root.join("index.js"),
            image: ContainerImage::LocalImage("guest:latest".into()),
            sandbox_token: Secret::new("fixture-control-token"),
            program_runtime: None,
        },
        SandboxLimits::default(),
    ))
    .expect_err("the fixture stops after the Worker reservation step");
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
    fixture.join().unwrap();
    let diagnostic = error.to_string();
    assert!(!diagnostic.contains("fixture-secret"), "{diagnostic}");
    diagnostic
}

/// [Recover after a creation conflict](../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[test]
fn direct_provisioning_reopens_denials_and_rejects_unconfirmed_reservations() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("index.js"), "export default {};").unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let other = PersonalHostKey::new(ACCOUNT, "other@example.test", "test-plane").unwrap();
    let first = direct_reservation_attempt(scratch.path(), &owner, Some(Status::Forbidden), true);
    assert!(first.contains("403"), "{first}");
    // Each call starts again against the same private host registry.
    let denied_retry = direct_reservation_attempt(
        scratch.path(),
        &owner,
        Some(Status::ServiceUnavailable),
        true,
    );
    assert!(denied_retry.contains("503"), "{denied_retry}");
    let uncertain_retry = direct_reservation_attempt(scratch.path(), &owner, None, true);
    assert!(
        uncertain_retry.contains("unconfirmed ReserveWorker"),
        "{uncertain_retry}"
    );
    let unrelated =
        direct_reservation_attempt(scratch.path(), &other, Some(Status::Forbidden), true);
    assert!(unrelated.contains("403"), "{unrelated}");
}

/// [Recover after a creation conflict](../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[test]
fn direct_provisioning_refuses_foreign_and_unreadable_progress_without_changes() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("index.js"), "export default {};").unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let foreign = PersonalHostKey::new(ACCOUNT, "other@example.test", "test-plane").unwrap();
    direct_reservation_attempt(scratch.path(), &owner, Some(Status::Forbidden), true);
    let journal = scratch
        .path()
        .join("registry/personal-deployments/direct-client/personal")
        .join(owner.digest())
        .join("repository/provisioning/provisioning.json");
    let mut changed: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&journal).unwrap()).unwrap();
    changed["host"] = serde_json::to_value(foreign).unwrap();
    let foreign_record = serde_json::to_vec(&changed).unwrap();
    for bytes in [foreign_record.as_slice(), b"{"] {
        std::fs::write(&journal, bytes).unwrap();
        let refused = direct_reservation_attempt(scratch.path(), &owner, None, false);
        assert!(
            refused.contains("verified provisioning receipt"),
            "{refused}"
        );
        assert_eq!(std::fs::read(&journal).unwrap(), bytes);
    }
}

fn confirm_registry_image(
    replies: Vec<(String, &'static str, serde_json::Value)>,
    saved: &str,
) -> Result<String, DeployError> {
    let (engine, fixture) = image_registry_engine(replies);
    let api = Arc::new(Api {
        steps: Some(Mutex::new(VecDeque::from([
            step(
                "GET",
                "/workers/subdomain",
                serde_json::json!({"subdomain":"test"}),
            ),
            step(
                "POST",
                "/containers/registries/registry.cloudflare.com/credentials",
                serde_json::json!({"account_id": ACCOUNT, "registry_host": "registry.cloudflare.com",
                    "password": "fixture-registry-secret", "username":"fixture"}),
            ),
        ]))),
        ..Api::default()
    });
    let result = crate::pool::block_on(async {
        let project = cloudflare_project_host_for_image(
            Some(engine),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".into()),
        )
        .await
        .expect("prepare the guest image");
        let images = project
            .deployment
            .images
            .expect("the Docker image publisher");
        images
            .confirm_image(&images.reference("guest"), Some(saved))
            .await
    });
    if let Err(error) = &result {
        assert!(
            !error.to_string().contains("fixture-registry-secret"),
            "{error}"
        );
    }
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
    fixture.join().unwrap();
    result
}

fn registry_descriptor(digest: String) -> serde_json::Value {
    use foundation_deployment_docker::generated::json::{DistributionInspect, OCIDescriptor};

    serde_json::to_value(DistributionInspect {
        descriptor: OCIDescriptor {
            digest: Some(digest),
            ..OCIDescriptor::default()
        },
        platforms: Vec::new(),
    })
    .unwrap()
}

#[test]
fn registry_confirmation_rejects_denied_or_changed_image_descriptors() {
    let observed = format!("sha256:{}", "b".repeat(64));
    let saved = format!(
        "registry.cloudflare.com/{ACCOUNT}/guest@sha256:{}",
        "c".repeat(64)
    );
    for (status, diagnostic) in [
        (
            "403 Forbidden",
            "could not verify the published registry image",
        ),
        ("200 OK", "the registry image digest changed"),
    ] {
        let error = confirm_registry_image(
            vec![(
                "/distribution/".into(),
                status,
                registry_descriptor(observed.clone()),
            )],
            &saved,
        )
        .expect_err("the recorded registry digest is required");
        assert!(error.to_string().contains(diagnostic), "{error}");
    }
}

#[test]
fn registry_confirmation_checks_source_and_exact_digest_on_published_tag() {
    use foundation_deployment_docker::generated::json::ImageInspect;

    let source = "a".repeat(64);
    let digest = format!("sha256:{}", "b".repeat(64));
    let repository = format!("registry.cloudflare.com/{ACCOUNT}/guest");
    let tag = format!("{repository}:{source}");
    let saved = format!("{repository}@{digest}");
    let moved_tag_id = format!("sha256:{}", "c".repeat(64));
    let source_id = format!("sha256:{source}");
    let other_repository = format!("{repository}-other@{digest}");

    for (name, id, repo_digests, expected) in [
        ("matching tag", &source_id, Some(vec![saved.clone()]), true),
        ("moved tag", &moved_tag_id, Some(vec![saved.clone()]), false),
        ("absent digests", &source_id, None, false),
        ("empty digests", &source_id, Some(Vec::new()), false),
        (
            "other repository",
            &source_id,
            Some(vec![other_repository]),
            false,
        ),
    ] {
        let image = ImageInspect {
            id: Some(id.clone()),
            repo_digests,
            ..ImageInspect::default()
        };
        let result = confirm_registry_image(
            vec![
                (
                    format!("/distribution/{tag}/json"),
                    "200 OK",
                    registry_descriptor(digest.clone()),
                ),
                (
                    format!("/images/{tag}/json"),
                    "200 OK",
                    serde_json::to_value(image).unwrap(),
                ),
            ],
            &saved,
        );
        if expected {
            assert_eq!(result.unwrap(), saved, "{name}");
        } else {
            let error = result.expect_err(name);
            assert!(
                error
                    .to_string()
                    .contains("the registry digest does not identify the pushed image"),
                "{name}: {error}"
            );
        }
    }
}

/// [Recover after a creation conflict](../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[cfg(unix)]
#[test]
fn stale_owner_registration_cannot_confirm_a_new_candidate_at_the_same_address() {
    use foundation_deployment_cloudflare::deploy::DeploymentId;
    use foundation_nativeapis::native::vfs::NativeFs;
    use foundation_sandbox::project_deploy::{
        storage::DeploymentManager, DeploymentKey, FileRegistry,
    };
    use std::os::unix::fs::PermissionsExt;

    let scratch = tempfile::tempdir().unwrap();
    let ctx = Ctx::host();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let key = DeploymentKey::new("example", owner.name()).unwrap();
    let files = NativeFs::for_host(scratch.path()).unwrap();
    let registry = FileRegistry::new(&ctx, key.project(), files.clone()).unwrap();
    crate::pool::block_on(
        DeploymentManager::client(&ctx, key.project(), files, owner.clone())
            .unwrap()
            .initialize(),
    )
    .expect("initialize the verified project pair");
    let receipt = scratch
        .path()
        .join("personal-deployments/client/example")
        .join(owner.digest())
        .join("repository/deploy/cf/sandboxes")
        .join(owner.digest())
        .join("provisioning.json");
    std::fs::create_dir_all(receipt.parent().unwrap()).unwrap();
    let endpoint = "https://test-plane.workers.dev";
    let release = |deployment: &str| {
        serde_json::json!({
            "fingerprint": deployment, "deployment": deployment, "address": endpoint,
            "images": [], "deployed_unix_ms": 1, "progress": {},
        })
    };
    let publish = |attempt: serde_json::Value, last: serde_json::Value| {
        let bytes = serde_json::to_vec(&serde_json::json!({
            "host": owner, "worker": format!("ewe-ph-{}", &owner.digest()[..56]),
            "reservation": "worker-id", "bootstrap": null, "attempt": attempt,
            "last_verified": last,
        }))
        .unwrap();
        std::fs::write(&receipt, &bytes).unwrap();
        std::fs::set_permissions(&receipt, std::fs::Permissions::from_mode(0o600)).unwrap();
        bytes
    };
    let check = |deployment: &str| {
        let id = DeploymentId::new(deployment);
        crate::pool::block_on(
            registry.check_personal_worker_candidate(&ctx, &key, &owner, endpoint, &id),
        )
    };
    publish(
        serde_json::json!({"fingerprint":"first", "provider":{}, "candidate": release("first")}),
        serde_json::Value::Null,
    );
    check("first").expect("the first caller can begin registration");
    publish(serde_json::Value::Null, release("first"));
    check("first").expect("a retry can verify the same completed deployment");
    let newer = publish(
        serde_json::json!({"fingerprint":"second", "provider":{}, "candidate": release("second")}),
        release("first"),
    );
    let stale =
        check("first").expect_err("the earlier owner check cannot select the newer deployment");
    assert!(
        stale.to_string().contains("current candidate deployment"),
        "{stale}"
    );
    check("second").expect("the current candidate still passes");
    assert_eq!(std::fs::read(receipt).unwrap(), newer);
}

/// [Recover after a creation conflict](../../docs/guides/cloudflare/how-to-provision-a-personal-cloudflare-worker.md#recover-after-a-creation-conflict).
#[test]
fn confirmed_reservation_cleanup_after_a_failed_write_allows_retry() {
    let scratch = tempfile::tempdir().unwrap();
    std::fs::write(scratch.path().join("index.js"), "export default {};").unwrap();
    let owner = PersonalHostKey::new(ACCOUNT, "owner@example.test", "test-plane").unwrap();
    let worker = format!("ewe-ph-{}", &owner.digest()[..56]);
    let journal = scratch
        .path()
        .join("registry/personal-deployments/direct-client/personal")
        .join(owner.digest())
        .join("repository/provisioning/provisioning.json");
    let worker_row = serde_json::json!({
        "id":"reserved-worker", "name": worker, "created_on": "2026-12-16T00:00:00Z",
        "updated_on": "2026-12-16T00:00:00Z", "deployed_on": null, "logpush":false,
        "observability":{}, "references":{}, "subdomain":{}, "tags":[], "tail_consumers":[]
    });
    let scripts = || step("GET", "/workers/scripts", serde_json::json!([]));
    let steps = VecDeque::from([
        step(
            "GET",
            "/workers/subdomain",
            serde_json::json!({"subdomain": "test"}),
        ),
        scripts(),
        step("GET", "/containers/applications", serde_json::json!([])),
        scripts(),
        step("POST", "/workers/workers", worker_row.clone()),
        step("GET", "/workers/workers/reserved-worker", worker_row),
        step(
            "DELETE",
            "/workers/workers/reserved-worker",
            serde_json::Value::Null,
        ),
    ]);
    let api = Arc::new(Api {
        steps: Some(Mutex::new(steps)),
        step_hook: Some(Arc::new(move |method, _| {
            let saved = journal.with_extension("saved");
            if method == "POST" {
                std::fs::rename(&journal, &saved).unwrap();
                std::fs::create_dir(&journal).unwrap();
            }
            if method == "DELETE" {
                std::fs::remove_dir(&journal).unwrap();
                std::fs::rename(&saved, &journal).unwrap();
            }
        })),
        ..Api::default()
    });
    let failed = run_direct_provisioning(scratch.path(), &owner, &api);
    assert!(
        failed.contains("save the Worker reservation") && failed.contains("reserved-worker"),
        "{failed}"
    );
    let restarted =
        direct_reservation_attempt(scratch.path(), &owner, Some(Status::Forbidden), true);
    assert!(restarted.contains("403"), "{restarted}");
}

#[test]
fn registry_credential_denial_leaves_the_docker_push_unstarted() {
    use foundation_deployment_cloudflare::deploy::DeployError;

    let (engine, fixture) = image_inspection_engine();
    let api = Arc::new(Api {
        steps: Some(Mutex::new(VecDeque::from([
            step(
                "GET",
                "/workers/subdomain",
                serde_json::json!({"subdomain": "test"}),
            ),
            ProviderStep {
                method: "POST",
                path: "/containers/registries/registry.cloudflare.com/credentials".into(),
                status: Status::Forbidden,
                result: serde_json::Value::Null,
            },
        ]))),
        ..Api::default()
    });
    let error = crate::pool::block_on(async {
        let project = cloudflare_project_host_for_image(
            Some(engine),
            api.client(),
            account(),
            WORKER,
            &ContainerImage::LocalImage("guest:latest".into()),
        )
        .await
        .expect("prepare the Docker image without push access");
        let images = project
            .deployment
            .images
            .expect("the Docker image publisher");
        images
            .push_tracked(&images.reference("guest"))
            .await
            .expect_err("the provider must deny credentials before a Docker push")
    });
    assert!(
        matches!(error, DeployError::MutationRejected { .. }),
        "{error}"
    );
    assert!(error.to_string().contains("403"), "{error}");
    assert!(!error.to_string().contains("fixture-secret"), "{error}");
    assert!(api.steps.as_ref().unwrap().lock().unwrap().is_empty());
    fixture.join().unwrap();
}

#[cfg(feature = "deploy-cloudflare-cli")]
mod provisioning_resume;
